#!/usr/bin/env bash
# Source-level guard checks for the H1 ESP-IDF wrappers; no SDK or board needed.
set -euo pipefail

readonly TEST_DIRECTORY="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly FIRMWARE_DIRECTORY="$(cd "${TEST_DIRECTORY}/.." && pwd)"

fail() {
  printf 'h1 firmware static contract: %s\n' "$*" >&2
  exit 1
}

expect_match() {
  local pattern="$1"
  local path="$2"
  rg -q -- "${pattern}" "${path}" || fail "missing '${pattern}' in ${path}"
}

expect_no_match() {
  local pattern="$1"
  local path="$2"
  if rg -q -- "${pattern}" "${path}"; then
    fail "unexpected '${pattern}' in ${path}"
  fi
}

readonly GATEWAY_TWAI="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_twai_espidf.c"
readonly GATEWAY_H2_TWAI="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_twai_h2_espidf.c"
readonly GATEWAY_MAIN="${FIRMWARE_DIRECTORY}/h1-gateway/main/app_main.c"
readonly GATEWAY_UART="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_uart_espidf.c"
readonly GATEWAY_PHYSICAL_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/h1-physical.defaults"
readonly GATEWAY_H2_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/h1-h2-tx.defaults"
readonly MOTOR_TWAI="${FIRMWARE_DIRECTORY}/h1-motor-ecu/main/h1_motor_twai_espidf.c"
readonly MOTOR_MAIN="${FIRMWARE_DIRECTORY}/h1-motor-ecu/main/app_main.c"

# The receive-only gateway normal mode exists only to ACK observed ECU traffic;
# it has zero TX queue slots and no controller transmit call. H2 TX is isolated
# in another source file and can be reached only through its Kconfig gate.
expect_match 'general\.tx_queue_len = 0' "${GATEWAY_TWAI}"
expect_no_match 'twai_transmit' "${GATEWAY_TWAI}"
expect_no_match 'twai_transmit' "${GATEWAY_MAIN}"
expect_match 'general\.tx_queue_len = 1' "${GATEWAY_H2_TWAI}"
expect_match 'h1_is_exact_motor_target' "${GATEWAY_H2_TWAI}"
expect_match 'twai_transmit' "${GATEWAY_H2_TWAI}"
expect_match 'CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE' "${GATEWAY_MAIN}"
expect_match '^CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=y$' "${GATEWAY_H2_DEFAULTS}"
expect_no_match 'ESP_LOG|printf\(|puts\(' "${FIRMWARE_DIRECTORY}/h1-gateway/main"
expect_match 'UART_NUM_0' "${GATEWAY_UART}"
expect_match 'h1_gateway_packet_encode' "${GATEWAY_UART}"
expect_match 'h1_gateway_fault_bench_damage' "${GATEWAY_UART}"
expect_match 'h1_gateway_fault_bench_capability_complete.*fault_bench, written' "${GATEWAY_UART}"
expect_match 'H1_FAULT_BENCH_ENABLED' "${GATEWAY_UART}"
expect_match 'h1_gateway_runtime_receive_uart_byte' "${GATEWAY_MAIN}"
expect_match 'h1_gateway_runtime_observe_classic' "${GATEWAY_MAIN}"
expect_match 'h1_gateway_runtime_note_unknown_loss' "${GATEWAY_MAIN}"
expect_match '^CONFIG_ESP_CONSOLE_NONE=y$' "${GATEWAY_PHYSICAL_DEFAULTS}"
expect_match '^CONFIG_LOG_DEFAULT_LEVEL_NONE=y$' "${GATEWAY_PHYSICAL_DEFAULTS}"
expect_match '^CONFIG_BOOTLOADER_LOG_LEVEL_NONE=y$' "${GATEWAY_PHYSICAL_DEFAULTS}"
expect_match 'H1_BOARD_ROLE_GATEWAY' "${GATEWAY_MAIN}"

