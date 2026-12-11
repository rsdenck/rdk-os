#!/usr/bin/env python3
"""Verify guest block discovery with an isolated 4 MiB disposable disk."""
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory(prefix="rdk-block-") as directory:
    disk = Path(directory) / "disk.raw"
    with disk.open("wb") as stream:
        stream.truncate(4 * 1024 * 1024)
    for present in (False, True):
        command = ["qemu-system-riscv64", "-machine", "virt", "-cpu", "rv64",
                   "-m", "256M", "-bios", "none", "-kernel", str(ROOT / "kernel.bin"),
                   "-nographic", "-monitor", "none",
                   "-global", "virtio-mmio.force-legacy=false"]
        if present:
            command += ["-drive", f"file={disk},format=raw,if=none,id=testdisk",
                        "-device", "virtio-blk-device,drive=testdisk"]
        try:
            result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    timeout=20, check=False)
            raise RuntimeError(f"QEMU exited unexpectedly: {result.returncode}")
        except subprocess.TimeoutExpired as error:
            output = error.output or b""
        expected = b"RDK:BLOCK:DISCOVERED" if present else b"RDK:BLOCK:ABSENT"
        assert expected in output and b"RDK:BOOT:OK" in output, output.decode(errors="replace")
        if present:
            assert b"RDK:BLOCK:CAPACITY_SECTORS=0x00002000" in output, output.decode(errors="replace")
        print(f"RDK:BLOCK:TEST:OK disk_present={present}")
