#!/usr/bin/env bash
# Shipping checks only: no SDK activation, serial opening, or hardware needed.
set -euo pipefail
test_root="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"

fail() { printf 'SDK defaults contract: %s\n' "$*" >&2; exit 1; }
for project in bringup-pingpong h1-gateway h1-motor-ecu; do
  defaults="hil/firmware/${project}/sdkconfig.defaults"
  # --no-index also checks the rule once the input is tracked; otherwise Git
  # would skip tracked paths and hide a regression in the ignore exception.
  if git -C "${test_root}" -c core.excludesFile=/dev/null check-ignore --no-index -q "${defaults}"; then
    fail "required baseline is ignored: ${defaults}"
  fi
  git -C "${test_root}" ls-files --error-unmatch "${defaults}" >/dev/null 2>&1 ||
    fail "required baseline is not shipped in the index: ${defaults}"
  [[ -f "${test_root}/${defaults}" ]] || fail "missing ${defaults}"
  rg -qx 'CONFIG_IDF_TARGET="esp32"' "${test_root}/${defaults}" || fail "wrong target: ${defaults}"
  rg -qx 'CONFIG_FREERTOS_HZ=1000' "${test_root}/${defaults}" || fail "wrong tick rate: ${defaults}"
  # Baselines must not silently enable physical/controller/servo authority.
  if rg -q '^CONFIG_' "${test_root}/${defaults}" &&
     rg '^CONFIG_' "${test_root}/${defaults}" | rg -v '^(CONFIG_IDF_TARGET="esp32"|CONFIG_FREERTOS_HZ=1000)$' >/dev/null; then
    fail "unexpected baseline configuration: ${defaults}"
  fi
  for generated in sdkconfig sdkconfig.old sdkconfig.defaults.local build-safe/sdkconfig; do
    git -C "${test_root}" -c core.excludesFile=/dev/null check-ignore --no-index -q \
      "hil/firmware/${project}/${generated}" || fail "generated/local configuration is not ignored: ${project}/${generated}"
  done
done
for local_config in hil/firmware/h1-common/h1_board_config.local.h \
  hil/firmware/h1-common/h1_port_bindings.local \
  hil/firmware/bringup-pingpong/main/h0_board_config.local.h; do
  git -C "${test_root}" -c core.excludesFile=/dev/null check-ignore --no-index -q "${local_config}" ||
    fail "physical operator configuration is not ignored: ${local_config}"
done
printf 'SDK defaults contract: PASS (three shipped baselines; generated/local inputs remain ignored)\n'
