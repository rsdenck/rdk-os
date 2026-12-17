#!/usr/bin/env python3
"""Run only against a kernel built with RDK_STORAGE_SELFTEST=1."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output-dir', type=Path, required=True)
parser.add_argument('--timeout-seconds', type=int, default=20)
args = parser.parse_args()
if not 1 <= args.timeout_seconds <= 3600:
    parser.error('--timeout-seconds precisa estar entre 1 e 3600')
args.output_dir.mkdir(parents=True, exist_ok=True)
expect_kernel_irq = os.environ.get('RDK_EXPECT_STORAGE_IRQ') == '1'
expect_storage_soak = os.environ.get('RDK_EXPECT_STORAGE_SOAK') == '1'
storage_soak_rounds = int(os.environ.get('RDK_STORAGE_SOAK_ROUNDS', '1024'))
kernel = Path(os.environ.get('KERNEL_BIN', 'kernel.bin')).resolve()
(args.output_dir / 'kernel.sha256').write_text(hashlib.sha256(kernel.read_bytes()).hexdigest()+'\n')
(args.output_dir / 'qemu-version.txt').write_bytes(subprocess.check_output(['qemu-system-riscv64','--version']))
if expect_storage_soak:
    (args.output_dir / 'storage-soak-rounds.txt').write_text(f'{storage_soak_rounds}\n')
pattern = bytes((i * 37) & 255 for i in range(512))
clock_ticks = os.sysconf('SC_CLK_TCK')

def qemu_cpu_ticks(pid):
    stat = Path(f'/proc/{pid}/stat').read_text()
    fields = stat[stat.rfind(')') + 2:].split()
    return int(fields[11]) + int(fields[12])

with tempfile.TemporaryDirectory(prefix='rdk-io-') as directory:
    disk = Path(directory) / 'test.raw'
    with disk.open('wb') as stream:
        stream.truncate(4*1024*1024)
        stream.write(b'RDK-BLOCK-TEST-v1')
    def boot(name, marker, readonly=False):
        log = args.output_dir / (name+'.uart')
        command = ['qemu-system-riscv64','-machine','virt','-cpu','rv64','-m','256M','-bios','none','-kernel',str(kernel),'-nographic','-monitor','none','-global','virtio-mmio.force-legacy=false','-drive',f'file={disk},format=raw,if=none,id=d,cache=writeback'+(',readonly=on' if readonly else ''),'-device','virtio-blk-device,drive=d']
        (args.output_dir / (name+'.command.txt')).write_text(repr(command)+'\n')
        with log.open('wb') as output:
            process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
            started = time.monotonic()
            cpu_before = qemu_cpu_ticks(process.pid)
            try:
                deadline = time.monotonic()+args.timeout_seconds
                while time.monotonic()<deadline:
                    data = log.read_bytes()
                    if b'RDK:STORAGE:USER:FAIL' in data or process.poll() is not None:
                        raise RuntimeError(f'{name} failed; see {log}')
                    proofs = [
                        marker, b'RDK:BOOT:OK', b'RDK:STORAGE:PEER:CONCURRENT:OK',
                        b'RDK:STORAGE:RECOVERED', b'RDK:M006:MEM:LIVE_PAGES=0x00000000',
                    ]
                    if expect_kernel_irq:
                        proofs.append(b'RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK')
                    if expect_storage_soak:
                        proofs.append(f'RDK:STORAGE:PEER:SOAK:{storage_soak_rounds}:OK'.encode())
                    if all(proof in data for proof in proofs):
                        elapsed = time.monotonic() - started
                        cpu_after = qemu_cpu_ticks(process.pid)
                        cpu_percent = 100 * (cpu_after - cpu_before) / clock_ticks / elapsed
                        metrics = (
                            f'duration_s={elapsed:.2f} '
                            f'qemu_host_cpu_pct={cpu_percent:.2f}\n'
                        )
                        (args.output_dir / (name + '.cpu.txt')).write_text(metrics)
                        print('RDK:BLOCK:CPU', name, metrics.strip())
                        break
                    time.sleep(.05)
                else:
                    raise TimeoutError(name)
            finally:
                process.kill()
                process.wait()
        print('RDK:BLOCK:IO:TEST:OK',name)
    boot('write-flush-read', b'RDK:STORAGE:USER:RW:FLUSH:OK')
    with disk.open('rb') as stream:
        if stream.read(17) != b'RDK-BLOCK-TEST-v1':
            raise RuntimeError('guard sector modified')
        stream.seek(512)
        if stream.read(512) != pattern:
            raise RuntimeError('host disk content mismatch')
    boot('restart', b'RDK:STORAGE:USER:RW:FLUSH:OK')
