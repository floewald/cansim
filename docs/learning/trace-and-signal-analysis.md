# From CAN frames to signal analysis

This guide explains the difference between what Cansim records and what a user
sees in a message monitor, chart, panel, or simulation view.

## Four layers of one observation

```text
raw CAN frame
      ↓ observed at a bus/capture point, with time and provenance
typed session-journal event
      ↓ decoded using a fixture or imported definition
signal sample, for example position = 217 ticks
      ↓ projected for a task
trace | latest values | chart | topology | panel feedback
```

The raw frame is the evidence. The event says where and when Cansim learned
about it. A signal is an interpretation of its bytes. A UI view is a convenient
projection; it is never the recording pipeline or source of truth.

## Motor example

```text
Forward panel action
  → transmit intent for MotorCommand
  → successful virtual bus observation of the Classic-CAN command
  → virtual motor ECU updates its plant
  → CAN-FD MotorStatus observation
  → decode position/end-stop values for monitor and chart
```

The panel action is evidence of a requested command, not evidence that the
motor moved. The later status frame is evidence of what the ECU or its sensor
reported. With real hardware, a stepper or servo needs suitable feedback—such
as an encoder or a controller status message—before Cansim can display position.
Without it, any position is an ECU estimate or claim, not independently measured
mechanical truth.

## Planned workbench views

```text
┌ Network / endpoints ──┬ Trace: raw frames and optional audit lanes ┐
│ virtual / physical    │ ID, name, bytes, decoded summary, time     │
│ state / capability    │                                            │
├ Latest message values ┼────────────────────────────────────────────┤
│ position, end stops,  │ Signal chart / analysis timeline           │
│ freshness, validity   │ raw-linked samples, gaps, replay cursor    │
└───────────────────────┴────────────────────────────────────────────┘
```

| View | What it answers | Source |
| --- | --- | --- |
| Trace | Which raw frames were observed, and what control, controller, lifecycle, loss, or diagnostic facts occurred? | Typed journal. |
| Latest-value monitor | What is the last decoded position, state, unit, age, validity, and timestamp quality? | Cached/materialized signal projection. |
| Network view | Which simulated nodes, selected adapters, and endpoint states are declared or reported? | Workspace/fixture configuration plus lifecycle/capability facts. |
| Chart/replay | How did a decoded signal change over recorded or virtual time? | Raw-linked decoded sample history. |
| Panel | What command did an operator request, and which later feedback observation may be correlated with it? | Application action plus derived signal state. |

The layout above is a desired user experience, not a commitment to a particular
desktop framework or window arrangement.

## Why this stays efficient

- The engine appends canonical facts once; it does not make the UI the owner of
  capture or simulation.
- The trace reads pages/batches and filters rows. It must not cause one UI
  state update per incoming frame.
- A signal sample is decoded only from a `CanFrameObserved` event—not from a
  transmit intent, queue admission, or completion result. The latest-value
  monitor retains one current value per `(session, endpoint/capture context,
  message, signal, definition identity/revision when available)` key and
  updates the UI as a snapshot plus coalesced deltas.
- A chart initially plots real status samples as step/hold values. It shows
  gaps rather than inventing a smooth mechanical curve between 100-ms updates.
  Its age, axis, and replay cursor visibly identify virtual versus adapter/host
  clock domain and timestamp quality.
- At larger scale, chart rendering uses an indexed/decimated view for the
  current zoom level. A rendered point links either to its exact source event
  or to an explicit source-event range/set and aggregation rule; it never
  pretends that an average is one original measurement.
- UI lag/coalescing is distinct from capture loss. Detectable recorder or
  adapter loss becomes explicit journal evidence rather than silent gaps.

The first visual tracer will operate at the motor fixture's low rate. The
implemented virtual core already has an in-memory typed journal, but no trace
UI or derived views yet. A later trace-rendering probe measures pages,
batching, filtering, chart decimation, and whether a slow renderer can leave
the virtual journal/simulation unchanged at a representative workload before
performance claims are made.

## Recording and replay later

The current virtual transport uses an in-memory journal; the first tracer will
add derived views on top of it. F3 will decide the durable recording format and
guarantees. A candidate analysis model is:

1. Preserve raw typed journal facts first, with recorder health/gap evidence
   when loss is detectable. A later recorder must distinguish known, estimated,
   and unknown loss rather than promise every gap is countable.
2. Build optional decoded-signal indexes/caches that may retain source-event
   IDs, decoder/definition provenance, decode outcome, scaling, and unit.
3. Permit re-decoding raw evidence when a fixture/DBC/ARXML definition changes;
   F3/F4/F7 define whether and how an older derived value retains its original
   definition provenance.
4. Keep read-only analysis replay separate from a deterministic virtual
   scenario re-run. Neither may silently transmit to physical hardware.

A future replay network view also needs the workspace/fixture definition
revision and lifecycle facts valid at the replay cursor, rather than silently
using today's configuration. That is F3/F4 work, not a first-tracer promise.

See [ADR 0004](../adr/0004-tagged-can-session-journal.md) for the event
boundary and [the simulation/HIL primer](simulation-and-hil.md) for what
virtual and physical evidence can prove.
