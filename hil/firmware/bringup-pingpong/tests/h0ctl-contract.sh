#!/usr/bin/env bash
# Fast no-hardware checks for h0ctl's explicit safety boundary.
set -euo pipefail

readonly TEST_DIRECTORY="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly H0CTL="${TEST_DIRECTORY}/../tools/h0ctl"
readonly OUTPUT_FILE="$(mktemp -t cansim-h0ctl-contract.XXXXXX)"

cleanup() {
  rm -f "${OUTPUT_FILE}"
}
trap cleanup EXIT

fail() {
  printf 'h0ctl contract test: %s\n' "$*" >&2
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

expect_success "${H0CTL}" help
expect_success "${H0CTL}" ports
expect_failure_containing "refusing port" \
  "${H0CTL}" safe-flash --port /dev/cu.Bluetooth-Incoming-Port
expect_failure_containing "unknown role" \
  "${H0CTL}" physical-build --role not-a-role
expect_failure_containing "requires --role ping|pong --port <device> --isolated-bench" \
  "${H0CTL}" physical-flash --role ping --port /dev/cu.usbserial-not-used
