"""Windows: install the delivered wheel bundle with an explicit Python only."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def check(bundle):
    with tempfile.TemporaryDirectory(prefix="Cansim offline setup ") as folder:
        root = Path(folder) / "Vector tools"
        shutil.copytree(bundle, root)
        env = {**os.environ, "PATH": str(Path(os.environ["SystemRoot"]) / "System32")}
        command = [
            os.environ["COMSPEC"],
            "/d",
            "/c",
            "setup-windows.cmd",
            sys.executable,
        ]
        subprocess.run(command, cwd=root, env=env, check=True)
        python = root / ".venv/Scripts/python.exe"

        # -I proves this consumes the installed wheel, not the adjacent source.
        def cli(*args):
            result = subprocess.check_output(
                [str(python), "-I", "-m", "cansim_vector.cli", *args],
                cwd=folder,
                env=env,
                text=True,
            )
            return json.loads(result)

        cli("example", "--output", str(root / "practice"))
        project = str(root / "practice/demo.json")
        if cli("preview", "--project", project)["frame"]["data_hex"] != "f40101":
            raise ValueError("Installed preview does not match the fixture")
        cli("rehearse", "--project", project)
        refused = subprocess.run(
            command, cwd=root, env=env, capture_output=True, text=True, check=False
        )
        if refused.returncode == 0 or "already exists" not in refused.stderr:
            raise ValueError("Existing environment was not refused")
        wrong = Path(folder) / "Wrong ABI"
        wrong.mkdir()
        for name in ("setup-windows.cmd", "setup_windows.py"):
            shutil.copyfile(root / name, wrong / name)
        (wrong / "python-version.txt").write_text("3.12\n")
        incompatible = subprocess.run(
            command, cwd=wrong, env=env, capture_output=True, text=True, check=False
        )
        if incompatible.returncode == 0 or (wrong / ".venv").exists():
            raise ValueError(
                "Incompatible interpreter was not refused before installation"
            )
    print(
        "Explicit interpreter, offline pinned wheels, installed rehearsal and no-overwrite/ABI refusals passed. No hardware."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    check(parser.parse_args().bundle.resolve())
