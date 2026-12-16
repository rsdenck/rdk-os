#!/usr/bin/env python3
"""Prove real guest allocator exhaustion and supervised restart recovery."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--kernel', type=Path, default=Path('kernel.bin'))
parser.add_argument('--output-dir', type=Path, required=True)
parser.add_argument('--timeout', type=int, default=20)
args = parser.parse_args()
args.output_dir.mkdir(parents=True, exist_ok=True)
kernel = args.kernel.resolve()
log = args.output_dir / 'oom.uart'
(args.output_dir / 'kernel.sha256').write_text(hashlib.sha256(kernel.read_bytes()).hexdigest()+'\n')
(args.output_dir / 'qemu-version.txt').write_bytes(subprocess.check_output(['qemu-system-riscv64', '--version']))
command = ['qemu-system-riscv64', '-machine', 'virt', '-m', '256M', '-smp', '1',
           '-cpu', 'rv64', '-bios', 'none', '-kernel', str(kernel), '-nographic',
           '-monitor', 'none', '-nic', 'none']
(args.output_dir / 'command.txt').write_text(repr(command)+'\n')
markers = [b'RDK:M006:MEM:OOM:SERVICE1:FAULTED',
           b'RDK:M006:MEM:OOM:SERVICES2:FAULTED',
           b'RDK:M006:MEM:OOM:EXHAUSTED',
           b'RDK:M006:MEM:OOM:RESTARTS2:DEFERRED',
           b'RDK:M006:MEM:OOM:FRAGMENTED',
           b'RDK:M006:MEM:OOM:SERVICE1:RECOVERED',
           b'RDK:M006:MEM:OOM:SERVICE2:RECOVERED',
           b'RDK:M006:MEM:OOM:RECLAIMED']
markers.extend(
    f'RDK:M006:MEM:OOM:SOAK:ROUND=0x{round_number:08x}:OK'.encode()
    for round_number in range(1, 101)
)
markers.append(b'RDK:M006:MEM:OOM:SOAK:100:OK')
markers.append(b'RDK:M006:MEM:OOM:SELFTEST:HALTED')
with log.open('wb') as output:
    vm = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic() + args.timeout
        while time.monotonic() < deadline:
            data = log.read_bytes()
            if vm.poll() is not None:
                raise RuntimeError(f'QEMU exited before proof, see {log}')
            if (b'RDK:BOOT:PANIC' in data or b'RDK:BOOT:SELFTEST_FAIL' in data
                    or b'RDK:M006:MEM:OOM:FAIL' in data
                    or b'RDK:TRAP:unexpected' in data):
                raise RuntimeError(f'guest reported failure, see {log}')
            if all(marker in data for marker in markers):
                time.sleep(.25)
                data = log.read_bytes()
                if (b'RDK:BOOT:PANIC' in data or b'RDK:BOOT:SELFTEST_FAIL' in data
                        or b'RDK:M006:MEM:OOM:FAIL' in data
                        or b'RDK:TRAP:unexpected' in data):
                    raise RuntimeError(f'guest reported failure after proof, see {log}')
                break
            time.sleep(.02)
        else:
            raise TimeoutError(f'OOM proof markers missing, see {log}')
    finally:
        vm.terminate()
        try:
            vm.wait(timeout=3)
        except subprocess.TimeoutExpired:
            vm.kill()
            vm.wait()
data = log.read_bytes()
positions = [data.index(marker) for marker in markers]
if positions != sorted(positions):
    raise RuntimeError(f'OOM proof markers out of order, see {log}')
print('RDK:M006:MEM:OOM:TEST:OK')
print('kernel_sha256='+hashlib.sha256(kernel.read_bytes()).hexdigest())
print('uart='+str(log))
