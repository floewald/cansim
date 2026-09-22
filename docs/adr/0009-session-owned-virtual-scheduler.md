# ADR 0009: Session-owned deterministic virtual scheduler

## Status

Accepted and implemented as the scheduling part of **F2b.1**. This decision
enables the virtual motor tracer; replay, randomness, and hardware-clock work
remain separate.

## Context

The virtual transport already has one explicit session clock. A motor fixture
needs 10 ms plant ticks, 100 ms status publication, panel/scenario input, and
later receive-triggered actions without creating a second clock or silently
skipping work when time jumps.

## Decision

`VirtualCanSession` owns a private queue-only scheduler as well as its clock.
The queue contains generic **wake-ups**, not motor payloads or callbacks. A
fixture keeps the opaque `VirtualScheduleId` values it created and decides what
each returned wake-up means.

The scheduler's private total order is:

```text
(due virtual instant, phase, registration sequence)

Input (0) → Plant (1) → Publish (2)
```

The fixture drives a session in small deterministic steps:

```text
while let Due(work) = session.advance_to_next_due(target)? {
    fixture.handle(work, &mut session)
}
```

Each `Due` step moves the single session clock exactly to `work.due`. If no
work is due through the target, `ReachedTarget` moves it exactly to the target.
Ordinary `advance_to` and `advance_by` reject a target that would skip queued
work. A fixture handling a wake-up, or scheduling after a completed phase at
the same instant, may use only that phase or a later phase; an earlier phase is
a typed rejection.

Recurring work has a strictly positive period and reschedules from the prior
due instant:

```text
next_due = previous_due + period
```

It therefore cannot drift with host load, handler completion, or a large time
advance. Integer overflow is a typed scheduler error.

Receiver mailboxes have two deliberately distinct operations: `received_by`
is non-mutating inspection, while `drain_received_by` is a fixture-facing
logical-delivery cursor. Draining never changes the canonical journal or trace
projection; it prevents a polling ECU from re-processing old commands.

## Consequences

- The motor fixture can start now without its own timer or duplicated clock.
- An input at the same instant can deterministically affect that instant's
  plant update and publication according to the documented phase order.
- Scenario handlers own semantic action and error outcomes; the generic core
  only decides when they wake up.
- A direct jump cannot make periodic ECU behavior disappear silently.
- This is logical simulation order, not CAN arbitration, bitrate/frame
  duration, real-time pacing, or a physical adapter timestamp guarantee.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| Scheduler with its own `VirtualClock` | Risks divergent bus, ECU, and journal timestamps. |
| Generic callback/payload scheduler as the public core API | Pushes fixture behavior, error handling, and lifetimes into generic infrastructure before the first fixture proves what it needs. |
| Motor-private timer loop | Duplicates deterministic scheduling rules in every future fixture. |
| Session-owned queue of opaque wake-ups | Chosen: one clock, a small generic rule set, and fixture-owned behavior. |

## Explicitly deferred

- Cancellation, priorities beyond the three phases, work budgets, and a
  generic multi-fixture scheduler API.
- Random seeds, deterministic re-run versus analysis replay, durable recording,
  and cross-clock/hardware timestamp correlation.
- CAN arbitration/load/frame-duration simulation and all physical/HIL behavior.

## Validation

`crates/cansim-core/tests/virtual_scheduler_contract.rs` proves:

- total order by due time, phase, and registration sequence;
- same-time later-phase work and earlier-phase rejection;
- no-drift periodic timing across large advances;
- atomic rejection of past/zero-period work and manual time jumps that skip a
  due wake-up; and
- one shared clock for scheduler wake-ups and journaled CAN transmission.

`virtual_bus_contract.rs` additionally proves that draining an ECU mailbox does
not mutate raw journal history or create/remove a trace observation.

## Revisit trigger

Revisit when a second fixture proves that opaque wake-up IDs are insufficient,
or when a real workload needs a bounded, explicit policy for pathological event
counts rather than the current complete deterministic execution.
