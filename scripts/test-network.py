#!/usr/bin/env python3
"""Boot the RV64 guest and exercise its built-in TCP and UDP echo app."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from ipaddress import IPv6Address
import os
from pathlib import Path
import select
import socket
import struct
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def select_port():
    with socket.socket() as tcp, socket.socket(type=socket.SOCK_DGRAM) as udp:
        tcp.bind(("127.0.0.1", 0))
        port = tcp.getsockname()[1]
        udp.bind(("127.0.0.1", port))
        return port


def wait_for_marker(process, serial_path, marker):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        serial = serial_path.read_bytes()
        if process.poll() is not None:
            raise RuntimeError("QEMU encerrou durante o boot")
        if marker in serial and b"RDK:BOOT:OK" in serial:
            return
        time.sleep(0.05)
    raise TimeoutError(f"marcador ausente na UART: {marker.decode()}")


def check_scheduler_trace(serial_path):
    serial = serial_path.read_bytes()
    markers = (
        b"RDK:NET:VIRTIO:OK",
        b"RDK:BOOT:OK",
        b"RDK:NET:USER_POLL:OK",
        b"RDK:INIT:modo usuario OK",
        b"RDK:INIT:SUPERVISOR:READY",
        b"RDK:USER:CLI:PONG:OK",
    )
    offset = 0
    for marker in markers:
        position = serial.find(marker, offset)
        if position < 0:
            raise RuntimeError(f"ordem inesperada na UART: {marker.decode()}")
        offset = position + len(marker)


def check_udp(endpoint, duration=3):
    samples = []
    packets = 0
    total_bytes = 0
    with socket.socket(type=socket.SOCK_DGRAM) as client:
        client.settimeout(1)
        client.connect(endpoint)
        deadline = time.monotonic() + duration
        while time.monotonic() < deadline:
            size = 1 + ((packets * 137) % 1400)
            payload = bytes((packets + offset) & 0xFF for offset in range(size))
            started = time.perf_counter()
            client.send(payload)
            if client.recv(2048) != payload:
                raise RuntimeError("datagrama UDP retornado com conteúdo incorreto")
            samples.append((time.perf_counter() - started) * 1000)
            packets += 1
            total_bytes += size
    if packets < 8:
        raise RuntimeError(f"carga UDP curta: somente {packets} respostas em {duration} s")
    ordered = sorted(samples)
    p50 = ordered[len(ordered) // 2]
    p95 = ordered[min(len(ordered) - 1, (len(ordered) * 95) // 100)]
    print(f"RDK:NET:LOAD:UDP packets={packets} bytes={total_bytes} host_rtt_ms_p50={p50:.2f} host_rtt_ms_p95={p95:.2f}")


def process_cpu_ticks(pid):
    stat = Path(f"/proc/{pid}/stat").read_text()
    fields = stat[stat.rfind(")") + 2:].split()
    return int(fields[11]) + int(fields[12])


def check_udp_cpu(endpoint, qemu, duration):
    clock_ticks = os.sysconf("SC_CLK_TCK")
    cpu_before = process_cpu_ticks(qemu.pid)
    started = time.monotonic()
    check_udp(endpoint, duration)
    elapsed = time.monotonic() - started
    cpu_after = process_cpu_ticks(qemu.pid)
    cpu_percent = 100 * (cpu_after - cpu_before) / clock_ticks / elapsed
    print(
        f"RDK:NET:SOAK:CPU duration_s={elapsed:.2f} "
        f"qemu_host_cpu_pct={cpu_percent:.2f}"
    )


def check_parallel(endpoint, sessions=4, size=8192):
    clients = []
    payloads = [bytes((index + offset) & 0xFF for offset in range(size)) for index in range(sessions)]
    try:
        for _ in payloads:
            client = socket.create_connection(endpoint, timeout=5)
            client.settimeout(10)
            clients.append(client)
        for client, payload in zip(clients, payloads):
            client.sendall(payload)
            client.shutdown(socket.SHUT_WR)

        for index, (client, expected) in enumerate(zip(clients, payloads)):
            reply = bytearray()
            while len(reply) <= len(expected):
                chunk = client.recv(4096)
                if not chunk:
                    break
                reply.extend(chunk)
            if reply != expected:
                raise RuntimeError(
                    f"sessão TCP concorrente {index} retornou {len(reply)} de {len(expected)} bytes"
                )
    finally:
        for client in clients:
            client.close()
    print(f"RDK:NET:LOAD:TCP sessions={len(payloads)} bytes={sum(map(len, payloads))}")


def check_concurrent_udp(endpoint, clients=4, packets_per_client=32, response_timeout=2):
    def exercise(client_id):
        sent_bytes = 0
        latencies = []
        with socket.socket(type=socket.SOCK_DGRAM) as client:
            client.connect(endpoint)
            pending = {}
            for sequence in range(packets_per_client):
                payload = struct.pack("!II", client_id, sequence) + bytes(
                    (client_id * 19 + sequence + offset) & 0xFF for offset in range(120)
                )
                pending[payload] = time.perf_counter()
                client.send(payload)
                sent_bytes += len(payload)
                time.sleep(0.002)
            deadline = time.monotonic() + response_timeout
            while pending and time.monotonic() < deadline:
                readable, _, _ = select.select([client], [], [], max(0, deadline - time.monotonic()))
                if not readable:
                    break
                response = client.recv(256)
                started = pending.pop(response, None)
                if started is None:
                    raise RuntimeError(f"cliente UDP {client_id} recebeu resposta inesperada")
                latencies.append((time.perf_counter() - started) * 1000)
        return sent_bytes, latencies, len(pending)

    with ThreadPoolExecutor(max_workers=clients) as pool:
        results = list(pool.map(exercise, range(clients)))
    samples = sorted(latency for _, latencies, _ in results for latency in latencies)
    total_bytes = sum(byte_count for byte_count, _, _ in results)
    received = len(samples)
    sent = clients * packets_per_client
    lost = sum(missing for _, _, missing in results)
    p95 = samples[min(len(samples) - 1, (len(samples) * 95) // 100)] if samples else float("nan")
    print(
        f"RDK:NET:LOAD:UDP_CONCURRENT clients={clients} sent={sent} received={received} "
        f"lost={lost} bytes_sent={total_bytes} host_rtt_ms_p95={p95:.2f}"
    )
    if received != sent:
        raise RuntimeError(f"carga UDP concorrente incompleta: {received} de {sent} respostas")


def ipv6_packet(src, dst, protocol, header, payload=b"", hop_limit=64):
    length = len(header) + len(payload)
    pseudo = src + dst + struct.pack("!I3xB", length, protocol)
    data = pseudo + header + payload
    if len(data) % 2:
        data += b"\0"
    total = sum(value for (value,) in struct.iter_unpack("!H", data))
    while total >> 16:
        total = (total & 0xFFFF) + (total >> 16)
    checksum = (~total & 0xFFFF) or 0xFFFF
    offset = 6 if protocol == socket.IPPROTO_UDP else 2
    header = header[:offset] + struct.pack("!H", checksum) + header[offset + 2:]
    return struct.pack("!IHBB", 0x60000000, length, protocol, hop_limit) + src + dst + header + payload


def send_ethernet(connection, frame):
    connection.sendall(struct.pack("!I", len(frame)) + frame)


def expect_ipv6(stream, guest, peer, protocol):
    for _ in range(16):
        prefix = stream.read(4)
        if len(prefix) != 4:
            break
        size, = struct.unpack("!I", prefix)
        if not 14 <= size <= 1514:
            raise RuntimeError(f"comprimento Ethernet inesperado: {size}")
        frame = stream.read(size)
        if len(frame) >= 54 and frame.startswith(peer + guest + b"\x86\xdd") and frame[20] == protocol:
            return frame[54:]
    raise RuntimeError("resposta IPv6 ausente")


@contextmanager
def guest(args, env=None):
    with tempfile.TemporaryDirectory(prefix="rdk-network-") as directory:
        serial_path = Path(directory) / "qemu.log"
        with serial_path.open("wb") as output, subprocess.Popen(
            [str(ROOT / "run-qemu.sh"), *args],
            cwd=ROOT,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=output,
            stderr=subprocess.STDOUT,
        ) as qemu:
            try:
                yield qemu, serial_path
            except (OSError, RuntimeError) as error:
                raise SystemExit(f"{error}\n{serial_path.read_text(errors='replace')}") from error
            finally:
                if qemu.poll() is None:
                    qemu.terminate()
                    try:
                        qemu.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        qemu.kill()
                        qemu.wait()


def check_ipv6():
    guest_mac = bytes.fromhex("52 54 00 12 34 56")
    peer_mac = bytes.fromhex("02 00 00 00 00 01")
    src = IPv6Address("fe80::1").packed
    dst = IPv6Address("fe80::5054:ff:fe12:3456").packed
    multicast = IPv6Address("ff02::1:ff12:3456").packed
    multicast_mac = bytes.fromhex("33 33 ff 12 34 56")
    ipv6 = b"\x86\xdd"

    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(5)
        port = listener.getsockname()[1]
        args = [
            "-global", "virtio-mmio.force-legacy=false",
            "-netdev", f"socket,id=v6,connect=127.0.0.1:{port}",
            "-device", f"virtio-net-device,netdev=v6,mac={guest_mac.hex(':')}",
            "-device", "qemu-xhci",
        ]
        with guest(args) as (qemu, log):
            connection, _ = listener.accept()
            with connection, connection.makefile("rb") as stream:
                connection.settimeout(3)
                wait_for_marker(qemu, log, b"RDK:NET:VIRTIO:OK")
                wait_for_marker(qemu, log, b"RDK:USB:XHCI:OK")
                neighbor_solicit = struct.pack("!BBHI", 135, 0, 0, 0) + dst + b"\x01\x01" + peer_mac
                request = ipv6_packet(src, multicast, socket.IPPROTO_ICMPV6, neighbor_solicit, hop_limit=255)
                send_ethernet(connection, multicast_mac + peer_mac + ipv6 + request)
                advertisement = expect_ipv6(stream, guest_mac, peer_mac, socket.IPPROTO_ICMPV6)
                if advertisement[:2] != b"\x88\0" or advertisement[8:24] != dst:
                    raise RuntimeError("resposta de descoberta de vizinho IPv6 incorreta")

                payload = b"RDK UDP sobre IPv6\0"
                header = struct.pack("!HHHH", 55000, 47030, 8 + len(payload), 0)
                request = ipv6_packet(src, dst, socket.IPPROTO_UDP, header, payload)
                send_ethernet(connection, guest_mac + peer_mac + ipv6 + request)
                reply = expect_ipv6(stream, guest_mac, peer_mac, socket.IPPROTO_UDP)
                if reply[:6] != struct.pack("!HHH", 47030, 55000, 8 + len(payload)) or reply[8:] != payload:
                    raise RuntimeError("resposta UDP sobre IPv6 incorreta")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serial-log", type=Path, help="salva a UART da prova IPv4")
    parser.add_argument("--udp-duration", type=int, default=3, help="duração UDP em segundos (3..300)")
    parser.add_argument("--tcp-sessions", type=int, default=4, help="sessões TCP simultâneas (1..4)")
    parser.add_argument("--tcp-bytes", type=int, default=8192, help="bytes por sessão TCP (1..65536)")
    parser.add_argument("--udp-clients", type=int, default=4, help="emissores UDP concorrentes (1..8)")
    parser.add_argument("--udp-packets-per-client", type=int, default=32,
                        help="datagramas verificados por emissor concorrente (1..1000)")
    parser.add_argument("--udp-concurrent-timeout", type=int, default=2,
                        help="janela de coleta para respostas concorrentes em segundos (1..60)")
    args = parser.parse_args()
    for name, value, lower, upper in (("udp-duration", args.udp_duration, 3, 300),
                                      ("tcp-sessions", args.tcp_sessions, 1, 4),
                                      ("tcp-bytes", args.tcp_bytes, 1, 65536),
                                      ("udp-clients", args.udp_clients, 1, 8),
                                      ("udp-packets-per-client", args.udp_packets_per_client, 1, 1000),
                                      ("udp-concurrent-timeout", args.udp_concurrent_timeout, 1, 60)):
        if not lower <= value <= upper:
            parser.error(f"--{name} deve estar entre {lower} e {upper}")
    configured_port = os.environ.get("RDK_ECHO_HOST_PORT")
    port = int(configured_port) if configured_port else select_port()
    endpoint = ("127.0.0.1", port)
    with guest(["--network"], {**os.environ, "RDK_ECHO_HOST_PORT": str(port)}) as (qemu, log):
        try:
            # The init supervisor remains scheduled after recovering the service.
            wait_for_marker(qemu, log, b"RDK:INIT:SUPERVISOR:READY")
            wait_for_marker(qemu, log, b"RDK:NET:DHCP:BOUND")
            # A timer-preempted user scheduler can reach the same stable ordering
            # after a different number of quanta. Wait for the final IPC proof
            # before asserting the complete UART trace instead of racing the guest.
            wait_for_marker(qemu, log, b"RDK:USER:CLI:PONG:OK")
            wait_for_marker(qemu, log, b"RDK:M006:NET:TIMER_POLL:OK")
            if os.environ.get("RDK_EXPECT_NET_IRQ") == "1":
                wait_for_marker(qemu, log, b"RDK:M006:IRQ:VIRTIO_NET:OK")
                wait_for_marker(qemu, log, b"RDK:M006:NET:IRQ:DEFERRED_POLL:OK")
            check_scheduler_trace(log)
            if b"RDK:USB:XHCI:OK" in log.read_bytes():
                raise RuntimeError("xHCI detectado em uma máquina sem controlador USB")
            for label, check in (("UDP", lambda endpoint: check_udp_cpu(
                                     endpoint, qemu, args.udp_duration)),
                                 ("UDP concorrente", lambda endpoint: check_concurrent_udp(
                                     endpoint, args.udp_clients, args.udp_packets_per_client,
                                     args.udp_concurrent_timeout)),
                                 ("TCP", lambda endpoint: check_parallel(endpoint, args.tcp_sessions, args.tcp_bytes))):
                try:
                    check(endpoint)
                except (OSError, RuntimeError) as error:
                    raise RuntimeError(f"{label}: {error}") from error
        finally:
            if args.serial_log:
                args.serial_log.parent.mkdir(parents=True, exist_ok=True)
                args.serial_log.write_bytes(log.read_bytes())

    check_ipv6()
    print("RDK:NET:TEST:OK: rede no escalonador, DHCPv4, TCP e UDP em IPv4, NDP e UDP em IPv6 link-local, PCIe/xHCI")


if __name__ == "__main__":
    main()
