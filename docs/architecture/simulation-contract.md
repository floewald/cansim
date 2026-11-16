# Simulation contract

The virtual network is a product transport, not a test double.

## Implementation status

The Rust core currently provides an in-memory `VirtualCanSession` with a
session-wide explicit virtual clock and deterministic wake-up queue, typed
journal, zero or more registered CAN endpoints, logical receiver mailboxes,
and a Classic/FD/remote raw-frame path. The `motor-v1` fixture supplies a
runnable deterministic ECU/periodic-traffic scenario, a bounded read-only
application observation-query probe, a text CLI projection, and an early
Tauri/React native tracer for bounded pages from fixed sessions. The desktop
tracer does not own the journal or simulation and has no hardware capability.
An identified virtual recorder coordinator can add bounded, ordered in-memory
recording-health facts. A private local adapter can persist a small managed
virtual attempt and recover its finalization state or verified contiguous
prefix; its application-owned inspection path returns bounded immutable typed
historical facts. It does not re-run a fixture, mutate a session, or transmit.
The recorder now has an explicit accepted-prefix release seam: global journal
sequences remain stable while retained memory can be released after a successful
identified drain. Default finite callers retain all history; receiver mailboxes,
configured observations and decisions are not bounded by this seam. It does not
yet enable continuous configured capture. There is still no replay-as-simulation or generic fault engine. The owned
[LOCAL-001 tracer](../plans/local-ticket-timeout-implementation.md) adds a finite
receiver-layer suppression example using this same virtual session scheduler;
its explicit fault/delivery evidence does not alter original bus observations. A receive-only ESP32 serial
adapter can produce typed physical facts after an explicit host selects a port;
the desktop can render its bounded raw trace and loss-segmented motor chart.
The separate guarded `motor-target-v1` application/USB/CAN/ECU loop has
[isolated HIL evidence](../../hil/fixtures/h2-guarded-target-2026-10-02.md).
That does not prove native UI operation, the virtual `motor-v1` wire profile,
fault recovery or durable live capture. The virtual and ESP fixtures have
different codecs and must remain clearly labeled.

The current behavior is limited by [ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md)
and [ADR 0008](../adr/0008-initial-discrete-virtual-time.md), plus
[ADR 0009](../adr/0009-session-owned-virtual-scheduler.md). In particular,
logical delivery/scheduling is not CAN arbitration, wire timing, ACK, or HIL
proof.

The separate [standalone LIN tracer](../plans/virtual-lin-tracer.md) now owns
one bounded logical LIN schedule and virtual clock, with typed header and
response evidence and enhanced checksum. It retains its standalone clock and
API. A separate bounded
[CAN/LIN timeline example](../plans/virtual-can-lin-timeline.md) drives the
clock-free LIN behavior and a CAN motor fixture from the existing CAN session
scheduler. This transitional composition is not yet a general protocol-neutral
project runtime, cross-protocol gateway or mixed recording.

## Target contract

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
- Rust remains the rest-bus engine implementation: one deterministic scheduler
  and application boundary own timing and evidence. C-authored behavior may be
  evaluated later against a concrete use case; no C ABI, plugin loader or
  second runtime is selected by this direction.
- A recording from a deterministic fixture must reproduce the same frame order,
  timestamps, and decoded values.
- Simulators begin declarative. The selected first authoring tracer uses
  Python to define/generate inert workspace material, not execute timed
  behavior. Native validation precedes a run; generated definitions run without
  Python. A later runtime script/custom-model extension is a separate decision
  for unmet complex behavior and retains the same safety/audit boundary. See
  the [workspace tracer](../plans/python-defined-motor-workspace.md).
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
