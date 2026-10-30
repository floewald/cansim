# ADR 0003: Protocol-family boundary

## Context

Cansim's initial virtual workbench supports Classic CAN and CAN FD. LIN is a
credible later requirement, but its exact workplace role, hardware, and LDF
artifacts are still discovery work.

CAN and LIN share useful operational concerns—sessions, selected endpoints,
clock provenance, recording, trace presentation, lifecycle, and physical-bus
safety. They do not share wire or simulation semantics. CAN has arbitration,
standard/extended identifiers, Classic/FD payload rules, and CAN controller
state. LIN has a master schedule, header/response exchanges, protected IDs,
checksums, and master/slave participation.

Making LIN an unusual kind of CAN frame, or creating a generic `Frame` before
we know both protocols' acceptance contracts, would hide those differences and
make the first CAN implementation harder to reason about.

## Decision

Status update: the [standalone LIN tracer](../plans/virtual-lin-tracer.md) now
implements one bounded logical LIN schedule and typed header/response facts.
A later [bounded CAN/LIN example](../plans/virtual-can-lin-timeline.md)
uses one virtual scheduler while retaining distinct protocol facts. This does
not establish a general multi-protocol runtime or physical LIN.

Use a narrow, shared session-level coordination boundary with separate
protocol-owned models and ports.

- **CAN is a separate protocol family.** It owns Classic CAN,
  CAN FD, CAN identifiers, frames, arbitration, capabilities, controller
  state, and CAN adapter operations.
- **LIN is a separate protocol module.** It owns LIN headers, responses,
  schedules, checksums, capabilities and adapter operations as each is
  implemented. The current tracer covers only the bounded logical profile.
- Shared application/domain services may coordinate session lifecycle, virtual
  clock ownership, event identity/provenance, recording/audit integration, and
  passive trace subscriptions. A shared event envelope may carry only such
  operational metadata; it must not acquire generic `id`, `data`, `DLC`,
  direction, or protocol-specific flags.
- Captured and recorded traffic remains a tagged, versioned typed event (for
  example, CAN event, future LIN event, lifecycle event, or audit event), not
  a flattened universal frame. Raw traffic and parsed/decoded derivatives stay
  distinct.
- A frame does not own a timestamp. Its observation/event carries timestamp
  provenance and a protocol-owned endpoint reference. Physical adapters are
  assumed to have separate clock domains unless a capability explicitly proves
  a common timebase. F2 will define exact ordering and replay semantics.
- Adapter ports and physical-transmit permissions are protocol-specific. There
  is no universal `send(Frame)`, `configure(...)`, or protocol-neutral arm
  token. An arm scope binds the selected adapter endpoint, protocol family,
  capability/configuration snapshot, expiry, and actor.
- The UI may derive a protocol-neutral trace-row *view* for display and common
  metadata filters. That view is not the canonical domain or recording model.

The shared scheduler may wake protocol runtimes at deterministic times, but it
does not decide protocol behavior: CAN resolves CAN arbitration internally;
future LIN resolves schedule/header/response behavior internally. Cross-
protocol routing, when needed, will be an explicit higher-level actor rather
than an implicit generic event bus.

## Consequences

- The virtual motor tracer bullet and ESP32 HIL lane remain CAN-only and take
  no LIN dependency. The ESP32 serial protocol carries typed CAN events only.
- A future multi-channel device can expose typed CAN and LIN endpoints beneath
  one discovered physical device without flattening their capabilities or
  opening the same vendor handle independently.
- Recording and audit infrastructure can preserve common provenance while
  retaining protocol semantics and raw data. A recording gap identifies the
  affected typed endpoint/protocol and source queue.
- Time correlation across physical adapters is not implied by a globally
  ordered recording stream. F2 must define clock domains, uncertainty, and
  deterministic virtual ordering.
- This decision originally introduced no LIN crate, placeholder LIN enum
  variant, generic protocol registry, plugin mechanism, or cross-protocol
  mapping. The later standalone LIN tracer implements typed LIN behavior.
  That avoids delaying the CAN tracer bullet with speculative abstraction.
- F1 now defines the CAN frame/event vocabulary within this boundary; F3, F5,
  and future LIN work define their own detailed recording, safety, and
  protocol acceptance contracts.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| One generic `Frame` and `send` API | Convenient for an early trace table, but immediately loses or distorts CAN FD flags/arbitration and LIN's scheduled header/response semantics. |
| Fully separate CAN and LIN application stacks | Avoids a generic frame, but duplicates session, recorder, clock-provenance, and safety logic that genuinely is shared. |
| A generic protocol/plugin framework now | Premature while LIN has no approved acceptance slice; it would create abstractions with no behavior to validate. |

## Validation

- The CAN tracer bullet compiles and runs with no LIN dependency or placeholder
  LIN behavior.
- A CAN command cannot target a future LIN endpoint by type or through a
  generic send operation.
- A CAN event can be journaled with stable operational metadata without
  flattening CAN fields into a protocol-neutral frame.
- Passive UI/recording subscribers do not change deterministic simulation
  state or event order.
- A future mixed-session fixture preserves distinct physical clock domains
  unless an adapter declares an explicit correlation capability.

## Revisit trigger

Revisit after an approved LIN workflow/LDF and hardware acceptance slice shows
that the shared operational envelope is either insufficient or improperly
coupled. Also revisit if a real multi-protocol interface proves a common clock
or device-level safety constraint that changes the stated endpoint model.
