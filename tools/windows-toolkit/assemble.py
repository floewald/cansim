"""Assemble existing Windows binaries; never compile, connect or grant access."""

import argparse
import hashlib
import io
import json
import shutil
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEMPLATES = Path(__file__).resolve().parent


def check_windows_executable(path):
    with path.open("rb") as stream:
        header = stream.read(64)
        if len(header) != 64 or header[:2] != b"MZ":
            raise ValueError(f"{path.name}: expected a Windows executable")
        offset = struct.unpack_from("<I", header, 0x3C)[0]
        if offset > 1024 * 1024:
            raise ValueError(f"{path.name}: invalid PE header offset")
        stream.seek(offset)
        if stream.read(6) != b"PE\0\0\x64\x86":
            raise ValueError(f"{path.name}: expected Windows x64 PE")


def write_workspace(out):
    generate = "${workspaceFolder}/examples/motor-workspace/generate.py"
    panel = "${workspaceFolder}/examples/motor-workspace/rich-servo"
    document = "${input:panelOutput}"
    tasks = [
        {
            "label": "Cansim: Open desktop",
            "type": "process",
            "command": "${workspaceFolder}/Cansim.exe",
            "problemMatcher": [],
        },
        {
            "label": "Cansim: Generate Python panel",
            "type": "process",
            "command": "${input:pythonExecutable}",
            "args": [generate, "--workspace", panel, "--output", document],
            "problemMatcher": [],
        },
        {
            "label": "Cansim: Validate generated panel",
            "type": "process",
            "command": "${workspaceFolder}/cansim-cli.exe",
            "args": ["workspace", "validate", "--input", document],
            "problemMatcher": [],
        },
        {
            "label": "Cansim: Rehearse generated panel (separate virtual run)",
            "type": "process",
            "command": "${workspaceFolder}/cansim-cli.exe",
            "args": [
                "workspace",
                "run",
                "--input",
                document,
                "--action",
                "high",
                "--duration-ms",
                "100",
            ],
            "problemMatcher": [],
        },
    ]
    workspace = {
        "folders": [{"path": "."}],
        "settings": {
            "files.exclude": {"source": True},
            "search.exclude": {"source": True},
        },
        "extensions": {"recommendations": ["GitHub.copilot", "ms-python.python"]},
        "tasks": {
            "version": "2.0.0",
            "tasks": tasks,
            "options": {"cwd": "${workspaceFolder}"},
            "inputs": [
                {
                    "id": "pythonExecutable",
                    "type": "promptString",
                    "description": "Python 3.11 python.exe path (no launcher required)",
                    "default": "python",
                },
                {
                    "id": "panelOutput",
                    "type": "promptString",
                    "description": "Panel JSON path (generation requires a NEW filename; validation/rehearsal uses that same file)",
                    "default": "examples/motor-workspace/copilot.workspace.json",
                },
            ],
        },
    }
    (out / "Cansim.code-workspace").write_text(json.dumps(workspace, indent=2) + "\n")
    (out / ".vscode").mkdir()
    (out / ".github").mkdir()
    (out / ".vscode/README.txt").write_text(
        "In Cansim: Project > Settings > AI/API access > Enable access.\n"
        "Choose VS Code / Copilot, then copy the configuration to .vscode/mcp.json here.\n"
        "This file contains a temporary credential. Keep it local and out of Git.\n"
        "Do not use a standalone MCP server when you intend to operate the desktop run.\n"
    )
    (out / ".gitignore").write_text(
        ".vscode/mcp.json\n.mcp.json\n.env*\n.local/\n**/.venv/\n**/__pycache__/\n"
        "recordings/\naudit*.jsonl\n*.exe\nvector-tools/wheels/\n"
    )
    shutil.copyfile(
        TEMPLATES / "copilot-instructions.md", out / ".github/copilot-instructions.md"
    )


def manifest(out, commit, variant):
    entries = {}
    for path in sorted(out.rglob("*")):
        if path.is_file():
            entries[path.relative_to(out).as_posix()] = hashlib.sha256(
                path.read_bytes()
            ).hexdigest()
    (out / "BUILD.json").write_text(
        json.dumps(
            {
                "source_commit": commit,
                "variant": variant,
                "platform": "windows-x86_64",
                "desktop_entry": "workbench-reset.html",
                "signed": False,
                "hardware_verified": False,
                "sha256": entries,
            },
            indent=2,
        )
        + "\n"
    )


def assemble(binaries, vector, output):
    if output.exists():
        raise ValueError(
            "Output must be a new directory; existing work is never overwritten."
        )
    for name in ("cansim-desktop.exe", "cansim-automation.exe", "cansim-cli.exe"):
        check_windows_executable(binaries / name)
    if (vector / "python-version.txt").read_text().strip() != "3.11":
        raise ValueError("Expected the Python 3.11 offline Vector bundle.")
    commit = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    subprocess.run(["git", "diff", "--quiet", "HEAD"], cwd=ROOT, check=True)
    # The source snapshot is committed material only, never local captures or tokens.
    archive = subprocess.check_output(
        ["git", "archive", "--format=zip", "HEAD"], cwd=ROOT
    )
    output.mkdir(parents=True)
    desktop = output / "cansim-desktop-windows-x64"
    desktop.mkdir()
    for source, dest in [
        ("cansim-desktop.exe", "Cansim.exe"),
        ("cansim-automation.exe", "cansim-automation.exe"),
        ("cansim-cli.exe", "cansim-cli.exe"),
    ]:
        shutil.copyfile(binaries / source, desktop / dest)
    for name in ("motor-workspace", "servo-workbench", "arxml", "virtual-project"):
        shutil.copytree(
            ROOT / "examples" / name,
            desktop / "examples" / name,
            ignore=shutil.ignore_patterns("__pycache__", "*.pyc"),
        )
    shutil.copytree(
        vector,
        desktop / "vector-tools",
        ignore=shutil.ignore_patterns("__pycache__", "*.pyc", ".venv"),
    )
    guide = (TEMPLATES / "START-HERE.txt").read_text().replace("@COMMIT@", commit)
    (desktop / "START-HERE.txt").write_text(guide)
    # Both variants contain identical executables. The second adds authoring aids
    # and the source tree, rather than maintaining another engine or API owner.
    copilot = output / "cansim-vscode-windows-x64"
    shutil.copytree(desktop, copilot)
    write_workspace(copilot)
    with zipfile.ZipFile(io.BytesIO(archive)) as source:
        source.extractall(copilot / "source")
    sums = []
    for folder, variant in ((desktop, "desktop"), (copilot, "vscode-copilot")):
        manifest(folder, commit, variant)
        zip_path = Path(shutil.make_archive(str(folder), "zip", root_dir=folder))
        with zipfile.ZipFile(zip_path) as check:
            if check.testzip() is not None:
                raise ValueError("ZIP integrity failure")
        sums.append(
            f"{hashlib.sha256(zip_path.read_bytes()).hexdigest()}  {zip_path.name}"
        )
    (output / "SHA256SUMS.txt").write_text("\n".join(sums) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binaries", type=Path, required=True)
    parser.add_argument("--vector", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    assemble(args.binaries.resolve(), args.vector.resolve(), args.output.resolve())
