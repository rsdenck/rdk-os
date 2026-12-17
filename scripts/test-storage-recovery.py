#!/usr/bin/env python3
"""Run only against a kernel built with RDK_STORAGE_RECOVERY_SELFTEST=1."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output-dir', type=Path, required=True)
parser.add_argument('--repeat', type=int, default=1,
                    help='repetições independentes em discos descartáveis')
args = parser.parse_args()
if not 1 <= args.repeat <= 20:
    parser.error('--repeat precisa estar entre 1 e 20')
args.output_dir.mkdir(parents=True, exist_ok=True)
kernel = Path(os.environ.get('KERNEL_BIN', 'kernel.bin')).resolve()
(args.output_dir / 'kernel.sha256').write_text(hashlib.sha256(kernel.read_bytes()).hexdigest()+'\n')
(args.output_dir / 'qemu-version.txt').write_bytes(
    subprocess.check_output(['qemu-system-riscv64', '--version']))


def make_disk(disk):
    with disk.open('wb') as stream:
        stream.truncate(4 * 1024 * 1024)
        stream.write(b'RDK-BLOCK-TEST-v1')


def boot(name, disk, marker):
    log = args.output_dir / (name + '.uart')
    command = [
        'qemu-system-riscv64', '-machine', 'virt', '-cpu', 'rv64', '-m', '256M',
        '-bios', 'none', '-kernel', str(kernel), '-nographic', '-monitor', 'none',
        '-global', 'virtio-mmio.force-legacy=false', '-drive',
        f'file={disk},format=raw,if=none,id=d,cache=writeback',
        '-device', 'virtio-blk-device,drive=d',
    ]
    (args.output_dir / (name + '.command.txt')).write_text(repr(command) + '\n')
    with log.open('wb') as output:
        process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 30
            runtime_markers = []
            if os.environ.get('RDK_EXPECT_STORAGE_IRQ') == '1':
                runtime_markers = [
                    b'RDK:M006:STORAGE:IRQ:DEFERRED_POLL:OK',
                    b'RDK:STORAGE:PEER:CONCURRENT:OK',
                ]
            while time.monotonic() < deadline:
                data = log.read_bytes()
                if (b'RDK:STORAGE:USER:FAIL' in data or b'RDK:BOOT:PANIC' in data
                        or b'panicked' in data or process.poll() is not None):
                    raise RuntimeError(f'{name} failed; see {log}')
                if (marker in data and b'RDK:BOOT:OK' in data
                        and all(required in data for required in runtime_markers)):
                    break
                time.sleep(.05)
            else:
                raise TimeoutError(name)
        finally:
            process.kill()
            process.wait()
    expected_markers = (
        'REVOKED_QUEUED', 'REVOKED_MALFORMED', 'REVOKED_ACTIVE',
        'CLIENT_EXIT', 'CANCEL_QUEUED',
        'INVALID_COMPLETION', 'INVALID_LENGTH', 'WRITE_UNCERTAIN:NO_REPLAY',
        'FLUSH_UNCERTAIN:NO_REPLAY', 'BUDGET_OFFLINE', 'DRAIN_OFFLINE',
        'RESET_REFUSED', 'SUITE',
    )
    for expected in expected_markers:
        if f'RDK:STORAGE:RECOVERY:{expected}:OK'.encode() not in data:
            raise RuntimeError(f'missing recovery marker {expected} in {log}')
    if os.environ.get('RDK_EXPECT_STORAGE_IRQ') == '1':
        marker = b'RDK:M006:STORAGE:IRQ:DEFERRED_POLL:OK'
        if marker not in data:
            raise RuntimeError(f'missing storage IRQ deferred poll marker in {log}')
    print('RDK:STORAGE:RECOVERY:TEST:OK', name)


def verify_disk(disk):
    with disk.open('rb') as stream:
        if stream.read(17) != b'RDK-BLOCK-TEST-v1':
            raise RuntimeError(f'{disk.name}: guard sector changed')
        stream.seek(512)
        if stream.read(512) != bytes(512):
            raise RuntimeError(f'{disk.name}: unrelated sector changed')
        if stream.read(512) != bytes(i ^ 0xa5 for i in range(256)) * 2:
            raise RuntimeError(f'{disk.name}: uncertain write content not observed')

with tempfile.TemporaryDirectory(prefix='rdk-io-') as directory:
    for run in range(1, args.repeat + 1):
        disk = Path(directory) / f'test-{run:02d}.raw'
        make_disk(disk)
        name = 'recovery-suite' if args.repeat == 1 else f'recovery-suite-{run:02d}'
        boot(name, disk, b'RDK:STORAGE:RECOVERY:SUITE:OK')
        verify_disk(disk)
