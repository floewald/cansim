#!/usr/bin/env bash
# No-hardware checks for h1ctl's role/port/isolation guards.
set -euo pipefail

readonly TEST_DIRECTORY="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly H1CTL="${TEST_DIRECTORY}/../tools/h1ctl"
readonly OUTPUT_FILE="$(mktemp -t cansim-h1ctl-contract.XXXXXX)"
readonly TEST_WORK_DIRECTORY="$(mktemp -d -t cansim-h1ctl-manifest.XXXXXX)"

cleanup() {
  rm -rf "${OUTPUT_FILE}" "${TEST_WORK_DIRECTORY}"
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

expect_sourced_failure_containing() {
  local expected="$1"
  shift
  # A production guard may use exit; isolate it so the remaining assertions run.
  if ( "$@" ) >"${OUTPUT_FILE}" 2>&1; then
    fail "expected failure: $*"
  fi
  grep -Fq "${expected}" "${OUTPUT_FILE}" || {
    cat "${OUTPUT_FILE}" >&2
    fail "failure output did not contain ${expected}"
  }
}

expect_success "${H1CTL}" help
expect_success "${H1CTL}" ports
expect_failure_containing "supports only gateway" \
  "${H1CTL}" v2-source-fault-marker-build --role motor-ecu
expect_failure_containing "requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" v2-source-fault-marker-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" v2-source-fault-marker-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "supports only gateway" \
  "${H1CTL}" v2-runtime-marker-build --role motor-ecu
expect_failure_containing "requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" v2-runtime-marker-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" v2-runtime-marker-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "unknown role" \
  "${H1CTL}" physical-build --role not-a-role
expect_failure_containing "refusing port" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "requires --role gateway|motor-ecu --port <device> --isolated-bench" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "does not exist or is not a character device" \
  "${H1CTL}" physical-flash --role gateway --port /dev/cu.usbserial-not-used --isolated-bench
expect_failure_containing "H2 supports only --role gateway" \
  "${H1CTL}" h2-build --role motor-ecu
expect_failure_containing "h2-flash requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" h2-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "unknown role" \
  "${H1CTL}" fault-build --role not-a-role
expect_failure_containing "requires --role gateway|motor-ecu --port <device> --isolated-bench" \
  "${H1CTL}" fault-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" fault-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "supports only gateway" \
  "${H1CTL}" v2-rx-build --role motor-ecu
expect_failure_containing "supports only gateway" \
  "${H1CTL}" v2-source-fault-build --role motor-ecu
expect_failure_containing "requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" v2-source-fault-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" v2-source-fault-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" v2-rx-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" v2-rx-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench
expect_failure_containing "supports only gateway" \
  "${H1CTL}" v2-guarded-build --role motor-ecu
expect_failure_containing "requires --role gateway --port <device> --isolated-bench" \
  "${H1CTL}" v2-guarded-flash --role gateway --port /dev/cu.usbserial-not-used
expect_failure_containing "refusing port" \
  "${H1CTL}" v2-guarded-flash --role gateway --port /dev/cu.Bluetooth-Incoming-Port --isolated-bench

# Source the command only for a no-hardware contract fixture.  The production
# dispatch remains unchanged; stubs prove that failed manifest validation never
# reaches the function that would invoke esptool.
# shellcheck disable=SC1090
source "${H1CTL}"

[[ "$(build_directory_for_role gateway)" == "$(project_for_role gateway)/build-physical" ]] || \
  fail "normal physical build directory changed"
for role in gateway motor-ecu; do
  [[ "$(build_directory_for_role "${role}" fault-bench)" == "$(project_for_role "${role}")/build-fault-bench" ]] || \
    fail "fault profile shares another profile's build directory"
done
[[ "$(build_directory_for_role gateway session-v2-rx)" == "$(project_for_role gateway)/build-session-v2-rx" ]] || \
  fail "session-v2 profile shares another image directory"
[[ "$(build_directory_for_role gateway session-v2-guarded)" == "$(project_for_role gateway)/build-session-v2-guarded" ]] || \
  fail "guarded session-v2 profile shares another image directory"
[[ "$(build_directory_for_role gateway session-v2-source-fault)" == "$(project_for_role gateway)/build-session-v2-source-fault" ]] || \
  fail "source-fault profile shares a normal image directory"
[[ "$(build_directory_for_role gateway session-v2-source-fault-marker)" == "$(project_for_role gateway)/build-session-v2-source-fault-marker" ]] || \
  fail "GPIO25 marker profile shares another image directory"

readonly TEST_BUILD_DIRECTORY="${TEST_WORK_DIRECTORY}/build-physical"
readonly TEST_IDF_DIRECTORY="${TEST_WORK_DIRECTORY}/idf"
readonly TEST_FLASH_MARKER="${TEST_WORK_DIRECTORY}/esptool-was-called"
readonly TEST_BUILD_MARKER="${TEST_WORK_DIRECTORY}/idf-build-was-called"
mkdir -p "${TEST_BUILD_DIRECTORY}/bootloader" "${TEST_BUILD_DIRECTORY}/partition_table" \
  "${TEST_IDF_DIRECTORY}"
printf 'bootloader-original\n' >"${TEST_BUILD_DIRECTORY}/bootloader/bootloader.bin"
printf 'partition-original\n' >"${TEST_BUILD_DIRECTORY}/partition_table/partition-table.bin"
printf 'application-original\n' >"${TEST_BUILD_DIRECTORY}/cansim_h1_gateway.bin"
printf '%s\n' \
  '--flash_mode dio' \
  '--flash_freq 40m' \
  '--flash_size 4MB' \
  '0x1000 bootloader/bootloader.bin' \
  '0x8000 partition_table/partition-table.bin' \
  '0x10000 cansim_h1_gateway.bin' >"${TEST_BUILD_DIRECTORY}/flash_args"
git -C "${TEST_IDF_DIRECTORY}" init -q
git -C "${TEST_IDF_DIRECTORY}" config user.email "cansim-contract@example.invalid"
git -C "${TEST_IDF_DIRECTORY}" config user.name "Cansim Contract"
printf 'fixture\n' >"${TEST_IDF_DIRECTORY}/revision.txt"
git -C "${TEST_IDF_DIRECTORY}" add revision.txt
git -C "${TEST_IDF_DIRECTORY}" commit -qm 'fixture'

build_directory_for_role() {
  case "${1}:${2:-physical}" in
    gateway:physical) printf '%s\n' "${TEST_BUILD_DIRECTORY}" ;;
    gateway:fault-bench|motor-ecu:fault-bench)
      printf '%s/%s/build-fault-bench\n' "${TEST_WORK_DIRECTORY}" "$1" ;;
    gateway:session-v2-rx|gateway:session-v2-guarded|gateway:session-v2-source-fault|gateway:session-v2-source-fault-marker|gateway:session-v2-runtime-marker)
      printf '%s/gateway/build-%s\n' "${TEST_WORK_DIRECTORY}" "$2" ;;
    *) fail "unexpected test role/profile $*" ;;
  esac
}
require_clean_tracked_source() { :; }
require_port() { :; }
require_isolated_bench_acknowledgement() { :; }
require_physical_configuration() { :; }
require_role_port_binding() { :; }
prepare_idf() { IDF_PATH="${TEST_IDF_DIRECTORY}"; }
sha256_file() {
  if [[ "$1" == "${LOCAL_BOARD_CONFIG}" ]]; then
    printf '%s\n' 'contract-board-config'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}
