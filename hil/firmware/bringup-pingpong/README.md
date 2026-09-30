# H0 ESP32 Classic-CAN ping/pong firmware

This is a **bench-only / not-Cansim-adapter** ESP-IDF project for the isolated
two-ESP32 electrical tracer described in
[the H0 plan](../../docs/bringup-pingpong.md). It is not gateway firmware, a
serial protocol prototype, a motor simulation, or a way to send arbitrary CAN
frames.

The default checked-in `safe` profile is electrically safe: it logs that H0 is
disabled and does **not** install or start the TWAI controller. The physical
profile requires both an ignored local board configuration recording D4's
verified pins/role and an explicit build selection; a safe build refuses to
configure while that local file exists.

## What is implemented

- Exact standard Classic-CAN `BenchPing`/`BenchPong` codec: IDs `0x7A0` and
  `0x7A1`, DLC 4, local protocol version, and XOR check byte.
- A portable, host-tested runner that starts only after the exact console
  command `start 3`; it emits no more than three single-shot pings.
- No intentional application retry. The adapter requests a single-shot
  transmission; a controller `TX_RETRIED` alert, timeout, unexpected traffic,
  bus error, queue overflow, or bus-off halts the active run.
- A narrow ESP-IDF legacy TWAI adapter in `main/h0_twai_espidf.c`, configured
  for 500 kbit/s, normal controller mode, one TX queue slot, and an accept-all
  hardware filter followed by strict H0 validation.

It has **not** yet been flashed or physically verified. A successful firmware
build or portable test does not prove wiring, termination, acknowledgement,
or Cansim integration.

## Pin and toolchain contract

This project pins ESP-IDF `v5.5.5` at the revision in
[idf-version.txt](idf-version.txt). The project-local SDK path is deliberately
ignored:

```text
hil/.toolchains/esp-idf-v5.5.5/
hil/.toolchains/espressif/
```

For a fresh checkout, install ESP-IDF with all required submodules—not a
shallow source-only clone. From the repository root:

```text
git clone --branch v5.5.5 --recurse-submodules \
  https://github.com/espressif/esp-idf.git hil/.toolchains/esp-idf-v5.5.5
mkdir -p hil/.toolchains/bootstrap-bin
python3.12 --version
ln -sfn "$(command -v python3.12)" hil/.toolchains/bootstrap-bin/python3
PATH="$PWD/hil/.toolchains/bootstrap-bin:$PATH" \
IDF_TOOLS_PATH="$PWD/hil/.toolchains/espressif" \
  hil/.toolchains/esp-idf-v5.5.5/install.sh esp32
```

`python3.12` is the deliberately selected local interpreter for this initial
macOS setup. If it is unavailable on another host, choose an ESP-IDF-supported
Python version explicitly and record it in the H0 run record; do not silently
fall back to an unknown host interpreter.

Each ESP-IDF configuration verifies the checkout's exact pinned Git revision
before expanding components.

## Host-only contract tests

These are fast, deterministic tests for the portable codec/state machine and
the H0 helper's no-hardware safety guard; they need neither ESP-IDF nor an
ESP32. They remain separate from the Rust quality gate because HIL is opt-in.

```text
cmake -S hil/firmware/bringup-pingpong/tests/host \
  -B hil/firmware/bringup-pingpong/build-host
cmake --build hil/firmware/bringup-pingpong/build-host
ctest --test-dir hil/firmware/bringup-pingpong/build-host --output-on-failure
```

## H0 command helper

`tools/h0ctl` is a Bash convenience wrapper for this **one bench-only
firmware project**. It does not select a board automatically, does not accept
CAN frames, and never enters `start 3` for the operator.

From the repository root:

```text
hil/firmware/bringup-pingpong/tools/h0ctl ports
hil/firmware/bringup-pingpong/tools/h0ctl host-test
hil/firmware/bringup-pingpong/tools/h0ctl safe-build
hil/firmware/bringup-pingpong/tools/h0ctl safe-flash \
  --port /dev/cu.usbserial-<identified-esp32-port>
hil/firmware/bringup-pingpong/tools/h0ctl safe-monitor \
  --port /dev/cu.usbserial-<identified-esp32-port>
```