# The opt-in v2 binding shares the observation-only controller, not H2 enqueue.
readonly GATEWAY_V2="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_session_v2_espidf.c"
readonly GATEWAY_V2_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/session-v2-rx.defaults"
expect_match 'h1_session_v2_profile.h' "${GATEWAY_V2}"
expect_match 'h1_gateway_twai_start_observation' "${GATEWAY_V2}"
expect_match 'h1_v2_rx_runtime_source_failed' "${GATEWAY_V2}"
expect_no_match 'twai_transmit|h1_gateway_twai_h2|h1_gateway_v2_tx' "${GATEWAY_V2}"
expect_match '^CONFIG_CANSIM_SESSION_V2_RX_PROFILE=y$' "${GATEWAY_V2_DEFAULTS}"
expect_match '^CONFIG_ESP_CONSOLE_NONE=y$' "${GATEWAY_V2_DEFAULTS}"
expect_match '^CONFIG_LOG_DEFAULT_LEVEL_NONE=y$' "${GATEWAY_V2_DEFAULTS}"
expect_match '^CONFIG_BOOTLOADER_LOG_LEVEL_NONE=y$' "${GATEWAY_V2_DEFAULTS}"

# Guarded v2 is selected separately; it must not grow an arbitrary CAN path
# inside app_main or bypass the portable runtime's final enqueue check.
readonly GUARDED_V2="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_guarded_v2_espidf.c"
readonly GUARDED_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/session-v2-guarded.defaults"
expect_match 'h1_v2_guarded_dispatch' "${GUARDED_V2}"
expect_match 'h1_v2_guarded_source_failed' "${GUARDED_V2}"
expect_match 'h1_gateway_twai_start_v2_control' "${GUARDED_V2}"
expect_no_match 'twai_transmit|h1_v2_rx_runtime_' "${GUARDED_V2}"
expect_match 'h1_gateway_guarded_v2_step' "${GATEWAY_MAIN}"
expect_match '^CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=y$' "${GUARDED_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_RX_PROFILE=n$' "${GUARDED_DEFAULTS}"
expect_match '^CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=n$' "${GUARDED_DEFAULTS}"
expect_match '^CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=n$' "${GUARDED_DEFAULTS}"
for setting in ESP_CONSOLE_NONE LOG_DEFAULT_LEVEL_NONE BOOTLOADER_LOG_LEVEL_NONE; do
  expect_match "^CONFIG_${setting}=y$" "${GUARDED_DEFAULTS}"
done