flash_verified_build() {
  printf '%s\n' "$1:$2:${3:-physical}" >"${TEST_FLASH_MARKER}"
}

prepare_idf
write_build_manifest gateway
expect_success main physical-flash --role gateway --port /dev/cu.usbserial-contract --isolated-bench
[[ -f "${TEST_FLASH_MARKER}" ]] || fail "valid manifest did not reach stubbed esptool boundary"

assert_image_mutation_aborts_before_flash() {
  local image_path="$1"
  local expected_key="$2"
  rm -f "${TEST_FLASH_MARKER}"
  write_build_manifest gateway
  printf 'tampered\n' >"${TEST_BUILD_DIRECTORY}/${image_path}"
  expect_sourced_failure_containing "${expected_key}" \
    main physical-flash --role gateway --port /dev/cu.usbserial-contract --isolated-bench
  [[ ! -e "${TEST_FLASH_MARKER}" ]] || fail \
    "mutated ${image_path} reached stubbed esptool boundary"
}

assert_image_mutation_aborts_before_flash bootloader/bootloader.bin flash_image_0_sha256
printf 'bootloader-original\n' >"${TEST_BUILD_DIRECTORY}/bootloader/bootloader.bin"
assert_image_mutation_aborts_before_flash partition_table/partition-table.bin flash_image_1_sha256

