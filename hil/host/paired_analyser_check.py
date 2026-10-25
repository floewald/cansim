"""Opt-in single normal-image pair. CLI approval flag is not operator permission.

Before invoking, freshly confirm the bench/ownership under hil/host/README.md.
No reset, flash, ECU access, Arm, motor command or retry is part of this tool.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

from analyser_opening_gate import run
from analyser_pair_verification import verify_pair, verify_supervisor

ANALYSER = "target/cansim/handshake-progress-20261024-63hFUH/analyse.py"
ANALYSER_SHA256 = "5c46da400a49301cfc0c768642d047df7fa0c1ca0f7efc95d8115e337fd668e3"


def write_json(path, value):
    with path.open("x") as output:
        json.dump(value, output, indent=2)


def analyse_saved(root, repo):
    path = repo / ANALYSER
    source = path.read_text()
    if hashlib.sha256(path.read_bytes()).hexdigest() != ANALYSER_SHA256:
        raise ValueError("saved offline analyser identity changed")
    root_line = "root = Path(__file__).resolve().parent"
    if source.count(root_line) != 1:
        raise ValueError("saved analyser layout changed")
    # Only substitute input root. Original saved source and concern evidence
    # remain byte-identical; no historical output is rewritten.
    source = "import sys\n" + source.replace(root_line, "root = Path(sys.argv[1])")
    with (root / "analysis.json").open("xb") as output, (root / "analysis.stderr").open("xb") as error:
        subprocess.run([sys.executable, "-c", source, str(root)],
                       stdout=output, stderr=error, check=True, timeout=30,
                       env={**os.environ, "PYTHONOPTIMIZE": "0"})
    return json.loads((root / "analysis.json").read_text())


def source_manifest(repo):
    scripts = [Path(__file__), *[Path(__file__).with_name(name) for name in
               ("analyser_opening_gate.py", "analyser_readiness.py", "analyser_pair_verification.py")], repo / ANALYSER]
    hashes = {str(path.relative_to(repo)): hashlib.sha256(path.read_bytes()).hexdigest() for path in scripts}
    if hashes[ANALYSER] != ANALYSER_SHA256:
        raise ValueError("saved offline analyser identity changed")
    return hashes


def check_once(root, repo, *, approved=False):
    if not approved:
        raise ValueError("fresh explicit single-run approval required")
    root, repo = root.resolve(), repo.resolve()
    # Keep generated physical evidence out of source/history and never reuse
    # a previous attempt. Creation failure occurs before any capture/port open.
    if not root.is_relative_to(repo / "target/cansim") or root == repo / "target/cansim":
        raise ValueError("output must be a new child directory of target/cansim")
    hashes = source_manifest(repo)
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=repo, capture_output=True,
                          text=True, check=True, timeout=3).stdout.strip()
    dirty = subprocess.run(["git", "diff", "HEAD", "--name-only"], cwd=repo, capture_output=True,
                           text=True, check=True, timeout=3).stdout.splitlines()
    root.mkdir()
    write_json(root / "invocation-manifest.json", dict(source_head=head, tracked_changes=dirty,
        source_sha256=hashes, installed_profile_basis="last-restored normal0ef2118/app63f8d9c8 plus fresh operator confirmation, not readback",
        scope="one25s/2MHz capture and one gateway0001 RX-only opening; no retry/reset/flash/Arm/ECU access",
        non_claim="No GPIO25/26 diagnostic witnesses; no watchdog resolution or long-run/servo acceptance"))
    try:
        run(root, repo)
        verify_supervisor([json.loads(line) for line in (root / "parent-receipts.jsonl").read_text().splitlines()])
        analysis = analyse_saved(root, repo)
        result = verify_pair(root, repo, root, analysis)
        write_json(root / "verification.json", result)
        return result
    except Exception as error:
        write_json(root / "failure.json", dict(error_type=type(error).__name__, reason=str(error),
                   non_claim="Attempt incomplete/failed; no retry or ownership-release inference"))
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--approved-single-rx-check", action="store_true", required=True)
    parser.add_argument("--output", type=Path, required=True, help="new directory under target/cansim")
    args = parser.parse_args()
    result = check_once(args.output, Path(__file__).resolve().parents[2], approved=args.approved_single_rx_check)
    print(f"PASS: one paired RX check, frames={result['frames']}; not watchdog/long-run acceptance")


if __name__ == "__main__":
    main()
