#!/usr/bin/env python3
"""Verify guest block discovery with an isolated 4 MiB disposable disk."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--output-dir", type=Path, required=True, help="diretório para UART e metadados")
args = parser.parse_args()
args.output_dir.mkdir(parents=True, exist_ok=True)
kernel = Path(os.environ.get("KERNEL_BIN", str(ROOT / "kernel.bin"))).resolve()
if not kernel.is_file():
    parser.error(f"kernel ausente: {kernel}")
(args.output_dir / "kernel.sha256").write_text(hashlib.sha256(kernel.read_bytes()).hexdigest() + "\n")
(args.output_dir / "qemu-version.txt").write_bytes(subprocess.check_output(["qemu-system-riscv64", "--version"]))
with tempfile.TemporaryDirectory(prefix="rdk-block-") as directory:
    disk = Path(directory) / "disk.raw"
    with disk.open("wb") as stream:
        stream.truncate(4 * 1024 * 1024)
    for scenario, present, modern in (("absent", False, True), ("modern", True, True), ("legacy", True, False)):
        command = ["qemu-system-riscv64", "-machine", "virt", "-cpu", "rv64",
                   "-m", "256M", "-bios", "none", "-kernel", str(kernel),
                   "-nographic", "-monitor", "none",
                   "-global", f"virtio-mmio.force-legacy={str(not modern).lower()}"]
        if present:
            command += ["-drive", f"file={disk},format=raw,if=none,id=testdisk",
                        "-device", "virtio-blk-device,drive=testdisk"]
        (args.output_dir / f"{scenario}.command.txt").write_text(repr(command) + "\n")
        try:
            result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    timeout=20, check=False)
            (args.output_dir / f"{scenario}.uart").write_bytes(result.stdout)
            raise RuntimeError(f"QEMU exited unexpectedly: {result.returncode}")
        except subprocess.TimeoutExpired as error:
            output = error.output or b""
        (args.output_dir / f"{scenario}.uart").write_bytes(output)
        expected = (b"RDK:BLOCK:DISCOVERED" if modern else b"RDK:BLOCK:UNSUPPORTED_TRANSPORT") if present else b"RDK:BLOCK:ABSENT"
        if expected not in output or b"RDK:BOOT:OK" not in output:
            raise RuntimeError(f"{scenario}: marcador ou boot ausente; consultar UART")
        if present and modern:
            if b"RDK:BLOCK:CAPACITY_SECTORS=0x00002000" not in output or b"RDK:BLOCK:CAPACITY_SECTORS_HIGH=0x00000000" not in output:
                raise RuntimeError("capacidade incorreta; consultar UART")
        if not modern and b"RDK:BLOCK:DISCOVERED" in output:
            raise RuntimeError("transporte legado aceito indevidamente")
        if b"RDK:STORAGE:USER:DENY:OK" not in output or b"RDK:STORAGE:USER:FAIL" in output:
            raise RuntimeError(f"{scenario}: storage authorization proof failed")
        if present and modern and b"RDK:STORAGE:USER:READ:OK" not in output:
            raise RuntimeError("userspace storage read missing")
        print(f"RDK:BLOCK:TEST:OK scenario={scenario}")