# The refusal is symmetric: a fault manifest copied into a normal build
# directory must not be accepted by the ordinary physical flash command.
write_build_manifest gateway
physical_manifest="${TEST_BUILD_DIRECTORY}/cansim-h1-build-manifest.txt"
sed 's/^profile=physical$/profile=fault-bench/' "${physical_manifest}" >"${OUTPUT_FILE}"
cp "${OUTPUT_FILE}" "${physical_manifest}"
rm -f "${TEST_FLASH_MARKER}"
expect_sourced_failure_containing 'current profile' \
  main physical-flash --role gateway --port /dev/cu.usbserial-contract --isolated-bench
[[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "fault manifest reached ordinary esptool boundary"

# The fault image must use its own directory and profile identity, even though
# it shares the normal physical image's role, app filename and port guards.
run_idf() {
  local role="$1"
  shift
  case "$*" in
    '-B build-fault-bench -D H1_BUILD_PROFILE=fault-bench build'|'-B build-session-v2-rx -D H1_BUILD_PROFILE=session-v2-rx build'|'-B build-session-v2-guarded -D H1_BUILD_PROFILE=session-v2-guarded build'|'-B build-session-v2-source-fault -D H1_BUILD_PROFILE=session-v2-source-fault build'|'-B build-session-v2-source-fault-marker -D H1_BUILD_PROFILE=session-v2-source-fault-marker build'|'-B build-session-v2-runtime-marker -D H1_BUILD_PROFILE=session-v2-runtime-marker build') ;;
    *) fail "build used unexpected SDK arguments: $*" ;;
  esac
  printf '%s\n' "${role}:$*" >"${TEST_BUILD_MARKER}"
  prepare_idf
}

