# Run the virtual motor tracer

## What it is

This is Cansim's first runnable tracer bullet. It runs entirely in deterministic
virtual time: a controller sends one Classic-CAN command, a synthetic motor ECU
updates its ideal position model every 10 ms, and it publishes CAN-FD status
every 100 ms. No ESP32, CAN interface, network connection, or wall-clock delay
is involved.

## Run it

From the repository root, after installing the Rust toolchain selected by
`rust-toolchain.toml`:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1
```

The default summary should report:

- one virtual second elapsed;
- motor position `100` ticks, moving forward;
- `11` observed CAN frames: one Classic-CAN command and ten CAN-FD statuses;
- latest status counter `9`.

To print the raw trace rows and payload bytes as well:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 --trace
```

To generate a read-only visual report with the same topology, position chart,
and raw rows:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 --html target/cansim/motor-v1-demo.html
```

Open the generated HTML file in a browser. It is a local static inspection
artifact: it has no JavaScript, network calls, or physical-bus control. It is
useful for checking the visual information hierarchy before choosing Tauri,
Electron, or another desktop shell.

The first row is command ID `0x100` with payload `[01 01 64]`: enabled,
forward, 100%. Status ID `0x101` is a 16-byte CAN-FD frame. At one virtual
second its leading payload bytes are `[64 00 03 64 09 …]`, meaning position
100, moving forward, speed 100%, rolling counter 9.

## Timing model

The controller's command is observed at virtual time zero. The motor consumes
it at the input phase of the next 10 ms tick. At a shared instant Cansim runs
`Input → Plant → Publish`, so the status at 100 ms includes that tick's updated
position. Repeating the same command/time sequence produces byte-identical
report output and the same ordered journal facts.

## What this does not prove

This is not a live desktop trace UI, durable recording/replay implementation,
DBC or ARXML decoder, physical CAN proof, or CAN-FD hardware validation. The
static report is deliberately not a control panel. The ESP32 bench remains a
separate, opt-in Classic-CAN learning setup. See the
[motor tracer plan](../plans/motor-virtual-ecu-tracer-bullet.md) and
[physical-bus safety boundary](../safety/physical-bus-and-automation.md).
