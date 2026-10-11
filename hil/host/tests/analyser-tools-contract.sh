#!/usr/bin/env bash
set -euo pipefail

test_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
helper="$test_root/../analyser-tools"
fixtures="$test_root/fixtures/analyser-tools"
export CANSIM_PULSEVIEW="$fixtures/pulseview"
export CANSIM_SIGROK_CLI="$fixtures/sigrok-cli"

fail() {
    printf 'FAIL: %s\n' "$*" >&2
    exit 1
}

output=$(bash "$helper" check) || fail 'software check failed'
# macOS Bash 3.2 does not reliably make bare [[ ... ]] fatal under set -e.
# Each semantic assertion must explicitly fail; test it with a flag mutation.
[[ "$output" == *"PulseView: located"* ]] || fail 'PulseView location missing'
[[ "$output" == *"sigrok-cli: located"* ]] || fail 'CLI location missing'
[[ "$output" != *"pulseview-arg:"* ]] || fail 'check invoked PulseView'
[[ "$output" != *"UNEXPECTED_SIGROK_EXECUTION"* ]] || fail 'check invoked CLI'

expected=$(printf 'pulseview-arg:%s\n' -D -c -d demo)
output=$(bash "$helper" demo) || fail 'demo launch failed'
[[ "$output" == "$expected" ]] || fail 'demo argv changed'
expected=$(printf 'pulseview-arg:%s\n' -D -c)
output=$(bash "$helper" empty) || fail 'empty launch failed'
[[ "$output" == "$expected" ]] || fail 'empty argv changed'

# Failure isolation ensures each negative case runs instead of exiting the
# suite at the first production refusal.
expect_failure() {
    local expected_code=$1
    shift
    local output status
    if output=$("$@" 2>&1); then
        printf 'Expected refusal: %s\n' "$*" >&2
        exit 1
    else
        status=$?
    fi
    [[ "$status" == "$expected_code" ]] || fail 'wrong refusal exit code'
    [[ "$output" != *"pulseview-arg:"* ]] || fail 'refusal invoked PulseView'
    [[ "$output" != *"UNEXPECTED_SIGROK_EXECUTION"* ]] || fail 'refusal invoked CLI'
}
expect_failure 2 bash "$helper" scan
expect_failure 2 bash "$helper" demo --driver fx2lafw
expect_failure 2 bash "$helper" empty --restore
expect_failure 1 env CANSIM_PULSEVIEW="$fixtures/absent" bash "$helper" check
expect_failure 1 env CANSIM_PULSEVIEW="$fixtures/absent" bash "$helper" demo

# A frontend can emit the expected argv and still fail. Its stdout must never
# turn that exit into a passing launcher result.
for action in demo empty; do
    if output=$(CANSIM_TEST_FRONTEND_FAILURE=1 bash "$helper" "$action"); then
        fail "$action masked frontend failure"
    else
        status=$?
    fi
    [[ "$status" == 17 ]] || fail "$action did not propagate frontend exit"
    [[ "$output" == *'pulseview-arg:-D'* ]] || fail "$action failure missed guard flag"
done

# CLI is useful for later offline automation, not a requirement to open the GUI.
output=$(CANSIM_SIGROK_CLI="$fixtures/absent" bash "$helper" check) || fail 'optional CLI blocked check'
[[ "$output" == *"sigrok-cli: unavailable (optional)"* ]] || fail 'optional CLI not reported'
bash "$helper" help >/dev/null
printf 'PASS: no-execution check, no-scan argv, refusals, optional CLI\n'
