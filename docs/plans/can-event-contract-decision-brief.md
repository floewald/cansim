# CAN event contract: first decision brief

## Status

**Open for discussion; not an ADR and not code.** This is F1a, the first small
choice within the larger CAN frame/event contract. It decides how Cansim keeps
the raw CAN value separate from observing it or asking an adapter to send it.

## Bounded question

Should Cansim represent all CAN activity as one trace-shaped frame stream, or
should it preserve separate typed facts for a CAN frame, a send request, an
adapter outcome, an observation, and controller health?

This does **not** yet freeze the exact Rust fields, timestamp ordering rules,
recording durability guarantee, DBC profile, or physical-bus policy. Those
belong to later F1 subdecisions and F2–F5.

## Facts already decided

- The virtual workbench actively supports Classic CAN and CAN FD; the ESP32
  bench is a constrained Classic-CAN adapter.
- [ADR 0003](../adr/0003-protocol-family-boundary.md) keeps CAN semantic types
  separate from future LIN types and gives operational metadata to a shared
  event envelope rather than a generic frame.
- The motor fixture must produce one understandable trace entry per successful
  virtual transmission, without accidental receive/echo duplicates.
- A physical gateway can queue a transmit request, report a later controller
  result, lose link state, or observe traffic independently. None of those
  facts proves that a remote ECU processed the command.

## Viable shapes

| Option | Shape | Advantages | Risks / cost |
| --- | --- | --- | --- |
| A | One `CanFrame { direction, timestamp, … }` trace stream | Smallest API and easiest first table view. | Collapses send intent, queue admission, controller outcome, receive, and echo into one ambiguous fact; duplicates and replay behavior become hard to explain. |
| B | A frame-observation stream plus a separate command/audit store | Preserves the difference between wire observation and user intent. | Two streams need reliable correlation and recording rules; a UI may still accidentally collapse them. |
| C | One tagged session journal containing distinct typed CAN and audit events | Keeps a single ordered record while preserving every fact's meaning; compatible with virtual and physical adapters. | More event variants and explicit correlation IDs; trace UI needs a deliberate projection. |

## Provisional recommendation: option C

Use a tagged session journal whose items have F0's operational envelope
(session, typed endpoint, provenance, clock-domain metadata, source
sequence/capture-order metadata, and optional correlation/causation). Its
payloads remain separate types:

```text
Application / audit facts
  CanTransmitIntent
  PhysicalArmChanged

CAN adapter / simulator facts
  CanFrameObserved
  CanTxAccepted
  CanTxCompleted
  CanControllerStateChanged
  CanAdapterLifecycleChanged
  CanCaptureLoss
  CanAdapterDiagnostic
```

`CanFrame` itself is an immutable protocol value. It has no timestamp,
direction, sender identity, endpoint, or lifecycle state. A
`CanFrameObserved` event says **where and how it was captured**, never who
physically transmitted it. Virtual actors may be recorded as provenance; a
physical capture normally cannot identify the remote sender.

The trace view shows frame observations by default and may overlay request or
outcome rows on demand. It does not turn a send request or queue admission into
a falsely observed CAN frame.

For the virtual motor, the internal bus may model one successful logical
transmission and emit one bus-monitor observation for the trace. Delivery to
individual virtual ECUs stays internal and must not create duplicate trace
rows. A physical adapter exposes a local echo only when it truly reports one;
the later contract will define the exact echo/deduplication policy.

## Consequences if accepted

- A send has explicit stages: intent → policy/admission → queued/accepted →
  terminal outcome. `accepted` is not success; a lost result produces an
  explicit unknown outcome and never an automatic physical retry.
- Controller state (`error-active`, `error-passive`, `bus-off`, recovery) and
  adapter diagnostics/overflow are typed events, not fake CAN data frames.
- The canonical frame model can later represent Classic data, CAN FD data, and
  Classic remote frames without pretending CAN FD remote frames or raw
  wire-level error/overload frames are portable capture data.
- The ESP32 gateway can expose Classic-only capabilities and software-timestamp
  provenance honestly while the virtual CAN FD path remains fully modeled.
- F2 still decides exact clock values, tie-breaking, causality, and replay;
  F3 still decides durable recording/gap semantics; F5 still decides physical
  arming and audit authority.

## Follow-on questions after this choice

1. **Raw CAN value and validation:** typed standard/extended IDs; Classic and
   FD data forms; FD DLC/payload mapping; BRS/ESI; Classic remote frames; and
   explicit CAN XL exclusion.
2. **Observation and TX policy:** capture-point vocabulary, local echo versus
   confirmed transmit, correlation IDs, and the one-trace-row rule.
3. **Adapter/controller vocabulary:** normalized capabilities, modes, state,
   diagnostics, loss, and native-detail boundaries.

## Acceptance checks for the eventual F1 ADR

- A 16-byte CAN FD motor status is valid; the same payload as Classic CAN is
  rejected before adapter delivery.
- A Classic-only endpoint reports the FD rejection explicitly and produces no
  bus observation or motor-state mutation.
- One successful virtual command produces one trace observation; a rejected
  request produces audit/result evidence but no frame observation.
- An adapter queue admission cannot be displayed as a confirmed transmission.
- Controller state/diagnostics cannot be parsed as a normal CAN frame.
- The same virtual scenario produces the same ordered typed observations with
  passive UI/recording subscribers attached or absent.
