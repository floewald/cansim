#!/usr/bin/env bash
# Native decoder checks using files only. Never select a hardware driver.
set -euo pipefail
repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
smoke="$repo_root/hil/host/tests/analyser-offline-smoke.py"
test_python=${CANSIM_SIGROK_TEST_PYTHON:-/opt/homebrew/bin/python3.12}
cli_bin="$repo_root/target/cansim/sigrok-prefix/bin"

"$test_python" "$smoke"
# No sigrok-cli on PATH: a relative override must run the validated local file,
# not another installation. This failed with FileNotFoundError before repair.
(
    cd "$cli_bin"
    PATH=/usr/bin:/bin "$test_python" "$smoke" --cli ./sigrok-cli
)