for role in gateway motor-ecu; do
  fault_directory="$(build_directory_for_role "${role}" fault-bench)"
  mkdir -p "${fault_directory}/bootloader" "${fault_directory}/partition_table"
  printf 'fault-bootloader\n' >"${fault_directory}/bootloader/bootloader.bin"
  printf 'fault-partition\n' >"${fault_directory}/partition_table/partition-table.bin"
  printf 'fault-application\n' >"${fault_directory}/$(app_binary_for_role "${role}")"
  printf '%s\n' '0x1000 bootloader/bootloader.bin' \
    '0x8000 partition_table/partition-table.bin' \
    "0x10000 $(app_binary_for_role "${role}")" >"${fault_directory}/flash_args"
  expect_success main fault-build --role "${role}"
  [[ -f "${TEST_BUILD_MARKER}" ]] || fail "fault-build did not reach stubbed SDK boundary"
  fault_manifest="${fault_directory}/cansim-h1-build-manifest.txt"
  grep -Fxq 'profile=fault-bench' "${fault_manifest}" || fail "fault manifest has wrong profile"
  grep -Fxq "role=${role}" "${fault_manifest}" || fail "fault manifest has wrong role"
  rm -f "${TEST_FLASH_MARKER}"
  expect_success main fault-flash --role "${role}" --port /dev/cu.usbserial-contract --isolated-bench
  grep -Fxq "${role}:/dev/cu.usbserial-contract:fault-bench" "${TEST_FLASH_MARKER}" || \
    fail "fault-flash did not select the isolated fault directory"

  for wrong_profile in safe physical h2-tx; do
    write_build_manifest "${role}" fault-bench
    sed "s/^profile=fault-bench$/profile=${wrong_profile}/" "${fault_manifest}" >"${OUTPUT_FILE}"
    cp "${OUTPUT_FILE}" "${fault_manifest}"
    rm -f "${TEST_FLASH_MARKER}"
    expect_sourced_failure_containing 'current profile' \
      main fault-flash --role "${role}" --port /dev/cu.usbserial-contract --isolated-bench
    [[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "wrong profile reached stubbed esptool boundary"
  done

  write_build_manifest "${role}" fault-bench
  sed "s/^role=${role}$/role=wrong-role/" "${fault_manifest}" >"${OUTPUT_FILE}"
  cp "${OUTPUT_FILE}" "${fault_manifest}"
  rm -f "${TEST_FLASH_MARKER}"
  expect_sourced_failure_containing 'current role' \
    main fault-flash --role "${role}" --port /dev/cu.usbserial-contract --isolated-bench
  [[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "wrong role reached stubbed esptool boundary"

  write_build_manifest "${role}" fault-bench
  printf 'tampered-fault-bootloader\n' >"${fault_directory}/bootloader/bootloader.bin"
  rm -f "${TEST_FLASH_MARKER}"
  expect_sourced_failure_containing 'flash_image_0_sha256' \
    main fault-flash --role "${role}" --port /dev/cu.usbserial-contract --isolated-bench
  [[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "tampered fault image reached stubbed esptool boundary"

  rm -f "${fault_manifest}"
  expect_sourced_failure_containing 'prior verified fault-build' \
    main fault-flash --role "${role}" --port /dev/cu.usbserial-contract --isolated-bench
done

# Each v2 profile uses the same verified machinery, never another image's identity.
for v2_kind in rx guarded source-fault source-fault-marker runtime-marker; do
v2_profile="session-v2-${v2_kind}"
v2_directory="$(build_directory_for_role gateway "${v2_profile}")"
mkdir -p "${v2_directory}"
cp -R "${TEST_BUILD_DIRECTORY}/bootloader" "${TEST_BUILD_DIRECTORY}/partition_table" "${v2_directory}/"
cp "${TEST_BUILD_DIRECTORY}/cansim_h1_gateway.bin" "${TEST_BUILD_DIRECTORY}/flash_args" "${v2_directory}/"
expect_success main "v2-${v2_kind}-build" --role gateway
v2_manifest="${v2_directory}/cansim-h1-build-manifest.txt"
grep -Fxq "profile=${v2_profile}" "${v2_manifest}" || fail "v2 profile not stamped"
rm -f "${TEST_FLASH_MARKER}"
expect_success main "v2-${v2_kind}-flash" --role gateway --port /dev/cu.usbserial-contract --isolated-bench
grep -Fxq "gateway:/dev/cu.usbserial-contract:${v2_profile}" "${TEST_FLASH_MARKER}" || fail "wrong v2 flash target"
for wrong_profile in safe physical h2-tx fault-bench session-v2-rx session-v2-guarded session-v2-source-fault session-v2-source-fault-marker session-v2-runtime-marker; do
  [[ "${wrong_profile}" != "${v2_profile}" ]] || continue
  write_build_manifest gateway "${v2_profile}"
  sed "s/^profile=${v2_profile}$/profile=${wrong_profile}/" "${v2_manifest}" >"${OUTPUT_FILE}"
  cp "${OUTPUT_FILE}" "${v2_manifest}"
  rm -f "${TEST_FLASH_MARKER}"
  expect_sourced_failure_containing 'current profile' \
    main "v2-${v2_kind}-flash" --role gateway --port /dev/cu.usbserial-contract --isolated-bench
  [[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "wrong v2 manifest reached flash"
done
write_build_manifest gateway "${v2_profile}"
printf 'tampered-v2-app\n' >"${v2_directory}/cansim_h1_gateway.bin"
expect_sourced_failure_containing 'app_binary_sha256' \
  main "v2-${v2_kind}-flash" --role gateway --port /dev/cu.usbserial-contract --isolated-bench
[[ ! -e "${TEST_FLASH_MARKER}" ]] || fail "mutated v2 image reached flash"
rm -f "${v2_manifest}"
expect_sourced_failure_containing "prior verified v2-${v2_kind}-build" \
  main "v2-${v2_kind}-flash" --role gateway --port /dev/cu.usbserial-contract --isolated-bench
done
