# ADR 0008: Initial discrete virtual time

## Status

Accepted and implemented as **F2a** for the clock value and monotonic manual
advance. [ADR 0009](0009-session-owned-virtual-scheduler.md) separately adds
F2b.1 scheduling; replay semantics remain deliberately open.

## Context

The virtual transport needs timestamps now, but host wall time would make the
same scenario depend on scheduling, machine load, and UI activity. The first
implementation must establish an unambiguous, portable time basis without
pretending that it already models CAN wire time or physical hardware clocks.

## Decision

Use opaque `VirtualInstant` and `VirtualDuration` values measured in integer
nanoseconds from the beginning of one virtual session. A newly created session
starts at exactly `VirtualInstant::ZERO`.

The session owns its `VirtualClock`. It moves only when application/simulation
code explicitly calls one of these operations:

```text
advance_to(target)   target must be greater than or equal to now
advance_by(duration) now + duration uses checked arithmetic
```

Backward movement and arithmetic overflow return typed errors without changing
the clock. Every lifecycle fact emitted by the current virtual transport gets
the session clock's current instant. No API in this slice reads host elapsed
time, starts a timer/thread, sleeps, or lets a UI refresh advance the clock.

The nanosecond unit is an exact representation unit, not a claim that the
simulator yet models nanosecond CAN arbitration or that hardware timestamps
will have that resolution or accuracy.

## Consequences

- Tests can advance virtual time instantly and make exact timestamp assertions.
- Multiple virtual buses in one session share one time origin.
- A future scheduler must drive this session clock rather than give each ECU or
  bus an independent clock.
- Physical clock correlation, timing quality, and real-time pacing remain
  separate adapter work.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| `Instant`/timers/sleeps | Non-repeatable under load and needlessly slow for simulation tests. |
| Floating-point seconds | Makes equality, periodicity, and replay reasoning fragile. |
| Per-bus wall-clock timestamps | Cannot establish a deterministic session history. |
| Integer session-relative virtual nanoseconds | Chosen: exact, portable, and independent of wall time. |

## Explicitly deferred

- Equal-time scheduler phases, registration order, periodic scheduling, and
  same-time receiver reactions.
- Random seeds, deterministic re-run versus analysis replay, and persistent
  replay semantics.
- Cross-clock correlation, adapter timestamp provenance, clock drift, and
  hardware tolerance rules.
- CAN arbitration, bit timing, frame duration, and bus-load simulation.

## Validation

The virtual transport contract tests prove that time remains at zero until
explicitly advanced, all facts from one transmission share that instant, and a
backward advance is rejected without mutating the clock.

## Revisit trigger

Revisit when the motor tracer introduces recurring work or when an adapter
needs a clock-domain and timestamp-quality contract.
