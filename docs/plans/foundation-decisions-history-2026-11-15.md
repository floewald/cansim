> Historical snapshot retained on 2026-11-15. Status, ordering, branch names
> and permissions below describe earlier checkpoints, not current readiness.
> Resume from [open-fundamental-decisions.md](open-fundamental-decisions.md); no historical bench record grants hardware authority.
> Open backlog items are preserved, not implicitly completed or cancelled.

<!-- Preserved snapshot begins -->

# Open fundamental decisions

This project is intentionally not ready for a desktop application scaffold.
A narrow virtual transport foundation is implemented; the first section below
now identifies the remaining decision before the virtual **motor** tracer
bullet. The later section identifies decisions that gate their corresponding
feature. The point is to reduce expensive corrections later—not to turn
planning into an attempt to predict every future feature.

## Resolved foundation

- **Protocol-family boundary:** [ADR 0003](../adr/0003-protocol-family-boundary.md)
  separates shared session/recording/clock coordination from typed CAN and
  future LIN semantics. It does not commit Cansim to implementing LIN yet.
- **Rust-core toolchain and local validation (F6a):**
  [ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md)
  selects pinned Rust, Cargo workspace/commands, deterministic tests, and
  offline docs checks. F6b remains a later UI/Node, coverage, desktop-test,
  and hardware/CI decision; it does not block the core-only virtual tracer.
- **Virtual CAN transport (F1b.2a):**
  [ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md)
  implements a typed in-memory virtual journal, logical delivery, exact virtual
  provenance, one default monitor observation, and honest rejection behavior.
  Physical adapter vocabulary remains F1b.2b.
- **Initial virtual time (F2a):**
  [ADR 0008](../adr/0008-initial-discrete-virtual-time.md) implements a
  session-wide integer clock that only moves when explicitly advanced. It does
  not yet decide scheduling or replay.

## Ready for the virtual motor tracer bullet

The necessary scheduling/causal-ordering subset is now implemented by
[ADR 0009](../adr/0009-session-owned-virtual-scheduler.md): explicit phases,
registration tie-breaks, past-time rejection, no-drift recurrence, and a
single session clock. The motor tracer may now start with failing plant/ECU
tests.

Physical adapter capability, capture/echo, controller/loss, and hardware-clock
vocabulary remain an F1b.2b feature gate. They do not block the virtual motor
fixture and must not be inferred from the virtual path. Replay modes, seed
policy, and real hardware time remain F2b.2 work and likewise do not block the
nominal virtual motor fixture.

## Must resolve before the corresponding feature

- **Recording truth.** Define what “lossless” guarantees, how overload and
  disk failure are represented, bounded-memory behavior, file finalization,
  provenance, and initial measurable traffic/load targets before recording or
  replay features.
- **Configuration ownership.** Choose a human-authored workspace/simulation
  format, schema validation and migrations, asset-path rules, and provenance
  for imported DBC/ARXML/trace fixtures before owned configuration or imports.
- **Physical/automation safety.** Define the first physical-transmit policy:
  selected adapter/bus binding, session expiry, disarm behavior, rate limits,
  ID allowlists, automation separation, and audit record before hardware
  transmission or automation control.
- **Desktop stack:** keep Tauri/React provisional until a trace-rendering
  tracer bullet tests a representative capture load.
- **Interchange:** DBC/ASC semantic support profile, error behavior, fixture
  licence/provenance, and whether “round trip” means semantic or byte equality.
- **ESP32 bench:** exact board/controller, transceiver, pinout, power,
  termination, bitrate, gateway serial protocol, timestamp source, and HIL
  timing tolerances.
- **Automation/scripting:** local API transport/authentication, scoped
  capabilities, workspace trust, cancellation/time limits, and the role of
  Python relative to declarative panels.

## Risks to keep visible

- A virtual simulator can validate domain behavior but cannot prove physical
  arbitration, ACK, controller error counters, USB latency, or gateway buffers.
- Exact host timestamps are not a realistic HIL assertion. Hardware tests must
  normally check causal ordering and content with specified tolerances.
- Imported fixtures can carry licensing and confidentiality constraints.
- A busy trace UI must never be allowed to define recording completeness.

Each resolved item becomes a short ADR with its context, decision,
consequences, and revisit trigger.
