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

To generate a read-only workbench snapshot with the same topology, position
chart, and raw rows:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 --html target/cansim/motor-v1-demo.html
```

Open the generated HTML file in a browser. It is a local inspection artifact:
its embedded interaction filters already-rendered rows by Classic/CAN-FD form
and virtual-time cursor, and dims future chart samples. It has no network
calls, does not advance the simulation, and cannot control a physical bus. It
is useful for checking the visual information hierarchy before choosing Tauri,
Electron, or another desktop shell.

The default preset sends one forward command. A second fixed virtual input
sequence gives the trace and chart a stop/reverse transition without making the
browser a simulator controller:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 \
  --preset forward-stop-reverse --html target/cansim/motor-forward-stop-reverse.html
```

It sends forward at 0 ms, disabled stop at 400 ms, and reverse at 700 ms. The
ECU applies each command at its next 10 ms input phase, so the final one-second
status reports position 10 and reverse motion. These two fixed presets are
demonstration inputs, not a general panel, scripting, or automation API.

## Try the experimental desktop tracer

The native tracer is another view of those same fixed virtual sessions:

```text
cd apps/cansim-desktop
npm run tauri dev
```

It initially shows four raw observations. Select a row to inspect its source
journal sequence, CAN identity/form, raw payload, capture point, provenance,
and optional motor interpretation. Use **Load next virtual trace page** to
continue. Paging is read-only: it cannot advance virtual time, change the
motor, or access a physical adapter. It is a small trace-rendering probe, not a
recorder, replay tool, or general CAN panel.

The **Latest messages** table sits alongside the chart and ordered trace. It
shows one row per bus endpoint, CAN identifier format/ID and frame form, with
the latest bytes, DLC/FD flags and the observed count in the **full completed
virtual journal**. For Forward, status has count 10 even before all its trace
pages are loaded. Its age is elapsed **virtual time at the completed reference**,
not “seconds since the ESP last replied” or a health indicator.

Select a latest raw reference to share the trace/chart cursor. If its trace page
is not loaded, the table still shows the original latest observation and labels
the missing page; selection does not fetch it. Load pages explicitly to reveal
that fact in the ordered trace/chart. A new preset clears prior-source data;
repeated selections do not add to the counts. This table currently applies only
to the completed virtual fixture, not H1/H2 live reception or recordings.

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

This is not a durable recording/replay implementation, DBC or ARXML decoder,
physical CAN proof, or CAN-FD hardware validation. The fixed presets are
deliberately not a general control panel. The ESP32 bench remains a separate,
opt-in Classic-CAN learning setup. See the
[motor tracer plan](../plans/motor-virtual-ecu-tracer-bullet.md) and
[physical-bus safety boundary](../safety/physical-bus-and-automation.md).
