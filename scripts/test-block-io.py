#!/usr/bin/env python3
"""Run only against a kernel built with RDK_BLOCK_SELFTEST=1."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output-dir', type=Path, required=True)
args = parser.parse_args()
args.output_dir.mkdir(parents=True, exist_ok=True)
expect_irq = os.environ.get('RDK_EXPECT_BLOCK_IRQ') == '1'
irq_marker = b'RDK:M006:IRQ:VIRTIO_BLOCK:OK'
kernel = Path(os.environ.get('KERNEL_BIN', 'kernel.bin')).resolve()
(args.output_dir / 'kernel.sha256').write_text(hashlib.sha256(kernel.read_bytes()).hexdigest()+'\n')
(args.output_dir / 'qemu-version.txt').write_bytes(subprocess.check_output(['qemu-system-riscv64','--version']))
pattern = bytes((i * 37) & 255 for i in range(512))
with tempfile.TemporaryDirectory(prefix='rdk-io-') as directory:
    disk = Path(directory) / 'test.raw'
    with disk.open('wb') as stream:
        stream.truncate(4*1024*1024)
        stream.write(b'RDK-BLOCK-TEST-v1')
    def boot(name, marker, readonly=False, device_options='', drive_cache='writeback'):
        require_irq = expect_irq and name in ('write-flush-read', 'restart')
        log = args.output_dir / (name+'.uart')
        device = 'virtio-blk-device,drive=d'
        if device_options:
            device += ',' + device_options
        command = ['qemu-system-riscv64','-machine','virt','-cpu','rv64','-m','256M','-bios','none','-kernel',str(kernel),'-nographic','-monitor','none','-global','virtio-mmio.force-legacy=false','-drive',f'file={disk},format=raw,if=none,id=d,cache={drive_cache}'+(',readonly=on' if readonly else ''),'-device',device]
        (args.output_dir / (name+'.command.txt')).write_text(repr(command)+'\n')
        with log.open('wb') as output:
            process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
            try:
                deadline = time.monotonic()+20
                while time.monotonic()<deadline:
                    data = log.read_bytes()
                    if b'RDK:BLOCK:IO:FAIL' in data or process.poll() is not None:
                        raise RuntimeError(f'{name} failed; see {log}')
                    if marker in data and b'RDK:BOOT:OK' in data and (not require_irq or irq_marker in data):
                        break
                    time.sleep(.05)
                else:
                    missing = ' and IRQ marker' if require_irq and irq_marker not in data else ''
                    raise TimeoutError(name + missing)
            finally:
                process.kill()
                process.wait()
        print('RDK:BLOCK:IO:TEST:OK',name)
    boot('readonly', b'RDK:BLOCK:READONLY:OK', True)
    boot('flush-unsupported', b'RDK:BLOCK:FLUSH:UNSUPPORTED:OK', device_options='config-wce=off,write-cache=off', drive_cache='unsafe')
    boot('write-flush-read', b'RDK:BLOCK:WRITE:FLUSH:READ:OK')
    with disk.open('rb') as stream:
        if stream.read(17) != b'RDK-BLOCK-TEST-v1':
            raise RuntimeError('guard sector modified')
        stream.seek(512)
        if stream.read(512) != pattern:
            raise RuntimeError('host disk content mismatch')
    boot('restart', b'RDK:BLOCK:PERSIST:OK')