The physical-profile commands remain deliberately more explicit. They require
the D4 local board configuration to name the requested role and require the
literal acknowledgement `--isolated-bench` for flash or monitor:

```text
hil/firmware/bringup-pingpong/tools/h0ctl physical-build --role ping
hil/firmware/bringup-pingpong/tools/h0ctl physical-flash \
  --role ping --port /dev/cu.usbserial-<bench-ping-port> --isolated-bench
```

Run `h0ctl help` for the complete command list. The helper expects the pinned
project-local SDK by default; an intentional alternate local SDK location can
be supplied through `CANSIM_H0_IDF_PATH` and `CANSIM_H0_IDF_TOOLS_PATH`.

## Safe default ESP32 build

After installing the SDK, build the checked-in safe configuration:

```text
export CANSIM_ROOT="$(git rev-parse --show-toplevel)"
export IDF_TOOLS_PATH="$CANSIM_ROOT/hil/.toolchains/espressif"
export PATH="$CANSIM_ROOT/hil/.toolchains/bootstrap-bin:$PATH"
. "$CANSIM_ROOT/hil/.toolchains/esp-idf-v5.5.5/export.sh"
cd "$CANSIM_ROOT/hil/firmware/bringup-pingpong"
idf.py -B build-safe build
```

This verifies the ESP-IDF/TWAI compilation boundary only. It produces no
physical result until an operator completes the preflight below.

For a USB-only smoke test, leave the local physical board configuration absent,
attach one identified ESP32 over a USB **data** cable, and use a separate
terminal for its monitor:

```text
ls /dev/cu.*
idf.py -B build-safe -p /dev/cu.<identified-esp32-port> flash monitor
```

The safe image logs that the electrical tracer is disabled and does not install
or start the TWAI controller. It proves flashing and serial monitoring only;
it sends no CAN frames and is not a physical H0 result.

## Physical H0 run: only after D4 preflight

1. Complete [the H0 run record](../../fixtures/h0-run-record-template.md):
   board/USB identity, 3.3 V, shared ground, transceiver labels and `RS`, two
   endpoint 120-ohm terminators, power-off approximately 60-ohm bus check, and
   selected pins.
2. Copy `main/h0_board_config.local.h.example` to the ignored
   `main/h0_board_config.local.h`. Uncomment and fill only the **observed**
   role and GPIOs. Do not use candidate GPIO values as a substitute for D4.
3. For the first board, select `H0_BOARD_ROLE_BENCH_PING`, build with the
   explicit physical profile into a fresh `build-physical-ping` directory,
   then flash/monitor its identified serial port.
4. Change the local file to `H0_BOARD_ROLE_BENCH_PONG`, build with the explicit
   physical profile into fresh `build-physical-pong`, and flash/monitor the
   other identified serial port.
5. With both boards on the isolated terminated bench, wait for the BenchPing
   prompt and type exactly `start 3`. Record three `PASS sequence=N` lines.

For example, after D4 has been completed:

```text
idf.py -B build-physical-ping -D H0_BUILD_PROFILE=physical \
  -p /dev/cu.<bench-ping-port> build flash monitor
idf.py -B build-physical-pong -D H0_BUILD_PROFILE=physical \
  -p /dev/cu.<bench-pong-port> build flash monitor
```

The `start 3` run sends its first ping only after the manual command. It waits
strictly less than one second for a terminal TX result, then strictly less than
one second for one matching pong; an event at either deadline fails. It waits
at least one second from TX success before issuing the next ping. There is no
automatic application retry. A controller/TX fault or missing TX outcome locks
the run until board reset; an unexpected frame or missing pong needs a new
explicit `start 3` command after the bench has been checked.

Do not connect this bench to a vehicle or company bus. Do not treat it as
Cansim HIL: H0 proves only the isolated Classic-CAN electrical path.
