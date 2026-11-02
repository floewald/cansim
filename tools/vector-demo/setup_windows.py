"""Validate the selected interpreter, then install locally from offline wheels."""

import os
import platform
import struct
import subprocess
import sys
from pathlib import Path


def check_interpreter(expected):
    if expected not in ("3.11", "3.12"):
        raise ValueError(
            "Unknown bundle Python version. Use an intact matching bundle."
        )
    if (
        tuple(sys.version_info[:2]) != tuple(int(n) for n in expected.split("."))
        or struct.calcsize("P") != 8
        or platform.python_implementation() != "CPython"
        or sys.platform != "win32"
    ):
        raise ValueError(
            "This bundle requires Windows CPython "
            + expected
            + " (64-bit). Select its python.exe explicitly; nothing was installed."
        )


def install(root):
    check_interpreter((root / "python-version.txt").read_text().strip())
    venv = root / ".venv"
    # Atomic reservation also rejects existing directories and dangling links.
    # Never clear an existing environment or fall back to the caller's Python.
    try:
        venv.mkdir()
    except FileExistsError:
        raise ValueError(
            ".venv already exists. Use it explicitly or extract a fresh bundle; no files were changed."
        ) from None
    subprocess.run([sys.executable, "-m", "venv", str(venv)], check=True)
    subprocess.run(
        [
            str(venv / "Scripts/python.exe"),
            "-m",
            "pip",
            "--isolated",
            "install",
            "--no-index",
            "--no-cache-dir",
            "--only-binary=:all:",
            "--find-links",
            str(root / "wheels"),
            "-r",
            str(root / "requirements-lock.txt"),
            "cansim-vector-demo==0.1.0",
        ],
        env={**os.environ, "PIP_CONFIG_FILE": os.devnull},
        check=True,
    )


def main():
    try:
        install(Path(__file__).resolve().parent)
    except (ValueError, OSError) as error:
        # OS exception details may include local paths; validation text is ours.
        print(
            str(error)
            if isinstance(error, ValueError)
            else "Setup could not access the bundle. Check local permissions.",
            file=sys.stderr,
        )
        return 1
    except subprocess.CalledProcessError:
        print(
            "Offline setup failed. Keep the failure output locally. A partial .venv is retained; use a fresh bundle folder for a new attempt.",
            file=sys.stderr,
        )
        return 1
    print(
        "Installed locally. Read README.md, then try the software-only example and rehearsal."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
