#!/usr/bin/env python3
"""Prove real guest allocator exhaustion and supervised restart recovery."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import time
import os

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--kernel', type=Path, default=Path('kernel.bin'))
parser.add_argument('--output-dir', type=Path, required=True)
parser.add_argument('--timeout', type=int, default=90)
parser.add_argument('--rounds', type=int, default=int(os.environ.get('RDK_OOM_SOAK_ROUNDS', '100')))
args = parser.parse_args()
if args.rounds not in (100, 500, 1000):
    parser.error('--rounds precisa ser 100, 500 ou 1000 e corresponder ao build')
if not 1 <= args.timeout <= 3600:
    parser.error('--timeout precisa estar entre 1 e 3600 segundos')
args.output_dir.mkdir(parents=True, exist_ok=True)
kernel = args.kernel.resolve()
log = args.output_dir / 'oom.uart'
(args.output_dir / 'kernel.sha256').write_text(hashlib.sha256(kernel.read_bytes()).hexdigest()+'\n')
(args.output_dir / 'qemu-version.txt').write_bytes(subprocess.check_output(['qemu-system-riscv64', '--version']))
(args.output_dir / 'rounds.txt').write_text(f'{args.rounds}\n')
(args.output_dir / 'command.txt').write_text(f'RDK_OOM_SOAK_ROUNDS={args.rounds} python3 scripts/test-memory-oom.py --output-dir {args.output_dir} --timeout {args.timeout}\n')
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
    for round_number in range(1, args.rounds + 1)
)
markers.append(f'RDK:M006:MEM:OOM:SOAK:{args.rounds}:OK'.encode())
markers.append(b'RDK:M006:MEM:OOM:SELFTEST:HALTED')
with log.open('wb') as output:
    vm = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
    clock_ticks = os.sysconf('SC_CLK_TCK')
    cpu_start = Path(f'/proc/{vm.pid}/stat').read_text()
    cpu_start_fields = cpu_start[cpu_start.rfind(')') + 2:].split()
    cpu_before = int(cpu_start_fields[11]) + int(cpu_start_fields[12])
    started = time.monotonic()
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
                elapsed = time.monotonic() - started
                cpu_end = Path(f'/proc/{vm.pid}/stat').read_text()
                cpu_end_fields = cpu_end[cpu_end.rfind(')') + 2:].split()
                cpu_after = int(cpu_end_fields[11]) + int(cpu_end_fields[12])
                cpu_pct = 100 * (cpu_after - cpu_before) / clock_ticks / elapsed
                (args.output_dir / 'metrics.txt').write_text(
                    f'duration_seconds={elapsed:.2f}\nqemu_host_cpu_percent={cpu_pct:.2f}\n')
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
print((args.output_dir / 'metrics.txt').read_text(), end='')
print('kernel_sha256='+hashlib.sha256(kernel.read_bytes()).hexdigest())
print('uart='+str(log))
