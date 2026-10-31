#!/usr/bin/env python3
"""Build/package one explicit profile; never opens serial or flashes a device."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

SDK_REVISION = "b774170ff46c393eeb5e495ea37936038d3f4f4f"
PROJECT = Path(__file__).resolve().parents[1]
REPO = PROJECT.parents[2]
EXPECTED_FLASH = {"0x1000": "bootloader/bootloader.bin",
                  "0x10000": "libespidf.bin", "0x8000": "partition_table/partition-table.bin"}


def run(args, **kwargs):
    return subprocess.check_output(args, text=True, **kwargs).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sdk_python(cache, compiler):
    matches = [line.split('=', 1)[1] for line in cache.splitlines()
               if line.startswith('PYTHON:UNINITIALIZED=')]
    if len(matches) != 1:
        raise ValueError('missing or ambiguous SDK Python in CMake cache')
    path = Path(matches[0])
    env_root = compiler / 'espressif/python_env'
    if (not path.is_absolute() or not path.is_relative_to(env_root)
            or '..' in path.parts or path.name != 'python' or path.parent.name != 'bin'
            or not path.parent.parent.name.startswith('idf5.5_') or not path.is_file()):
        raise ValueError('SDK Python is outside the selected compiler environment')
    return path


def source_hashes():
    names = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others",
        "--exclude-standard", "--", "hil/firmware/rust-gateway", "crates/cansim-core",
        "crates/cansim-physical", "crates/cansim-motor-target-v1", "Cargo.toml", "rust-toolchain.toml"], cwd=REPO)
    paths = sorted(set(os.fsdecode(p) for p in names.split(b"\0") if p))
    if not paths:
        raise ValueError("missing source inputs")
    if any((REPO / name).is_symlink() for name in paths):
        raise ValueError("source symlinks are not supported")
    return {name: digest(REPO / name) for name in paths}


def validate_flash(value):
    if value.get("flash_files") != EXPECTED_FLASH or value.get("flash_settings") != {
            "flash_mode": "dio", "flash_size": "2MB", "flash_freq": "40m"}:
        raise ValueError("unexpected flash layout/settings; do not guess image offsets")


def validate_config(text, panic_uart=False):
    lines = set(text.splitlines())
    for item in ['CONFIG_IDF_TARGET="esp32"', "CONFIG_FREERTOS_HZ=1000",
                 "CONFIG_ESP_MAIN_TASK_STACK_SIZE=16384",
                 "CONFIG_LOG_DEFAULT_LEVEL=0", "CONFIG_BOOTLOADER_LOG_LEVEL=0",
                 "CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ=160", "CONFIG_BOOTLOADER_WDT_ENABLE=y",
                 "CONFIG_BOOTLOADER_WDT_TIME_MS=9000", "CONFIG_ESP_INT_WDT=y",
                 "CONFIG_ESP_INT_WDT_TIMEOUT_MS=300", "CONFIG_ESP_INT_WDT_CHECK_CPU1=y",
                 "CONFIG_ESP_TASK_WDT_EN=y", "CONFIG_ESP_TASK_WDT_INIT=y",
                 "CONFIG_ESP_TASK_WDT_TIMEOUT_S=5", "CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0=y",
                 "CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU1=y", "# CONFIG_ESP_TASK_WDT_PANIC is not set"]:
        if item not in lines:
            raise ValueError(f"generated sdkconfig mismatch: {item}")
    console = (["CONFIG_ESP_CONSOLE_UART_DEFAULT=y", "CONFIG_ESP_CONSOLE_UART_NUM=0",
                "CONFIG_ESP_CONSOLE_UART_BAUDRATE=115200", "CONFIG_ESP_SYSTEM_PANIC_PRINT_REBOOT=y",
                "CONFIG_ESP_COREDUMP_ENABLE_TO_NONE=y"]
               if panic_uart else ["CONFIG_ESP_CONSOLE_NONE=y"])
    for item in console:
        if item not in lines:
            raise ValueError(f"generated sdkconfig mismatch: {item}")
    if panic_uart and "CONFIG_ESP_CONSOLE_NONE=y" in lines:
        raise ValueError('contradictory panic UART console configuration')


def validate_symbols(names, profile):
    if profile not in ("safe", "physical-rx", "physical-guarded"):
        raise ValueError("unknown profile")
    if (("twai_transmit" in names) != (profile == "physical-guarded") or
            ("twai_start" in names) != (profile != "safe")):
        raise ValueError("ELF profile/TWAI symbol mismatch")


def validate_rtc_section(headers, symbols):
    lines = headers.splitlines()
    index = next((i for i, line in enumerate(lines) if ".rtc_noinit " in line), None)
    if index is None or index + 1 >= len(lines):
        raise ValueError("missing RTC no-init section")
    flags = set(lines[index + 1].replace(",", " ").split())
    if "ALLOC" not in flags or "LOAD" in flags:
        raise ValueError("RTC no-init section must be allocated but not loaded")
    matches = [line.split() for line in symbols.splitlines() if line.split() and line.split()[-1] == "CANSIM_R5_RTC_WORDS"]
    if len(matches) != 1 or ".rtc_noinit" not in matches[0] or matches[0][-2] != "00000064":
        raise ValueError("100-byte RTC journal not located in no-init section")


def validate_diagnostic_options(profile, breadcrumbs, raw_substages, panic_uart=False, failure_only=False, no_driver_marker=False):
    if breadcrumbs and profile != 'physical-guarded':
        raise ValueError('breadcrumbs require physical-guarded')
    if raw_substages and (not breadcrumbs or profile != 'physical-guarded'):
        raise ValueError('raw substages require explicit guarded breadcrumbs')
    if panic_uart and (profile != 'physical-guarded' or not breadcrumbs or not raw_substages):
        raise ValueError('panic UART requires guarded raw-substage breadcrumbs')
    if failure_only and not (profile == 'physical-guarded' and breadcrumbs and raw_substages and panic_uart):
        raise ValueError('failure-only requires the explicit guarded panic-UART raw-substage profile')
    if no_driver_marker and not (profile == 'physical-guarded' and breadcrumbs and raw_substages and panic_uart and not failure_only):
        raise ValueError('no-driver-marker requires full RTC progress and panic UART')


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", required=True, choices=("safe", "physical-rx", "physical-guarded"))
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--compiler-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--development", action="store_true", help="dirty-source compile only; never source-bound")
    parser.add_argument("--breadcrumbs", action="store_true", help="explicit guarded-only R5 RTC/GPIO32/33 diagnostics; no hardware permission")
    parser.add_argument("--raw-substages", action="store_true", help="explicit R6 raw reset and split UART diagnostics; requires --breadcrumbs")
    parser.add_argument("--panic-uart", action="store_true", help="explicit diagnostic panic text on binary UART0; requires guarded raw substages")
    parser.add_argument("--failure-only", action="store_true", help="skip routine RTC journal writes; requires panic UART and raw substages")
    parser.add_argument("--no-driver-marker", action="store_true", help="disable GPIO33 interval toggles; requires full RTC progress and panic UART")
    args = parser.parse_args(argv)
    validate_diagnostic_options(args.profile, args.breadcrumbs, args.raw_substages, args.panic_uart, args.failure_only, args.no_driver_marker)
    sdk, compiler, destination = args.sdk.resolve(), args.compiler_root.resolve(), args.output.absolute()
    if destination.exists():
        raise ValueError("output already exists; choose a new directory")
    dirty = bool(run(["git", "status", "--porcelain", "--untracked-files=normal"], cwd=REPO))
    if dirty and not args.development:
        raise ValueError("clean checkout required; --development is compile-only")
    if run(["git", "rev-parse", "HEAD"], cwd=sdk) != SDK_REVISION:
        raise ValueError("SDK revision mismatch")
    if run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=sdk):
        raise ValueError("SDK has tracked modifications")
    rustc = compiler / "rustup/toolchains/esp/bin/rustc"
    version = run([str(rustc), "--version"])
    if "(1.97.0.0)" not in version:
        raise ValueError("expected pinned Xtensa Rust1.97.0.0")
    before = source_hashes()
    destination.mkdir()  # Create-new; a later failure leaves its diagnostic prefix.
    env = os.environ.copy()
    env.update(CARGO_HOME=str(compiler / "cargo"), RUSTUP_HOME=str(compiler / "rustup"),
        RUSTUP_TOOLCHAIN="esp", IDF_PATH=str(sdk),
        ESP_IDF_TOOLS_INSTALL_DIR=f"custom:{compiler / 'espressif'}",
        PATH=f"{compiler / 'bin'}:{Path(sys.executable).parent}:{env['PATH']}")
    for name in ("ESP_IDF_VERSION", "ESP_IDF_SDKCONFIG", "ESP_IDF_SDKCONFIG_DEFAULTS", "CARGO_TARGET_DIR",
                 "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET"):
        env.pop(name, None)  # Never silently use inherited alternate build inputs.
    if args.panic_uart:
        # Isolate generated sdkconfig and SDK artifacts from the binary-only baseline.
        env['CARGO_TARGET_DIR'] = str(PROJECT / 'target' / 'panic-uart')
        env['ESP_IDF_SDKCONFIG_DEFAULTS'] = str(PROJECT / 'sdkconfig.panic-uart.defaults')
    features = "esp" if args.profile == "safe" else args.profile
    if args.breadcrumbs:
        features += ",diagnostic-breadcrumbs"
    if args.raw_substages:
        features += ",diagnostic-raw-substages"
    if args.failure_only:
        features += ",diagnostic-failure-only"
    if args.no_driver_marker:
        features += ",diagnostic-no-driver-marker"
    command = ["bash", "-c", '. "$1"; shift; exec "$@"', "rust-build",
        str(compiler / "export-esp.sh"), shutil.which("cargo"), "build", "--locked",
        "--release", "--target", "xtensa-esp32-espidf", "--features", features, "--message-format=json"]
    sdk_build = elf = None
    with (destination / "build.log").open("x") as log:
        process = subprocess.Popen(command, cwd=PROJECT, env=env, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True)
        for line in process.stdout:
            log.write(line)
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            if event.get("reason") == "build-script-executed" and "esp-idf-sys@" in event.get("package_id", ""):
                sdk_build = Path(event["out_dir"]) / "build"
            if event.get("reason") == "compiler-artifact" and event.get("target", {}).get("name") == "cansim-rust-gateway-rx":
                elf = Path(event["executable"])
        if process.wait() != 0:
            raise ValueError(f"compile failed; retained {destination / 'build.log'}")
    if not sdk_build or not elf:
        raise ValueError("missing Cargo producer artifact or SDK build receipt")
    description = json.loads((sdk_build / "project_description.json").read_text())
    if Path(description["idf_path"]).resolve() != sdk or description["target"] != "esp32":
        raise ValueError("actual SDK/target mismatch")
    validate_flash(json.loads((sdk_build / "flasher_args.json").read_text()))
    config = Path(description["config_file"])
    validate_config(config.read_text(), panic_uart=args.panic_uart)
    symbols = run([description["c_compiler"].removesuffix("gcc") + "nm", "--defined-only", str(elf)])
    names = {line.split()[-1] for line in symbols.splitlines() if line.split()}
    validate_symbols(names, args.profile)
    if ("CANSIM_R5_RTC_WORDS" in names) != args.breadcrumbs:
        raise ValueError("RTC diagnostic symbol/profile mismatch")
    if args.breadcrumbs:
        objdump = description["c_compiler"].removesuffix("gcc") + "objdump"
        validate_rtc_section(run([objdump, "-h", str(elf)]), run([objdump, "-t", str(elf)]))
    shutil.copyfile(elf, destination / "gateway.elf")
    shutil.copyfile(config, destination / "sdkconfig")
    python = sdk_python((sdk_build / 'CMakeCache.txt').read_text(), compiler)
    # The SDK's libespidf.bin is a link-helper app, NOT the Rust gateway.
    # Convert the actual Cargo-produced final ELF instead of packaging that stub.
    subprocess.run([str(python), str(sdk / "components/esptool_py/esptool/esptool.py"),
        "--chip", "esp32", "elf2image", "--flash_mode", "dio", "--flash_freq", "40m",
        "--flash_size", "2MB", "--output", str(destination / "gateway.bin"), str(elf)], check=True)
    images = [{"offset": "0x10000", "file": "gateway.bin", "sha256": digest(destination / "gateway.bin")}]
    for offset in ("0x1000", "0x8000"):
        source = sdk_build / EXPECTED_FLASH[offset]
        name = source.name
        shutil.copyfile(source, destination / name)
        images.append({"offset": offset, "file": name, "sha256": digest(destination / name)})
    # CMake checks its link-helper app, not the larger final Rust application.
    subprocess.run([str(python), str(sdk / "components/partition_table/check_sizes.py"),
        "--offset", "0x8000", "partition", "--type", "app",
        str(destination / "partition-table.bin"), str(destination / "gateway.bin")], check=True)
    if before != source_hashes():
        raise ValueError("source changed while building; no manifest published")
    manifest = {"format": 1, "role": "gateway", "profile": f"rust-{args.profile}",
        "source_revision": run(["git", "rev-parse", "HEAD"], cwd=REPO),
        "source_bound": not args.development and not dirty, "hardware_authorized": False,
        "panic_uart": args.panic_uart,
        "source_sha256": before, "idf_revision": SDK_REVISION, "rustc": version,
        "sdkconfig_sha256": digest(config), "elf_sha256": digest(destination / "gateway.elf"),
        "application_can_tx": args.profile == "physical-guarded", "images": images,
        "twai_transmit_linked": "twai_transmit" in names,
        "diagnostic_breadcrumbs": {"enabled": args.breadcrumbs, "rtc_bytes": 100 if args.breadcrumbs else 0,
            "failure_gpio": 32 if args.breadcrumbs else None, "driver_interval_gpio": 33 if args.breadcrumbs else None,
            "raw_substages": args.raw_substages,
            "failure_only": args.failure_only,
            "driver_marker_enabled": args.breadcrumbs and not args.no_driver_marker,
            "pins_physically_verified": False, "power_loss_retention": False},
        "flash_settings": {"flash_mode": "dio", "flash_size": "2MB", "flash_freq": "40m"}}
    with (destination / "manifest.json").open("x") as file:
        json.dump(manifest, file, indent=2, sort_keys=True)
        file.write("\n")
    print(f"Built {args.profile}; source_bound={manifest['source_bound']}; no hardware accessed: {destination}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
