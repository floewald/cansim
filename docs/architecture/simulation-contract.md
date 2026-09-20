# Simulation contract

The virtual network is a product transport, not a test double.

## It provides

- One or more named virtual CAN buses.
- ECU behavior, periodic messages, receive-triggered reactions, and controlled
  faults.
- A deterministic virtual clock that tests can advance without waiting for wall
  time.
- The canonical **CAN** transport contract that the eventual ESP32 serial and
  future CAN hardware adapters must implement. A future LIN simulation will
  have its own LIN transport contract while sharing only session/clock/recording
  coordination.
- Reusable network fixtures for tests, demos, UI development, and automation.

## Rules

- Domain tests must not rely on wall-clock delays for simulation behavior.
- A recording from a deterministic fixture must reproduce the same frame order,
  timestamps, and decoded values.
- Simulators begin declarative. Python or another script extension is for
  complex behavior only, and must run through the same safety/audit boundary.
- Virtual faults are explicit, scheduled, and recorded events. They identify
  their layer (plant, ECU, receiver, logical transport, or controller state)
  and may suppress, delay, or derive a new event; they never mutate a frame
  already observed/recorded. Wire-level errors such as CRC/stuffing failures
  are separate controller/wire faults, not fabricated malformed data frames.

See [simulation faults and fidelity](../learning/simulation-faults-and-fidelity.md)
for the staged realism model and its limits.

The first simulation fixture is a virtual motor ECU: command input, periodic
status, bounded mechanical position, and end stops. It must exercise trace,
transmit, filtering, recording, replay, deterministic time, and the future
panel boundary without depending on hardware, DBC parsing, or automation code.
