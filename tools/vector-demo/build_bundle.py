"""Build a version-matched portable Windows wheel bundle without hardware."""

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("--output", required=True, type=Path, help="new output directory")
p.add_argument("--python-version", choices=("3.11", "3.12"), default="3.12")
args = p.parse_args()
python_tag = args.python_version.replace(".", "")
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
        python_tag,
        "--implementation",
        "cp",
        "--abi",
        f"cp{python_tag}",
        "--dest",
        str(wheels),
        "-r",
        str(source / "requirements-lock.txt"),
    ],
    check=True,
)
for name in (
    "README.md",
    "requirements-lock.txt",
    "setup-windows.cmd",
    "setup_windows.py",
):
    shutil.copyfile(source / name, out / name)
# Both launcher selection and explicit-interpreter validation use this ABI.
(out / "python-version.txt").write_text(args.python_version + "\n", encoding="utf-8")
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
