# H1.2a physical session tracer

**Status:** Proposed deep-lane implementation plan. This follows the guarded
H1.1d firmware foundation but deliberately uses only the deterministic
`FakeGateway` in automated tests.

## Outcome

Add one bounded, application-owned, **read-only physical-history session**.
It ingests already typed `PhysicalGatewayEvent` values and returns immutable,
source-aware pages plus a `motor-target-v1` target/actual projection. This is
the truthful data contract needed to design the fixed Motor Bench trace,
health indicators, and chart in H1.3.

The initial source descriptor must say `FakeGatewayTest`; it must be impossible
for a result created from that source to be rendered or stored as hardware/HIL
evidence.

## Why this is separate from virtual recording

The existing virtual journal and local private recorder use `VirtualInstant`,
virtual capture profiles, and pre-admission/backpressure that can pause a
controllable simulated source. A physical gateway cannot be paused before an
already-observed bus event. Its facts also include gateway stream sequence,
device timestamp provenance, host receipt time, controller/health/loss facts,
and host-only faults that do not map to the virtual fact schema.

H1.2a therefore adds a narrow physical counterpart; it does not widen a
virtual type until a later explicit common recording decision proves that
sharing is truthful.

## Scope

Included:

- A typed physical source descriptor and application-local append sequence.
- Exactly one selected adapter/channel per session; foreign scoped gateway facts
  are rejected before history or projections mutate.
- Bounded, append-only history of `PhysicalGatewayEvent` values.
- Opaque, session-scoped, bounded read-only page cursors.
- Preservation of all raw gateway/host metadata and event variants.
- Fixture-specific `motor-target-v1` decoding as an optional projection over
  exact observed Classic-CAN frames only.
- A visible discontinuity/current-value reset when loss, disconnect, reboot,
  configuration change, or retained-history exhaustion breaks continuity.
- Deterministic application contract tests that use `FakeGateway` only.

Not included:

- USB/serial I/O, ESP32 firmware protocol, adapter discovery, or hardware.
- Arming, granting, sending, controller queues, rate enforcement, or audit.
- Durable physical recording/reopen, replay, time synchronization, or a
  performance/losslessness claim.
- A generic observer/event framework, arbitrary definitions, or desktop UI.

## Architecture

```text
test FakeGateway packet stream
           ↓ (existing physical adapter boundary)
typed PhysicalGatewayEvent
           ↓
application PhysicalSessionInspection
  ├── bounded immutable physical history
  └── motor-v1 trace/chart projection
           ↓
future H1.3 presentation adapter
```

The physical crate owns physical fact/source values; application owns a
selected session, page cursors, bounded presentation-neutral projections, and
fixture decoding. Chart samples retain raw-event references and their explicit
time provenance. A display may use host receipt time only as a labelled host
axis, or device time only within one boot segment; it never silently mixes
those clocks or joins a reboot whose device clock restarts. A UI can render
pages but cannot mutate capture or create physical transmit authority.
Dependency direction remains
`UI → application → physical/domain contracts → adapters`.

## Acceptance evidence

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Raw facts retain their original evidence. | Fragmented/concatenated fake packets yield identical typed facts in application append order. | A host fault before handshake remains host-only with no invented device time/sequence. | USB parsing and hardware capture. |
| Physical provenance stays visible. | Pages retain scope, boot/configuration, gateway sequence, device timestamp provenance, and host receipt time. | A fake source is visibly `FakeGatewayTest`, never hardware. | Clock synchronization or wire-time fidelity. |
| Discontinuities cannot become a smooth chart. | Loss/disconnect/reboot/configuration change clears the motor current-value continuity state and starts a new chart segment. | A reboot with device time returning to zero cannot join the old device-time segment. | Controller-derived continuity policy on real adapters. |
| One physical session has one selected source. | A page and its chart samples remain scoped to one adapter/channel, with their raw event references and labelled host/device time. | A foreign-channel status is rejected before append or projection. | Multi-channel correlation. |
| Decoding is a projection, not a rewrite. | An exact standard Classic status decodes while raw fact remains available. | Extended same-number ID, wrong form/DLC, or reserved-byte error is raw ignored/rejected evidence. | DBC/ARXML decoding. |
| Bounds are explicit and safe. | At fixed capacity, history preserves its accepted prefix, exposes truncation, and immediately clears current values; it neither overwrites rows nor pauses a source. | A later status or disconnect after exhaustion cannot update a frozen current value; cursor from another session is rejected. | Sustained capture performance/backpressure policy. |
| Inspection has no physical side effect. | Ingest/page/decode APIs expose no send/arm/serial capability. | Attempting to construct a hardware-labeled source from fake-only setup is rejected. | Real gateway command policy. |

## Follow-on sequence

1. **H1.2a (this plan):** source-aware in-memory inspection and motor
   projection over fake packets.
2. **H1.2b:** a separately discriminated private physical history artifact,
   with corrupt-prefix/read-only tests. It must retain all typed facts without
   relabelling their timestamps as virtual time.
3. **H1.3:** design and implement the fixed Motor Bench UI against H1.2a/b
   projections.
4. **H1.4:** one guarded Cansim-to-gateway serial/device bridge: capability
   handshake, event ingress, deliberately scoped arm/grant/audit command path,
   and no arbitrary raw send. This requires a separate device-payload contract
   and firmware change; H1.1d contains no serial parser or TWAI TX function.
5. **H2:** opt-in hardware execution only after those pieces are reviewed and
   the HIL run record/preflight is complete.

## Verification

- New focused application/physical contract tests for every acceptance row.
- `cargo fmt --check`, focused crate tests, and `cargo xtask check`.
- One targeted adversarial review of the completed diff: provenance/continuity
  truth and preservation of the UI → application → domain/adapter boundary.
- `git diff --check` before commit.
