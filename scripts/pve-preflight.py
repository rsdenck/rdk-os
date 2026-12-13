#!/usr/bin/env python3
"""Read-only Proxmox architecture preflight; never creates or changes a VM."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--kernel', type=Path, default=Path('kernel.bin'))
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()

def run(command):
    result = subprocess.run(command, capture_output=True, text=True, timeout=20)
    if result.returncode:
        raise RuntimeError(f'{command[0]} failed: {result.stderr.strip()}')
    return result.stdout

try:
    help_text = run(['qm', 'help', 'create'])
    match = re.search(r'-arch\s+<([^>]+)>', help_text)
    if not match:
        raise RuntimeError('cannot identify supported VM architectures')
    supported = [value.strip() for value in match.group(1).split('|')]
    # Current image contract: raw RV64. A port must update this explicit target.
    target = 'riscv64'
    report = {
        'host_architecture': platform.machine(),
        'proxmox_version': run(['pveversion']).strip(),
        'managed_architectures': supported,
        'kernel_target': target,
        'kernel_sha256': hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
        'native_managed_vm_supported': target in supported,
        'status': 'ready' if target in supported else 'blocked_architecture',
        'next_step': 'Port and validate x86-64 guest boot, or explicitly classify RV64 emulation inside a dedicated VM as nested emulation.',
        'mutations': False,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))
except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
    parser.exit(1, f'preflight failed: {error}\n')
