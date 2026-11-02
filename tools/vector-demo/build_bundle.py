"""Build a portable Windows/Python3.12 wheel bundle without running hardware."""

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("--output", required=True, type=Path, help="new output directory")
args = p.parse_args()
source = Path(__file__).resolve().parent
out = args.output.resolve()
out.mkdir(parents=True, exist_ok=False)
wheels = out / "wheels"
wheels.mkdir()
subprocess.run(
    [
        sys.executable,
        "-m",
        "pip",
        "wheel",
        "--no-deps",
        "--wheel-dir",
        str(wheels),
        str(source),
    ],
    check=True,
)
subprocess.run(
    [
        sys.executable,
        "-m",
        "pip",
        "download",
        "--only-binary=:all:",
        "--platform",
        "win_amd64",
        "--python-version",
        "312",
        "--implementation",
        "cp",
        "--abi",
        "cp312",
        "--dest",
        str(wheels),
        "-r",
        str(source / "requirements-lock.txt"),
    ],
    check=True,
)
for name in ("README.md", "setup-windows.cmd", "requirements-lock.txt"):
    shutil.copyfile(source / name, out / name)
shutil.copytree(
    source / "tests", out / "tests", ignore=shutil.ignore_patterns("__pycache__")
)
# Tests resolve bundled fixtures relative to their source package, without Git.
shutil.copytree(
    source / "cansim_vector",
    out / "cansim_vector",
    ignore=shutil.ignore_patterns("__pycache__"),
)
shutil.make_archive(str(out), "zip", root_dir=out)
print(out.with_suffix(".zip"))
