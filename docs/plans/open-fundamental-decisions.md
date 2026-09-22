# Open fundamental decisions

This project is intentionally not ready for a desktop application scaffold.
The first section below needs an explicit discussion and a short decision
record before the first virtual core tracer bullet; the later section identifies
decisions that gate their corresponding feature. The point is to reduce
expensive corrections later—not to turn planning into an attempt to predict
every future feature.

## Resolved foundation

- **Protocol-family boundary:** [ADR 0003](../adr/0003-protocol-family-boundary.md)
  separates shared session/recording/clock coordination from typed CAN and
  future LIN semantics. It does not commit Cansim to implementing LIN yet.
- **Rust-core toolchain and local validation (F6a):**
  [ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md)
  selects pinned Rust, Cargo workspace/commands, deterministic tests, and
  offline docs checks. F6b remains a later UI/Node, coverage, desktop-test,
  and hardware/CI decision; it does not block the core-only virtual tracer.

## Must resolve before the first virtual core tracer bullet

1. **CAN observation and adapter vocabulary (F1b.2).** F1a selected the
   [tagged session journal](../adr/0004-tagged-can-session-journal.md), and
   F1b.1 selected [Classic data, Classic remote, and CAN FD data as the closed
   v1 frame forms](../adr/0005-v1-can-frame-forms-and-extension-seam.md).
   Within that boundary, decide exact observation/lifecycle field
   representation and validation,
   capture/direction and TX-echo vocabulary, event timestamp/provenance fields,
   adapter capabilities/results, and lifecycle fields. F2 then defines their
   clock and ordering semantics.
2. **Time and replay.** Define clock origins, virtual-clock behavior, ordering
   for equal timestamps, causality, replay modes, seed policy, and the
   difference between exact virtual time and real hardware time.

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
