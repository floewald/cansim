# T3a: minimal DBC decode tracer bullet

## Outcome

An embedded Cansim-owned DBC profile decodes the existing virtual
`MotorCommand` Classic-CAN observations into raw-linked signal samples for the
workbench. It is not ARXML support or generic DBC compatibility.

## Locked profile

- One standard identifier (`0x100`), Classic CAN data, exact DLC three.
- Unsigned Intel/little-endian contiguous fields only (`@1+`), 1–64 bits,
  factor `1`, offset `0`, unit and optional `VAL_` enum labels.
- A complete match is standard format + numeric ID + Classic-data form + exact
  payload length. Extended `0x100` does not match; remote, FD, or wrong-DLC
  standard `0x100` are structural rejections.
- An out-of-range numeric value remains a decoded sample with a visible
  validation warning. It never becomes a valid motor command or changes the
  fixture. The motor ECU remains the command authority.
- Chart identity is definition revision + signal identity + source journal
  sequence. Trace selection may select all samples derived from its row.

## Evidence

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| The embedded profile parses and decodes known bytes. | Parser and pure decoder tests. | Unsupported syntax fails with a line/reason. | General DBC compatibility. |
| Definition decoding preserves raw evidence and full CAN identity. | Application projection test. | Extended ID / wrong form / wrong DLC stays raw. | ARXML and CAN FD definitions. |
| Value problems are visible without changing ECU behaviour. | Decode validation + existing motor codec tests. | `[02 03 65]` yields warnings, not a valid command. | General semantic validation policy. |
| Graph and trace share exact source provenance. | Projection/desktop DTO test. | A selection cannot address an unloaded point. | High-rate charts and persistence. |

## Non-goals

No local file picker, workspace persistence, generic DBC promise, ARXML,
Motorola/signed/multiplexed signals, scaling beyond `(1,0)`, CAN FD definitions,
hardware, recording or replay changes.
