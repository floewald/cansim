# Cansim user guide

## Pre-release status

Cansim has no runnable desktop application yet. This guide is being written
alongside the product so that every delivered feature has clear, task-oriented
instructions. Pages marked **planned** describe the agreed user journey; they
are not commands a user can run today.

The first usable tutorial will be a fully virtual motor network. It will not
require ESP32 hardware, a vehicle, a DBC, or external CAN tooling.

## Planned first tutorial: virtual motor tracer

The initial learning flow will let a user:

1. Open a virtual CAN session containing a controller and a motor ECU.
2. Send a forward, stop, or reverse motor command.
3. Advance deterministic virtual time without waiting for real time.
4. Inspect Classic-CAN command frames and CAN-FD motor-status frames in a
   trace.
5. Observe position and end-stop state, then repeat the same scenario and get
   the same result.

The [motor tracer-bullet plan](../plans/motor-virtual-ecu-tracer-bullet.md)
defines what this first tutorial will and will not prove.

Before the UI exists, see
[from CAN frames to signal analysis](../learning/trace-and-signal-analysis.md)
for the mental model behind trace rows, latest values, charts, simulation views,
and panel feedback.

## Guide sections that will grow with delivered behavior

- Virtual sessions, trace filtering, and deterministic replay.
- Sending one-off and cyclic frames.
- Message and signal definitions from Cansim-owned configuration and supported
  imported artifacts such as DBC/ARXML profiles.
- Simulation fixtures, scenarios, tests, and later declarative panels.
- Local automation clients and their virtual-versus-hardware capabilities.
- Recording/export and compatibility profiles.
- Opt-in physical adapters and HIL.

## Safety boundary

Virtual networks are the default environment. Physical transmission will always
require deliberate adapter selection and arming, and the ESP32 bench is only an
isolated learning setup. Cansim is not currently a vehicle or safety-critical
network tool. See [physical-bus and automation safety](../safety/physical-bus-and-automation.md).