# Injection exists only in its explicitly expected component-wide test build.
readonly SOURCE_FAULT_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/session-v2-source-fault.defaults"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=n$' "${GUARDED_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=y$' "${SOURCE_FAULT_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=y$' "${SOURCE_FAULT_DEFAULTS}"
for setting in CANSIM_SESSION_V2_RX_PROFILE CANSIM_H2_PHYSICAL_TX_PROFILE CANSIM_H1_FAULT_BENCH_PROFILE; do
  expect_match "^CONFIG_${setting}=n$" "${SOURCE_FAULT_DEFAULTS}"
done
for setting in ESP_CONSOLE_NONE LOG_DEFAULT_LEVEL_NONE BOOTLOADER_LOG_LEVEL_NONE; do
  expect_match "^CONFIG_${setting}=y$" "${SOURCE_FAULT_DEFAULTS}"
done
expect_match 'H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE' "${GUARDED_V2}"
expect_match 'H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE' "${GATEWAY_H2_TWAI}"

readonly MARKER_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/session-v2-source-fault-marker.defaults"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER=y$' "${MARKER_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=y$' "${MARKER_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER=n$' "${SOURCE_FAULT_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER=n$' "${GUARDED_DEFAULTS}"
for setting in ESP_CONSOLE_NONE LOG_DEFAULT_LEVEL_NONE BOOTLOADER_LOG_LEVEL_NONE; do
  expect_match "^CONFIG_${setting}=y$" "${MARKER_DEFAULTS}"
done

# Runtime progress is a separate normal guarded build, never Source injection.
readonly PROGRESS_DEFAULTS="${FIRMWARE_DIRECTORY}/h1-gateway/session-v2-runtime-marker.defaults"
readonly PROGRESS_SOURCE="${FIRMWARE_DIRECTORY}/h1-gateway/main/h1_gateway_progress_espidf.c"
expect_match '^CONFIG_CANSIM_SESSION_V2_RUNTIME_MARKER=y$' "${PROGRESS_DEFAULTS}"
expect_match '^CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=y$' "${PROGRESS_DEFAULTS}"
for setting in CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE CANSIM_SESSION_V2_SOURCE_FAULT_MARKER CANSIM_SESSION_V2_RX_PROFILE CANSIM_H2_PHYSICAL_TX_PROFILE CANSIM_H1_FAULT_BENCH_PROFILE; do
  expect_match "^CONFIG_${setting}=n$" "${PROGRESS_DEFAULTS}"
done
for setting in ESP_CONSOLE_NONE LOG_DEFAULT_LEVEL_NONE BOOTLOADER_LOG_LEVEL_NONE; do
  expect_match "^CONFIG_${setting}=y$" "${PROGRESS_DEFAULTS}"
done
expect_no_match 'CONFIG_.*WDT|CONFIG_.*PANIC' "${PROGRESS_DEFAULTS}"
expect_no_match 'wdt|WDT|portDISABLE|portENTER|malloc|UART_NUM|printf|ESP_LOG' "${PROGRESS_SOURCE}"

# The motor wrapper may publish only the two fixture-owned fixed output IDs.
expect_match 'H1_MOTOR_STATUS_ID' "${MOTOR_TWAI}"
expect_match 'H1_MOTOR_HEARTBEAT_ID' "${MOTOR_TWAI}"
expect_match 'h1_is_fixed_output' "${MOTOR_TWAI}"
expect_match 'H1_BOARD_ROLE_MOTOR_ECU' "${MOTOR_MAIN}"
expect_match 'esp_timer_get_time' "${MOTOR_MAIN}"
expect_match 'H1_MOTOR_MAX_CATCH_UP_TICKS' "${MOTOR_MAIN}"
expect_match 'advance_due_ticks' "${MOTOR_MAIN}"
expect_match 'h1_ecu_fault_bench_suppress_status' "${MOTOR_MAIN}"
expect_match 'outputs.publish_status && !suppress_status' "${MOTOR_MAIN}"
expect_match 'publish_if_due\(outputs.publish_heartbeat' "${MOTOR_MAIN}"
expect_match '^CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=y$' "${FIRMWARE_DIRECTORY}/h1-gateway/h1-fault-bench.defaults"
expect_match '^CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=y$' "${FIRMWARE_DIRECTORY}/h1-motor-ecu/h1-fault-bench.defaults"
expect_no_match 'CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=y' "${FIRMWARE_DIRECTORY}/h1-gateway/h1-fault-bench.defaults"
[[ "$(rg -o 'h1_motor_ecu_tick_10ms' "${MOTOR_MAIN}" | wc -l | tr -d ' ')" -eq 1 ]] || \
  fail "motor fixture tick must be scheduled from one timing function only"

# Flashing must consume a manifest and invoke esptool directly, never combine a
# build with a physical flash action.
expect_match 'verify_build_manifest' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'flash_verified_build' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'write_flash @flash_args' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_no_match 'build flash' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'require_role_port_binding' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'verify_flash_image_manifest_values' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'flash_image_.*sha256' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'h2-build' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'h2-flash' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'verify_h2_build_manifest' "${FIRMWARE_DIRECTORY}/tools/h1ctl"
expect_match 'H1_BUILD_PROFILE=h2-tx' "${FIRMWARE_DIRECTORY}/tools/h1ctl"

# Required CMake inputs must travel with a fresh checkout, not merely exist in
# the maintainer's ignored local files. Generated/operator config stays local.
bash "${TEST_DIRECTORY}/sdk-defaults-contract.sh"
