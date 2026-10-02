# Cansim user guide

For the shared language around the workstation, gateway adapter, CAN channel,
ECU, fixture, trace, and recording, start with the
[Cansim glossary](../learning/glossary.md).

## Current starting point

Cansim has a small runnable virtual tracer and an early native desktop shell;
it is not a general workbench yet. An explicit-port ESP32 receive path and a
strictly guarded motor-target HIL panel exist for the isolated bench, but their
complete HIL acceptance run remains open. Normal use therefore does not require
hardware. This guide grows alongside the product so every delivered feature has
clear, task-oriented instructions.

The first tutorial is a fully virtual motor network. It does not require ESP32
hardware, a vehicle, a DBC, or external CAN tooling.

For a short colleague-ready walkthrough combining the virtual workbench and
the isolated two-ESP physical CAN proof, see
[Demo getting started](demo-getting-started.md).

## First tutorial: virtual motor tracer

Follow [Run the virtual motor tracer](virtual-motor-tracer.md) to:

1. Open a virtual CAN session containing a controller and a motor ECU.
2. Send a forward, stop, or reverse motor command.
3. Advance deterministic virtual time without waiting for real time.
4. Inspect Classic-CAN command frames and CAN-FD motor-status frames in a
   trace.
5. Observe position and end-stop state, then repeat the same scenario and get
   the same result.

The [motor tracer-bullet plan](../plans/motor-virtual-ecu-tracer-bullet.md)
defines what this first tutorial does and does not prove.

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
