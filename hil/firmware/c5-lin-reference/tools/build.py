#!/usr/bin/env python3
"""Cross-build one inactive C5 LIN reference image with an already installed ESP-IDF."""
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


def build(role, rx_gpio=None, baud=None):
    monitor = rx_gpio is not None
    if monitor != (baud is not None):
        raise ValueError("monitor needs both --rx-gpio and --baud")
    if monitor and (not 0 <= rx_gpio <= 28 or not 1 <= baud <= 20000):
        raise ValueError("monitor RX GPIO must be 0..28 and baud 1..20000")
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

    build_dir = REPO / "target/c5-lin-reference" / (role + (f"-monitor-rx{rx_gpio}-{baud}" if monitor else ""))
    config = build_dir / "sdkconfig"
    defaults = PROJECT / "sdkconfig.defaults"
    env = dict(os.environ, IDF_PATH=str(sdk), IDF_TOOLS_PATH=str(tools),
               IDF_PYTHON_ENV_PATH=str(venv), ESP_ROM_ELF_DIR=str(rom_dir), IDF_TARGET="esp32c5",
               PATH=os.pathsep.join([str(gcc_bin), str(venv / "bin"), os.environ["PATH"]]),
               # All components and submodules are already local.
               IDF_COMPONENT_MANAGER="0", IDF_SKIP_CHECK_SUBMODULES="1",
               GIT_ALLOW_PROTOCOL="", PYTHONDONTWRITEBYTECODE="1")
    env.pop("IDF_EXTRA_ACTIONS_PATH", None)
    command = [venv / "bin/python", sdk / "tools/idf.py", "-B", build_dir,
               "-D", "IDF_TARGET=esp32c5", "-D", f"C5_LIN_ROLE={role}",
               "-D", f"SDKCONFIG={config}", "-D", f"SDKCONFIG_DEFAULTS={defaults}", "build"]
    if monitor:
        command[-1:-1] = ["-D", "C5_LIN_MONITOR=ON", "-D", f"C5_LIN_RX_GPIO={rx_gpio}", "-D", f"C5_LIN_BAUD={baud}"]
    else:
        command[-1:-1] = ["-D", "C5_LIN_MONITOR=OFF"]
    subprocess.run(command, cwd=PROJECT, env=env, check=True)

    name = f"c5_lin_{role}" + ("_monitor" if monitor else "")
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
                "CONFIG_ESP_CONSOLE_NONE=y", "CONFIG_ESP_CONSOLE_SECONDARY_NONE=y"}
    if required - lines:
        raise ValueError("missing required sdkconfig entries: " + ", ".join(sorted(required - lines)))
    symbols = output(gcc_bin / "riscv32-esp-elf-nm", "--defined-only", build_dir / (name + ".elf"))
    linked = {line.split()[-1] for line in symbols.splitlines() if line.split()}
    forbidden = {"uart_write_bytes"} if monitor else {"uart_driver_install", "uart_set_pin", "uart_write_bytes", "gpio_set_direction", "gpio_set_level"}
    if linked & forbidden:
        raise ValueError("inactive role linked UART or GPIO initialization/control")
    image = build_dir / (name + ".bin")
    print(f"{role}: {image} ({image.stat().st_size} bytes) sha256={hashlib.sha256(image.read_bytes()).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("role", choices=("commander", "responder"))
    parser.add_argument("--rx-gpio", type=int)
    parser.add_argument("--baud", type=int)
    try:
        args = parser.parse_args()
        build(args.role, args.rx_gpio, args.baud)
    except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))
