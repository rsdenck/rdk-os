#!/usr/bin/env python3
"""Measure host QEMU CPU after supervisor recovery on a single emulated hart."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--kernel", type=Path, default=Path(os.getenv("KERNEL_BIN", "kernel.bin")))
parser.add_argument("--output-dir", type=Path, required=True)
parser.add_argument("--baseline", action="store_true", help="measure an older kernel without idle markers")
args = parser.parse_args()
args.output_dir.mkdir(parents=True, exist_ok=True)
log = args.output_dir / "idle.uart"
cmd = ["qemu-system-riscv64", "-machine", "virt", "-cpu", "rv64", "-smp", "1",
       "-m", "256M", "-bios", "none", "-kernel", str(args.kernel), "-nographic",
       "-monitor", "none", "-nic", "none"]


def cpu_seconds(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


with log.open("wb") as out, subprocess.Popen(cmd, stdout=out) as vm:
    try:
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            trace = log.read_bytes()
            if vm.poll() is not None or b":FAIL" in trace or b":PANIC" in trace:
                raise RuntimeError(f"boot failed, see {log}")
            if (trace.count(b"RDK:INIT:SERVICE:RESTARTS_EXHAUSTED") == 2
                    and b"RDK:USER:CLI:PONG:OK" in trace
                    and (args.baseline or (b"RDK:M006:IDLE:OK" in trace
                                           and b"RDK:M006:MEM:LIVE_PAGES=0x00000000" in trace
                                           and b"RDK:M006:SPIN:RETIRED" in trace))):
                break
            time.sleep(.05)
        else:
            raise TimeoutError(f"no steady state, see {log}")
        start = time.monotonic()
        cpu = cpu_seconds(vm.pid)
        time.sleep(5)
        elapsed = time.monotonic() - start
        percent = round((cpu_seconds(vm.pid) - cpu) * 100 / elapsed, 2)
        report = dict(kernel_sha256=hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
                      wall_seconds=round(elapsed, 3), qemu_cpu_percent=percent,
                      baseline=args.baseline)
        print(json.dumps(report))
        (args.output_dir / "cpu.json").write_text(json.dumps(report, indent=2) + "\n")
        trace = log.read_bytes()
        if vm.poll() is not None or any(m in trace for m in (b":FAIL", b":PANIC", b":unexpected")):
            raise RuntimeError(f"guest failed, see {log}")
        if not args.baseline and (percent > 30 or b"RDK:M006:IDLE:ALIVE" not in trace
                                  or b"RDK:M006:MEM:IDLE_PAGES=0x00000000" not in trace):
            raise RuntimeError(f"idle regression or timer stopped, see {log}")
    finally:
        vm.terminate()
        try:
            vm.wait(timeout=3)
        except subprocess.TimeoutExpired:
            vm.kill()
            vm.wait()
