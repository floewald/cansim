"""Run packaged software from an extracted folder, without physical I/O."""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path


def check(folder):
    folder = folder.resolve()
    env = {
        key: value for key, value in os.environ.items() if key != "CANSIM_DESKTOP_TOKEN"
    }
    requests = [
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "windows-package-check", "version": "1"},
            },
        },
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}},
        {
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "cansim_session_inspect", "arguments": {}},
        },
    ]
    with tempfile.TemporaryDirectory(prefix="cansim smoke cwd ") as elsewhere:
        server = subprocess.run(
            [str(folder / "cansim-automation.exe")],
            input="".join(json.dumps(item) + "\n" for item in requests),
            capture_output=True,
            text=True,
            env=env,
            cwd=elsewhere,
            timeout=20,
            check=True,
        )
        replies = [json.loads(line) for line in server.stdout.splitlines()]
        assert len(replies) == 3 and all("error" not in reply for reply in replies)
        names = {tool["name"] for tool in replies[1]["result"]["tools"]}
        assert "cansim_servo_bench_prepare" in names
        assert "cansim_virtual_start" not in names, "read-only is the default"
        assert replies[2]["result"]["isError"] is False
        # A missing desktop grant must fail, never start a private fallback run.
        refused = subprocess.run(
            [
                str(folder / "cansim-automation.exe"),
                "--desktop-endpoint",
                "127.0.0.1:1",
            ],
            input="",
            capture_output=True,
            text=True,
            env=env,
            cwd=elsewhere,
            timeout=10,
            check=False,
        )
        assert refused.returncode != 0 and not refused.stdout
        assert "CANSIM_DESKTOP_TOKEN" in refused.stderr
        generated = Path(elsewhere) / "panel.json"
        example = folder / "examples/motor-workspace"
        subprocess.run(
            [
                sys.executable,
                str(example / "generate.py"),
                "--workspace",
                str(example / "rich-servo"),
                "--output",
                str(generated),
            ],
            check=True,
        )
        subprocess.run(
            [
                str(folder / "cansim-cli.exe"),
                "workspace",
                "validate",
                "--input",
                str(generated),
            ],
            cwd=elsewhere,
            check=True,
        )
        subprocess.run(
            [
                str(folder / "cansim-cli.exe"),
                "workspace",
                "run",
                "--input",
                str(generated),
                "--action",
                "high",
                "--duration-ms",
                "100",
            ],
            cwd=elsewhere,
            check=True,
            stdout=subprocess.DEVNULL,
        )
    print(
        "Packaged MCP, missing-grant refusal and Python -> CLI composition passed. No hardware."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
