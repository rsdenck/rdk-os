#!/usr/bin/env python3
"""Exercise the packaged kernel's PT_LOAD permissions in an isolated RV64 VM."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = [
    "RDK:ELF:LOAD:READ:BSS:OK",
    "RDK:ELF:RX:EXEC:RW:WRITE:OK",
    "RDK:ELF:RX:RO:STORE_FAULT:RO:RW:FETCH_FAULT:OK",
]


def cases(image):
    yield "kernel", image, EXPECTED
    # Only reached after the guest has accepted the original header table.
    count, = struct.unpack_from("<H", image, 56)
    rx, ro, rw = [p for p in range(64, 64 + 56 * count, 56)
                  if struct.unpack_from("<I", image, p)[0] == 1]
    for name, pos, fmt, value in [
        ("rwx", rx + 4, "I", 7),
        ("ro-writable", ro + 4, "I", 6),
        ("rw-executable", rw + 4, "I", 5),
        ("bad-entry", 24, "Q", 0x80400000),
        ("bad-machine", 18, "H", 62),
        ("overlap", ro + 16, "QQ", (0x80000000, 0x80000000)),
        ("file-overlap", ro + 8, "Q", 4096),
        ("overflow", rw + 40, "Q", 2**64 - 1),
        ("outside", rw + 40, "Q", 0x400000),
        ("filesz-over-memsz", rw + 40, "Q", 1),
        ("bad-offset", rx + 8, "Q", 2**64 - 4096),
        ("missing-load", ro, "I", 0),
    ]:
        bad = bytearray(image)
        values = value if isinstance(value, tuple) else (value,)
        struct.pack_into("<" + fmt, bad, pos, *values)
        yield name, bad, ["RDK:ELF:REJECT"]
    yield "truncated", image[:80], ["RDK:ELF:REJECT"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--elf", type=Path, default=ROOT / "target/riscv64gc-unknown-none-elf/release/rdk-kernel")
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if args.elf.stat().st_size > 16 * 1024**2:
        parser.error("ELF exceeds the test firmware input region")
    image = args.elf.read_bytes()
    firmware = output / "loader.elf"
    subprocess.run(["rustc", "--edition=2021", "--target", "riscv64gc-unknown-none-elf",
                    "-O", "-C", "panic=abort", "-C", "link-arg=-Ttools/elf-proof/layout.ld",
                    "tools/elf-proof/main.rs", "-o", firmware], cwd=ROOT, check=True)
    qemu = "qemu-system-riscv64"
    with (output / "environment.txt").open("wb") as log:
        for cmd in [[qemu, "--version"], ["rustc", "-V"]]:
            subprocess.run(cmd, stdout=log, check=True)
        for name, data in [("kernel.elf", image), ("loader.elf", firmware.read_bytes())]:
            log.write(f"{hashlib.sha256(data).hexdigest()}  {name}\n".encode())
        log.flush()
        subprocess.run(["riscv64-linux-gnu-readelf", "-lW", args.elf], stdout=log, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        for name, data, expected in cases(image):
            payload = Path(tmp) / "input.bin"
            payload.write_bytes(struct.pack("<Q", len(data)) + data)
            cmd = [qemu, "-machine", "virt", "-cpu", "rv64", "-m", "256M", "-smp", "1",
                   "-bios", "none", "-nographic", "-monitor", "none", "-nic", "none",
                   "-device", f"loader,file={payload},addr=0x82000000,force-raw=on",
                   "-device", f"loader,file={firmware},cpu-num=0"]
            uart = output / f"{name}.uart"
            with uart.open("wb") as log:
                subprocess.run(cmd, stdout=log, timeout=10, check=True)
            if uart.read_text().splitlines() != expected:
                raise RuntimeError(f"{name}: unexpected UART in {uart}")
            print(f"{name} OK", flush=True)


if __name__ == "__main__":
    main()
