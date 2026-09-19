# Simulation contract

The virtual network is a product transport, not a test double.

## It provides

- One or more named virtual CAN buses.
- ECU behavior, periodic messages, receive-triggered reactions, and controlled
  faults.
- A deterministic virtual clock that tests can advance without waiting for wall
  time.
- The same **CAN** transport contract used by ESP32 serial and future CAN
  hardware adapters. A future LIN simulation will have its own LIN transport
  contract while sharing only session/clock/recording coordination.
- Reusable network fixtures for tests, demos, UI development, and automation.

## Rules

- Domain tests must not rely on wall-clock delays for simulation behavior.
- A recording from a deterministic fixture must reproduce the same frame order,
  timestamps, and decoded values.
- Simulators begin declarative. Python or another script extension is for
  complex behavior only, and must run through the same safety/audit boundary.
- Virtual faults are explicit events: dropped frames, delayed messages,
  malformed payloads, bus-off/error states where the abstraction can represent
  them, and missing periodic traffic.

The first simulation fixture is a virtual motor ECU: command input, periodic
status, bounded mechanical position, and end stops. It must exercise trace,
transmit, filtering, recording, replay, deterministic time, and the future
panel boundary without depending on hardware, DBC parsing, or automation code.
