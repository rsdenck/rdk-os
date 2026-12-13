#!/usr/bin/env python3
"""Build and run the AArch64 early entry proof, preserving UART and ELF."""
import argparse
import hashlib
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output-dir', type=Path, required=True)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
out = args.output_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
obj, elf = out / 'boot.o', out / 'boot.elf'
subprocess.run(['aarch64-linux-gnu-as', '-o', str(obj), str(root/'kernel/arch/aarch64/boot.S')], check=True)
subprocess.run(['aarch64-linux-gnu-ld', '-T', str(root/'kernel/arch/aarch64/linker.ld'), '-o', str(elf), str(obj)], check=True)
command = ['qemu-system-aarch64', '-machine', 'virt', '-cpu', 'cortex-a72', '-m', '256M', '-nographic', '-monitor', 'none', '-nic', 'none', '-kernel', str(elf)]
(out/'command.txt').write_text(repr(command)+'\n')
(out/'sha256.txt').write_text(hashlib.sha256(elf.read_bytes()).hexdigest()+'\n')
(out/'qemu-version.txt').write_bytes(subprocess.check_output(['qemu-system-aarch64','--version']))
returncode = None
try:
    result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=5)
    output = result.stdout
    returncode = result.returncode
except subprocess.TimeoutExpired as error:
    output = error.output or b''
(out/'boot.uart').write_bytes(output)
(out/'exit-status.txt').write_text('timeout\n' if returncode is None else f'exit={returncode}\n')
if returncode is not None:
    raise RuntimeError(f'QEMU exited unexpectedly ({returncode}): {output.decode(errors="replace")}')
if b'RDK:AARCH64:EARLY_BOOT:OK' not in output:
    raise RuntimeError('AArch64 boot proof missing; inspect UART')
print('RDK:AARCH64:EARLY_BOOT:TEST:OK')
