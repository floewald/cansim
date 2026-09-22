# ADR 0004: Tagged session journal and immutable CAN frame values

## Context

Cansim needs to serve a virtual simulator, a trace, decoded signal views,
charts, recording/replay, panels, automation, and later physical adapters.
Those consumers need more information than an identifier and payload, but a
flat trace-shaped frame list would confuse materially different facts:

- an operator or panel requested a transmission;
- an adapter admitted or completed that request;
- a capture endpoint observed a CAN frame;
- a controller changed state, an adapter disconnected, or capture loss was
  detected.

The distinction matters for both truth and analysis. A motor `position` value
is a decoded interpretation of a status-frame observation. It is not a raw CAN
fact, and clicking a panel button does not prove that a motor moved.

## Decision

Use one append-only, tagged **session-level journal** for canonical Cansim
facts. It is not a universal CAN-shaped event model: it contains
protocol-specific typed CAN entries alongside shared application/audit and
lifecycle entries. A future LIN module keeps its own LIN entry types under the
same narrow session coordination boundary from ADR 0003.

Each item carries the operational envelope where applicable: session and typed
endpoint context, provenance, locally reported source/capture sequence,
clock-domain metadata, and optional correlation/causation references. F1b.2
defines the event timestamp/provenance field vocabulary and adapter capability
reporting. F2 defines timestamp values, clock semantics, equal-time ordering,
cross-clock correlation, and replay behavior; journal order does not claim
globally synchronized physical time.

The payload remains a typed CAN or application/audit fact. At minimum the
journal distinguishes these families:

```text
application / audit: transmit intent, physical-arm-state change
transmit lifecycle: admission/acceptance, terminal result or unknown result
CAN observation: raw frame observed at a named capture point
adapter/controller: state, lifecycle, loss evidence, diagnostic
```

`CanFrame` is an immutable raw CAN protocol value. It has no timestamp,
direction, sender identity, endpoint, provenance, or transmit lifecycle. A
typed observation says where and how an adapter or virtual bus captured the
frame. A physical observer normally cannot identify the remote transmitter;
virtual actors may provide simulated provenance.

Decoded signals, message names, latest-value monitors, charts, topology views,
and panels are derived projections. A derived signal sample retains enough
provenance to relate it to one or more source observations and, when available,
the fixture/database definition used for decoding. It never replaces the raw
observation as canonical evidence. F3/F4/F7 decide persistence, definition
fingerprints/revisions, retention, and re-decode guarantees.

For the first `motor-v1` virtual fixture, one successful logical bus
transmission emits one bus-monitor observation for the default trace. Internal
delivery to simulated ECUs is not duplicate trace evidence.

## Consequences

- The default trace may show frame observations only, while an expanded control
  or audit lane can show intent, admission/result, controller, lifecycle, and
  loss facts without presenting them as frames.
- A panel command and a later motor-status observation can be correlated but
  remain distinct facts. If a physical motor has no sensor/status feedback,
  Cansim cannot claim independently measured mechanical position.
- Signal charts and latest-value views can be fast caches/indexes over the
  journal. A slow UI must not alter simulation, capture, or recorder behavior.
- The raw-versus-derived boundary permits later re-decode and indexed analysis
  without rewriting observed bytes; F3/F4/F7 decide its exact persistence and
  provenance guarantees.
- An accepted queue entry, controller completion, ACK-related local fact, or
  local echo is not automatically a bus observation or proof that a remote ECU
  received or processed a command.
- This decision defines a logical journal, not a persistent file format,
  durability promise, lossless-capture claim, or global hardware timebase.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| One trace-shaped `CanFrame` stream | Small for a table, but collapses intent, queue state, controller result, observation, and errors into ambiguous rows. |
| Separate frame and audit stores | Preserves meaning, but makes causal correlation, ordering, recording, and UI projections unnecessarily split. |
| Tagged session journal | Chosen: a single queryable history retains typed meaning while allowing focused views. |

## Explicitly deferred

- **F1b.1:** [v1 frame forms and their semantic validation](0005-v1-can-frame-forms-and-extension-seam.md).
- **F1b.2:** exact Rust representation within those forms; capture-point and
  direction vocabulary; event timestamp/provenance fields; echo/deduplication;
  TX-result strength; adapter capability fields.
- **F2:** virtual timestamp values, causality/tie-breaking, clock correlation,
  and analysis replay versus deterministic virtual re-run semantics.
- **F3:** persistent recording format, chunk/index layout, durability,
  backpressure, gaps, disk errors, retention, and finalization.
- **F5:** physical arming authority, target selection, rate limits, retries,
  audit scope, and automation permissions.
- **UI tracer work:** window layout, pagination, update cadence, chart
  downsampling, and signal selection interaction.

## Validation

- A 16-byte CAN-FD motor status is a valid raw frame observation; the same
  payload cannot be sent through a Classic-only endpoint.
- A rejected transmission produces intent/result evidence but no frame
  observation or motor-state mutation.
- One successful virtual command produces one default bus-monitor trace row;
  internal ECU delivery produces no duplicate row.
- An in-memory chart point or latest decoded position can navigate to its
  source raw observation. Persistent decoder-definition provenance is a
  later F3/F4/F7 validation concern.
- Passive UI/recording subscribers cannot change the same virtual scenario's
  ordered journal facts.
- Hardware-originated values expose their adapter/timestamp provenance and do
  not masquerade as virtual-time facts.

## Revisit trigger

Revisit if F1b.2/F2 validation shows the journal cannot express a real adapter's
honest capture/TX lifecycle, or if F3 evidence shows it cannot support the
required recording/query performance without violating the raw-versus-derived
boundary.
