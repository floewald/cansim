#!/usr/bin/env bash
# No-hardware checks for h1ctl's role/port/isolation guards.
set -euo pipefail

readonly TEST_DIRECTORY="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly H1CTL="${TEST_DIRECTORY}/../tools/h1ctl"
readonly OUTPUT_FILE="$(mktemp -t cansim-h1ctl-contract.XXXXXX)"

cleanup() {
  rm -f "${OUTPUT_FILE}"
}
trap cleanup EXIT

fail() {
  printf 'h1ctl contract test: %s\n' "$*" >&2
  exit 1
}

expect_success() {
  "$@" >"${OUTPUT_FILE}" 2>&1 || {
    cat "${OUTPUT_FILE}" >&2
    fail "expected success: $*"
  }
}

expect_failure_containing() {
  local expected="$1"
  shift
  if "$@" >"${OUTPUT_FILE}" 2>&1; then
    fail "expected failure: $*"
  fi
  grep -Fq "${expected}" "${OUTPUT_FILE}" || {
    cat "${OUTPUT_FILE}" >&2
    fail "failure output did not contain ${expected}"
  }
}

expect_success "${H1CTL}" help
expect_success "${H1CTL}" ports
expect_failure_containing "unknown role" \
  "${H1CTL}" physical-build --role not-a-role
expect_failure_containing "refusing port" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "requires --role gateway|motor-ecu --port <device> --isolated-bench" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "does not exist or is not a character device" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.usbserial-not-used --isolated-bench
