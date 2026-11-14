#!/usr/bin/env python3
"""Cross-build an explicit C5 reference profile with the pinned ESP-IDF."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


PROJECT = Path(__file__).resolve().parents[1]
REPO = PROJECT.parents[2]
SDK_REVISION = "b774170ff46c393eeb5e495ea37936038d3f4f4f"  # Espressif v5.5.5
COMPILER_RELEASE = "esp-14.2.0_20260121"


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def profile(role, rx_gpio, receive=False, bench=False, telemetry=False):
    if role not in ("gateway", "ecu", "monitor"):
        raise ValueError("unknown C5 reference role")
    if telemetry and (role != "ecu" or bench or receive):
        raise ValueError("telemetry is a separate ECU-only profile")
    monitor = role == "monitor"
    if receive and (role != "gateway" or bench):
        raise ValueError("receive is a separate gateway-only profile")
    if bench and monitor:
        raise ValueError("bench and monitor are separate")
    if monitor and (rx_gpio is None or not 0 <= rx_gpio <= 28):
        raise ValueError("monitor requires --rx-gpio in 0..28, verified for the board")
    if not monitor and rx_gpio is not None:
        raise ValueError("--rx-gpio applies only to the monitor")
    return {"monitor": monitor, "role": "gateway" if monitor else role,
            "name": f"gateway_monitor_rx{rx_gpio}" if monitor else role + ("_telemetry" if telemetry else "_receive" if receive else "_bench" if bench else "")}


def build(role, rx_gpio=None, bench=False, receive=False, telemetry=False):
    selected = profile(role, rx_gpio, receive=receive, bench=bench, telemetry=telemetry)
    monitor = selected["monitor"]
    role = selected["role"]
    local_tools = REPO / "hil/.toolchains"
    sdk = Path(os.getenv("IDF_PATH", local_tools / "esp-idf-v5.5.5")).resolve()
    tools = Path(os.getenv("IDF_TOOLS_PATH", local_tools / "espressif")).resolve()
    venv = Path(os.getenv("IDF_PYTHON_ENV_PATH", tools / "python_env/idf5.5_py3.12_env")).resolve()
    gcc_bin = tools / "tools/riscv32-esp-elf" / COMPILER_RELEASE / "riscv32-esp-elf/bin"
    gcc = gcc_bin / "riscv32-esp-elf-gcc"
    rom_dir = tools / "tools/esp-rom-elfs/20241011"
    if os.getenv("IDF_TARGET", "esp32c5") != "esp32c5":
        raise ValueError("IDF_TARGET conflicts with the required esp32c5 target")
    if output("git", "-C", sdk, "rev-parse", "HEAD") != SDK_REVISION:
        raise ValueError("expected ESP-IDF v5.5.5 at " + SDK_REVISION)
    if output("git", "-C", sdk, "status", "--porcelain", "--untracked-files=normal", "--ignore-submodules=none"):
        raise ValueError("expected a clean ESP-IDF SDK and submodules")
    # Keep the status prefix. '-' and '+' mean a missing or mismatched checkout.
    submodules = subprocess.check_output(["git", "-C", sdk, "submodule", "status", "--recursive"], text=True)
    if not submodules or any(not line.startswith(" ") for line in submodules.splitlines()):
        raise ValueError("expected all ESP-IDF submodules initialized at the pinned revisions")
    compiler_id = output(gcc, "--version").splitlines()[0]
    if compiler_id != f"riscv32-esp-elf-gcc (crosstool-NG {COMPILER_RELEASE}) 14.2.0":
        raise ValueError("unexpected compiler: " + compiler_id)

    if not (rom_dir / "esp32c5_rev0_rom.elf").is_file():
        raise ValueError("install esp-rom-elfs 20241011 under the selected IDF_TOOLS_PATH")

    build_dir = REPO / "target/c5-fd-reference" / selected["name"]
    config = build_dir / "sdkconfig"
    defaults = PROJECT / ("sdkconfig.bench" if bench or receive or telemetry else "sdkconfig.monitor" if monitor else "sdkconfig.defaults")
    env = dict(os.environ, IDF_PATH=str(sdk), IDF_TOOLS_PATH=str(tools),
               IDF_PYTHON_ENV_PATH=str(venv), ESP_ROM_ELF_DIR=str(rom_dir), IDF_TARGET="esp32c5",
               PATH=os.pathsep.join([str(gcc_bin), str(venv / "bin"), os.environ["PATH"]]),
               # All components and submodules are already local.
               IDF_COMPONENT_MANAGER="0", IDF_SKIP_CHECK_SUBMODULES="1",
               GIT_ALLOW_PROTOCOL="", PYTHONDONTWRITEBYTECODE="1")
    env.pop("IDF_EXTRA_ACTIONS_PATH", None)
    command = [venv / "bin/python", sdk / "tools/idf.py", "-B", build_dir,
               "-D", "IDF_TARGET=esp32c5", "-D", f"C5_REFERENCE_ROLE={role}",
               "-D", f"C5_REFERENCE_BENCH={'ON' if bench else 'OFF'}",
               "-D", f"C5_REFERENCE_TELEMETRY={'ON' if telemetry else 'OFF'}",
               "-D", f"C5_REFERENCE_RECEIVE={'ON' if receive else 'OFF'}",
               "-D", f"C5_REFERENCE_LISTEN_ONLY={'ON' if monitor else 'OFF'}",
               *(["-D", f"C5_REFERENCE_RX_GPIO={rx_gpio}", "-D", "C5_REFERENCE_NOMINAL_BITRATE=500000",
                  "-D", "C5_REFERENCE_DATA_BITRATE=2000000"] if monitor else []),
               "-D", f"SDKCONFIG={config}", "-D", f"SDKCONFIG_DEFAULTS={defaults}", "build"]
    subprocess.run(command, cwd=PROJECT, env=env, check=True)

    name = f"c5_fd_{role}" + ("_telemetry" if telemetry else "_receive" if receive else "_bench" if bench else "_monitor" if monitor else "")
    description = json.loads((build_dir / "project_description.json").read_text())
    expected = {"project_name": name, "app_bin": name + ".bin", "target": "esp32c5",
                "idf_path": str(sdk), "git_revision": "v5.5.5", "build_dir": str(build_dir),
                "config_file": str(config), "config_defaults": str(defaults),
                "project_path": str(PROJECT)}
    for field, value in expected.items():
        if description.get(field) != value:
            raise ValueError(f"unexpected {field} in generated project description")
    if Path(description["c_compiler"]).resolve() != gcc.resolve():
        raise ValueError("build selected a different C compiler")
    lines = set(config.read_text().splitlines())
    required = {'CONFIG_IDF_TARGET="esp32c5"', "CONFIG_APP_REPRODUCIBLE_BUILD=y",
                ("CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG=y" if monitor else "CONFIG_ESP_CONSOLE_NONE=y"),
                "CONFIG_ESP_CONSOLE_SECONDARY_NONE=y"}
    if required - lines:
        raise ValueError("missing required sdkconfig entries: " + ", ".join(sorted(required - lines)))
    symbols = output(gcc_bin / "riscv32-esp-elf-nm", "--defined-only", build_dir / (name + ".elf"))
    linked = {line.split()[-1] for line in symbols.splitlines() if line.split()}
    if bench or receive or telemetry:
        required_bench = {"CONFIG_ESP_INT_WDT=y", "CONFIG_ESP_TASK_WDT_EN=y", "CONFIG_ESP_TASK_WDT_INIT=y", "CONFIG_ESP_TASK_WDT_PANIC=y", "CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0=y"}
        if required_bench - lines:
            raise ValueError("missing bench watchdogs: " + str(required_bench - lines))
        required_symbols = {"twai_node_enable", "h1_v3_rx_runtime_receive" if receive else "twai_node_transmit"}
        if not required_symbols <= linked:
            raise ValueError("selected profile missing controller/runtime implementation")
    if not bench and not telemetry and "twai_node_transmit" in linked:
        raise ValueError("reference linked TWAI transmit")
    if not bench and not monitor and not receive and not telemetry and linked & {"twai_new_node_onchip", "twai_node_enable"}:
        raise ValueError("inactive role linked TWAI initialization")
    if monitor and not {"twai_new_node_onchip", "twai_node_enable"} <= linked:
        raise ValueError("monitor is missing TWAI initialization")
    if telemetry and not {"telemetry_prepare", "telemetry_next", "telemetry_complete"} <= linked:
        raise ValueError("telemetry is missing finite policy")
    image = build_dir / (name + ".bin")
    print(f"{role}: {image} ({image.stat().st_size} bytes) sha256={hashlib.sha256(image.read_bytes()).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("role", choices=("gateway", "ecu", "monitor"))
    parser.add_argument("--bench", action="store_true", help="explicit isolated active bench profile")
    parser.add_argument("--telemetry", action="store_true", help="explicit finite ECU FD64 fixture")
    parser.add_argument("--receive", action="store_true", help="explicit wire3 gateway capture profile")
    parser.add_argument("--rx-gpio", type=int, help="verified monitor RX GPIO (0..28)")
    try:
        args = parser.parse_args()
        build(args.role, args.rx_gpio, args.bench, args.receive, args.telemetry)
    except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))
