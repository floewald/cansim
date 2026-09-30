# H0 command-line tooling

## Outcome

Provide one H0-only Bash helper that makes the documented ESP32 bench build,
flash, and serial-monitor steps repeatable while preserving the safe/physical
profile boundary.

## Non-goals

- No Cansim hardware adapter, gateway protocol, arbitrary CAN sender, or
  desktop integration.
- No automatic device selection: every flash/monitor action requires an exact
  existing supported USB-UART port (the common macOS `usbserial`, CP210x, and
  CH340 naming families are recognized).
- No automatic H0 run: the firmware still requires the operator to type
  `start 3` on the BenchPing serial console.

## Commands

`h0ctl` will support: `ports`, `host-test`, `safe-build`, `safe-flash`,
`safe-monitor`, `physical-build`, `physical-flash`, and `physical-monitor`.
Physical flash/monitor commands require `--isolated-bench`; physical commands
also verify that the ignored local board configuration is present, marked
verified, and names the requested role.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A disconnected or non-USB serial target cannot be flashed. | Shell contract: a missing or non-supported USB-UART `--port` exits before invoking ESP-IDF. | `/dev/cu.Bluetooth-Incoming-Port` is rejected. | That the selected port belongs to the intended labelled board. |
| Safe and physical builds cannot be confused. | Helper checks safe has no local physical config; physical checks exact verified role and separate build directory. | Physical flash without `--isolated-bench` or missing config is rejected. | Electrical CAN wiring/termination. |
| The helper does not arm traffic. | Command inspection and `bash -n`; only ESP-IDF build/flash/monitor is invoked. | No command accepts frame data or sends `start 3`. | Physical firmware behavior after a human starts a run. |
| Host-only behavior remains available without ESP-IDF. | `h0ctl host-test` runs CMake/CTest directly. | Toolchain absence does not affect `help`, `ports`, or host test. | ESP-IDF compilation/flash on all supported hosts. |
