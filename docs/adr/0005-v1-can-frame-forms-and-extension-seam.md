# ADR 0005: V1 CAN frame forms and controlled extension seam

## Context

[ADR 0002](0002-classic-can-and-can-fd-virtual-scope.md) commits the virtual
workbench to active Classic CAN and CAN FD support. [ADR 0004](0004-tagged-can-session-journal.md)
keeps a raw CAN frame distinct from its observation, transmit lifecycle, and
controller facts. We now need to decide which *application-usable frame forms*
that raw value represents in v1.

There are two bad extremes:

- A data-only value would make a later Classic remote-frame requirement alter
  the core contract.
- A broad, supposedly wire-faithful value today would mix data traffic with
  error/overload behavior that many controllers do not expose portably. It
  would also commit us to CAN XL before a target, adapter, or acceptance test
  exists.

## Decision

Cansim v1 has a closed set of canonical, application-usable CAN frame forms:

```text
CanFrameV1
  = ClassicData(identifier, payload 0…8 bytes)
  | ClassicRemote(identifier, requested DLC 0…8, no payload)
  | FdData(identifier, legal FD payload/DLC, BRS, ESI)
```

Every form accepts a typed 11-bit standard or 29-bit extended identifier.
`FdData` accepts only legal CAN-FD DLC/payload combinations: 0…8, 12, 16, 20,
24, 32, 48, or 64 bytes. The exact Rust names and validation API are
implementation work, but invalid combinations must not become valid merely
because they fit in a generic byte container.

`ClassicRemote` is a request with a declared DLC and **no data payload**. It
does not automatically generate a response: a virtual ECU or a real target
must explicitly decide whether and how to respond. CAN FD remote frames are
not valid.

Error and overload frames are not `CanFrameV1` values. A controller or adapter
may expose an honestly reported state change, counter, loss fact, or diagnostic
through the typed journal, but Cansim does not claim portable raw capture,
simulation, decoding, or transmission of those wire behaviors. CAN XL is
explicitly unsupported, not an `Other` variant.

### Small extension seam for a future broad wire model

We preserve only this small architectural path toward the former broad option:

```text
adapter ingress
  ├── supported v1 frame form       → typed CanFrameV1 observation
  ├── normalized controller fact    → typed controller/diagnostic journal fact
  └── unsupported native artifact   → namespaced, versioned, capability-gated
                                      adapter evidence
                                      (not a normal CAN frame)
```

This is a boundary rule, not a generic type or a plugin mechanism introduced
now. There is no `Other`, raw-byte catch-all, or protocol-neutral escape hatch
in `CanFrameV1`.

If a future adapter reports an artifact outside this model, it may preserve
opaque, namespaced evidence at its ingress only when the capability explicitly
states that fact. That evidence must not automatically be decoded, simulated,
shown as an ordinary CAN frame, or transmitted. Supporting it semantically
requires a later named acceptance slice, typed model addition, fixtures, and
capability tests. F3 will decide whether and how adapter-native evidence is
persisted.

## Consequences

- The virtual motor tracer can exercise the normal data forms without being
  coupled to remote-frame response semantics or wire/controller fidelity.
- A Classic-only endpoint can advertise and enforce its supported forms; it
  rejects FD data explicitly, with no down-conversion or false observation.
- Different hardware adapters may honestly differ in remote-frame, diagnostic,
  and native-capture support. F1b.2 will define the exact capability and
  result vocabulary.
- The next model does not need to predict CAN XL, error-frame capture, or a
  generic extension framework. A future addition stays visible as a contract
  change rather than silently entering the v1 path.
- This does not claim bit-level arbitration, collision, remote/data DLC
  conflict, ACK/retry, error-counter, or overload fidelity. Those are later
  bus-aware/controller/HIL concerns.

## Alternatives considered

| Alternative | Why not chosen |
| --- | --- |
| Data forms only | Smallest type, but a Classic remote-frame workflow would change the canonical model. |
| **Classic data + Classic remote + FD data** | Chosen. Covers the useful application forms while retaining clear validation rules. |
| Broad raw-wire model now | Would make portable promises about controller/wire artifacts and CAN XL before there is a target or testable contract. |
| Generic `Other` / raw-byte fallback | Hides unsupported semantics inside normal frame handling and makes decoding/simulation safety ambiguous. |

## Validation

- Standard and extended Classic data frames with 0…8 bytes are valid.
- A Classic remote frame has a requested DLC 0…8 and cannot carry a payload;
  receiving it does not itself create a response frame.
- CAN FD data accepts only legal DLC/payload lengths and its FD-specific flags;
  an FD remote request is rejected by construction.
- A Classic-only endpoint rejects FD data before adapter delivery and produces
  no bus observation or virtual ECU mutation.
- A captured controller/adapter diagnostic cannot be decoded, displayed, or
  transmitted as a normal `CanFrameV1`.
- An adapter-native artifact outside this scope stays explicit evidence until a
  future acceptance contract gives it typed meaning.

## Explicitly deferred

- **F1b.2:** capture point, direction, local echo versus confirmed transmit,
  correlation, timestamp/provenance field vocabulary, adapter modes, and
  detailed capability/result fields.
- **F2:** virtual-clock values, equal-time ordering, causality, and replay.
- **F3:** durable recording, loss guarantees, and persistence of any native
  adapter evidence.
- CAN XL, error/overload wire modeling, and controller/arbitration fidelity.

## Revisit trigger

Revisit when a required adapter, interchange artifact, or real workflow needs
a form outside `CanFrameV1` and can supply a concrete acceptance contract and
test fixture; or when a broad model is necessary to meet a measured product
need without presenting unsupported behavior as ordinary CAN traffic.
