# Open fundamental decisions

This project is intentionally not ready for an application scaffold. The items
below need an explicit discussion and a short decision record before the first
core tracer bullet. The point is to reduce expensive corrections later—not to
turn planning into an attempt to predict every future feature.

## Resolved foundation

- **Protocol-family boundary:** [ADR 0003](../adr/0003-protocol-family-boundary.md)
  separates shared session/recording/clock coordination from typed CAN and
  future LIN semantics. It does not commit Cansim to implementing LIN yet.

## Must resolve before the first core tracer bullet

1. **CAN frame/event vocabulary.** Within ADR 0003's boundary, decide the v1
   model for Classic CAN and CAN FD: identifier forms, data/remote/error
   events, direction/TX echo, timestamp representation, and adapter lifecycle.
   Start with the [first event-shape decision brief](can-event-contract-decision-brief.md).
2. **Time and replay.** Define clock origins, virtual-clock behavior, ordering
   for equal timestamps, causality, replay modes, seed policy, and the
   difference between exact virtual time and real hardware time.
3. **Recording truth.** Define what “lossless” guarantees, how overload and
   disk failure are represented, bounded-memory behavior, file finalization,
   provenance, and initial measurable traffic/load targets.
4. **Safety boundary.** Define the first physical-transmit policy: selected
   adapter/bus binding, session expiry, disarm behavior, rate limits, ID
   allowlists, automation separation, and audit record.
5. **Configuration ownership.** Choose a human-authored workspace/simulation
   format, schema validation and migrations, asset-path rules, and provenance
   for imported DBC/ARXML/trace fixtures.

## Must resolve before the corresponding feature

- **Desktop stack:** keep Tauri/React provisional until a trace-rendering
  tracer bullet tests a representative capture load.
- **CI and tools:** supported OSs, pinned Rust/Node/package-manager versions,
  canonical `just` commands, required gates, artifact retention, and flaky-HIL
  quarantine policy.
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
