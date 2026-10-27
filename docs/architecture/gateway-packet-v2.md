# Gateway packet v2 — envelope E1–E4

This private adapter-edge envelope implements only framing and packet integrity
for the [v2 capture-session target](gateway-session-v2.md). A decoded envelope
has an **opaque payload**, not validated session semantics, current scope,
capability, authority or CAN action. Legacy entrypoints still use v1.

## E1 — wire identity and layout

Use the [v1 framing algorithm](gateway-packet-v1.md#wire-framing): CRC-32C,
COBS and final zero delimiter. Bounds remain 128 decoded bytes including CRC,
129 encoded bytes before delimiter, 114 payload bytes. Integer fields are
little-endian. V2 APIs are selected explicitly; neither codec auto-detects the
other version and neither changes mode after a decode error.

| Offset | Bytes | V2 rule |
| --- | ---: | --- |
| 0 | 1 | Major exactly `2`. |
| 1 | 1 | Minor exactly `0`. |
| 2 | 1 | One known type below. |
| 3 | 1 | Flags exactly zero. |
| 4 | 4 | Request ID, opaque at this layer; operation grammar validates correlation. |
| 8 | 2 | Exact payload length. |
| 10 | 0–114 | Opaque payload; not a v1 payload with an inferred session. |
| final | 4 | CRC-32C of header and payload. |

| Type | Operation meaning; payload validation is separate |
| --- | --- |
| `0x01` / `0x02` | Passive Discover / DiscoveryReport. |
| `0x03` | Session-tagged gateway evidence. |
| `0x10` / `0x11` | Session-tagged guarded TX request / result. |
| `0x20` / `0x21` | Start / Ready. |
| `0x22` / `0x23` | Stop / Stopped. |
| `0x24` | Refused operation. |
| `0x30` / `0x31` | Optional Rust-experiment [first-fault query/report](gateway-first-fault-v2.md); read-only, no C runtime support. |

Type names reserve the vocabulary. The separate
[session-control payload codec](gateway-session-payload-v2.md) now validates
seven control operations. The separate [receive-evidence codec](gateway-evidence-payload-v2.md)
validates unsolicited CAN/capability/health/controller/loss bodies. The
[guarded TX codec](gateway-tx-payload-v2.md) validates scoped H2 requests and
results. These payload codecs do not accept each other's operations.
Recognizing `TxRequest` cannot authorize it; existing runtime parsers are not
wired to these v2 codecs.

## E2/E3 — rejection and stream recovery

Reject other versions, unknown types, reserved flags, inconsistent length,
damaged CRC, invalid COBS and oversized packets. Output objects appear only
after the whole envelope validates. C decode leaves its output unchanged on
failure; encode reports no successful length or output on refusal.

Streaming decoders retain at most 129 encoded bytes. Ignore empty delimiters;
after oversize, discard through its next delimiter, then resume. Reset clears
only an explicitly owned parser boundary; it is not an automatic fault-recovery
or authority operation. Error precedence on multiply-invalid bytes is not a
cross-language guarantee; tests isolate each invalid rule.

## E4 — limits and shared evidence

No I/O, timers, session state, current-fact mapping or TX side effects.
Allocation is bounded per packet/parser; returned batch size still depends on
the caller's supplied input size. This is not representative-load evidence.
The [shared vectors](../../hil/fixtures/gateway-envelope-v2.hex) are Cansim-owned
synthetic C output; both languages check exact bytes. They are not hardware
captures or valid lifecycle payload examples. See the
[verification plan](../plans/gateway-v2-envelope-codecs.md) for test mappings.
