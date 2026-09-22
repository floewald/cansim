# ADR 0007: Virtual CAN journal and logical transport slice

## Status

Accepted and implemented as **F1b.2a**. This is the virtual-only subset of
[ADR 0004](0004-tagged-can-session-journal.md), not a complete adapter or
recording contract.

## Context

The first motor tracer needs a real transport path before a desktop UI, a
physical adapter, or durable recording exists. It must preserve the distinction
between asking to send a frame, admitting that request, observing it on a
virtual bus, and completing logical delivery. It must also work for more than
one virtual bus without each bus inventing its own timeline or history.

## Decision

`VirtualCanSession` owns one explicit virtual clock, one append-only in-memory
CAN journal, session-scoped transmission IDs, and zero or more virtual buses
identified by typed `CanEndpointId` values.

For a known virtual endpoint, an already validated `CanFrame` produces these
facts at the current virtual instant, in this exact append order:

```text
TransmitIntent
TransmitAccepted
FrameObserved(capture = VirtualBusMonitor)
logical delivery to every registered virtual receiver
TransmitCompleted(evidence = VirtualBusDelivered)
```

There is exactly one `FrameObserved` fact for an accepted logical transmission,
regardless of how many simulated receiver mailboxes get a copy. By default the
sender does not receive its own frame even if registered as a receiver; a
future named virtual loopback mode must opt into that behavior. The default
trace is a projection of `FrameObserved` entries; intent, lifecycle, and
rejection facts remain audit/detail facts.

For an unknown endpoint, the session produces only `TransmitIntent` followed
by `TransmitRejected(UnknownEndpoint)`. It produces no acceptance, observation,
completion, or receiver delivery. Every attempt receives a new session-scoped
`CanTxId`; journal sequence is separately one-based and append ordered.

Virtual actor identity belongs in the intent and observation provenance, never
inside `CanFrame`. The virtual path accepts the three v1 frame forms from
[ADR 0005](0005-v1-can-frame-forms-and-extension-seam.md): Classic data,
Classic remote, and CAN FD data. A Classic remote frame is delivered as a raw
request; it never creates an implicit response.

`VirtualBusDelivered` is deliberately weak, honest evidence: the virtual bus
finished its logical mailbox-delivery step. It is not CAN arbitration, wire
timing, physical ACK, remote ECU semantic acceptance, sensor feedback, or
motor movement.

## Consequences

- The motor fixture can use one canonical path for Classic commands and CAN FD
  status frames, while a trace cannot acquire duplicate rows merely because
  extra simulated ECUs subscribe.
- Multiple virtual buses share a session timeline and canonical append order.
- Valid raw transport is distinct from a fixture's semantic command decoding;
  an invalid motor command payload may be transported successfully and then be
  rejected by the motor ECU without rewriting transport facts.
- The implementation deliberately exposes no serial, USB, physical CAN,
  arming, ACK, controller result, adapter echo, hardware timestamp, or retry.
- The in-memory journal is neither a recording file nor a replay feature.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| A frame-only virtual trace | Collapses user intent, transport state, and observation into a misleading single row. |
| One journal and clock per virtual bus | Breaks session-wide ordering and becomes wrong as soon as a fixture uses multiple buses. |
| Direct receiver callbacks as trace events | Makes receiver count affect trace facts and opens nondeterministic re-entrancy. |
| Session journal plus logical receiver mailboxes | Chosen: small, testable, and honest about what has actually occurred. |

## Explicitly deferred

- **F1b.2b:** physical adapter capabilities, capture/echo strength,
  controller/lifecycle/loss facts, and supported-frame preflight beyond an
  unknown virtual endpoint.
- **F2 scheduling:** equal-time phase order, periodic work, receiver reactions,
  and a scheduler that drives the shared session clock.
- **F3:** durable recording, replay, backpressure, loss, and indexing.
- CAN arbitration, frame-duration/load modelling, controlled faults, and all
  physical/HIL behavior.

## Validation

`crates/cansim-core/tests/virtual_bus_contract.rs` proves that:

- Classic CAN, CAN FD, and remote frames retain their bytes/forms;
- a successful request has one observation even with two receivers;
- unknown endpoints produce only intent plus terminal rejection;
- a remote frame has no implicit response; and
- all emitted lifecycle facts use explicit virtual time.

## Revisit trigger

Revisit when the scheduler, motor fixture, or first physical adapter needs a
lifecycle/capability fact this narrow virtual slice cannot state honestly.
