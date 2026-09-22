# CAN frame forms: decision brief

## Status

**Decided as [ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md)
and implemented in the Rust core.** This is the beginner-friendly explanation
of the first part of F1b. It does not decide capture/echo semantics, timestamps,
replay, recording, or physical transmit safety.

## Bounded question

Which CAN frame forms can the first canonical, application-usable Cansim value
represent? The choice determines what a virtual ECU, trace decoder, and future
adapter may treat as normal CAN traffic.

It does **not** decide how faithfully Cansim simulates individual bits,
arbitration, ACK, controller errors, or electrical faults.

## The relevant forms

| Form | Meaning | Application payload | Cansim v1 treatment |
| --- | --- | --- | --- |
| Classic CAN data | Normal Classic CAN traffic. | 0…8 bytes | Supported. |
| Classic CAN remote | A legacy request asking another node to send data. | No payload; it declares a requested DLC 0…8. | Supported as a distinct request; no automatic response. |
| CAN FD data | CAN FD traffic with a legal larger payload and FD flags. | 0…64 bytes, but only legal FD length/DLC combinations. | Supported. |
| Error / overload | Wire/controller behavior rather than normal application traffic. | Not application data. | Typed controller/diagnostic facts only when an adapter genuinely reports them. |
| CAN XL | A newer, separate CAN generation. | Up to 2048 bytes. | Explicitly unsupported for now. |

Both Classic data/remote and CAN FD data can use an 11-bit standard or 29-bit
extended identifier. CAN FD has no remote-frame form.

## Options considered

| Option | What it includes | Advantages | Cost / risk |
| --- | --- | --- | --- |
| A | Data frames only | Smallest first model. | A later Classic remote requirement changes the core contract. |
| **B** | Classic data, Classic remote, and CAN FD data | Covers the normal application-facing CAN forms; invalid combinations remain clear. | Requires a small amount of remote-frame validation and capability reporting. |
| C | A broad raw-wire model, including more controller/wire artifacts and perhaps CAN XL | Gives a larger possible future surface. | Makes premature promises about portable capture/simulation and creates a much harder model to test honestly. |

## Decision: B, with a small C-shaped boundary

The v1 frame model is closed: `ClassicData`, `ClassicRemote`, and `FdData`.
It has no generic `Other` form.

We do retain one narrow route for a genuine future need:

```text
adapter sees a fact
  ├── one of the three supported forms → normal CAN observation
  ├── controller/status fact           → typed controller or diagnostic event
  └── something outside v1             → explicit, namespaced adapter evidence
                                          awaiting a future acceptance slice
```

That last path is not normal traffic. It is not auto-decoded, simulated,
displayed as a normal CAN frame, or retransmitted. It simply means we can keep
an adapter honest without silently pretending Cansim supports a new form.

## Why this is a good first boundary

- It gives the virtual CAN FD workbench a real FD model now.
- It lets an old Classic-only ESP32 adapter reject FD plainly instead of
  truncating it or changing its meaning.
- It preserves Classic remote frames without implying that every ECU or adapter
  supports their response behavior.
- It avoids making raw electrical/controller behavior part of an application
  API before we can test it with a capable physical interface.
- If later work genuinely needs CAN XL or richer error evidence, the addition
  becomes a visible, tested contract rather than a surprise hidden in a generic
  bytes field.

## What comes next

The next small decision is **F1b.2: observation and adapter vocabulary**:

1. What a capture point and direction mean.
2. The difference between local echo, controller completion, and a bus
   observation.
3. Which timestamp/provenance fields every event has versus reports only when
   available.
4. How endpoints declare supported forms, modes, and honest rejection results.

After that, F2 can decide deterministic virtual time and replay ordering.

## Further reading

- [CAN fundamentals](../learning/can-fundamentals.md)
- [Tagged session journal](can-event-contract-decision-brief.md)
- [ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md)
