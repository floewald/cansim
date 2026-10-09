# Gateway packet v1

This is the private, bounded USB-serial packet envelope for the first ESP32
Classic-CAN gateway. It sits at the adapter edge; it is neither Cansim's
canonical CAN event model nor an interchange format. A decoded packet has no
CAN side effect by itself. The later adapter/state-machine slice maps accepted
packet payloads to typed physical facts and applies the scoped transmit policy.

## Wire framing

1. Construct the decoded binary body below, excluding CRC.
2. Append CRC-32C (Castagnoli; reflected polynomial `0x82F63B78`, initial and
   final XOR `0xFFFFFFFF`) as a little-endian `u32`. The standard `"123456789"`
   check value is `0xE3069283`.
3. COBS-encode the complete body plus CRC.
4. Append exactly one `0x00` delimiter.

The v1 decoder accepts at most 128 decoded bytes, including header and CRC.
The header is 10 bytes and the CRC is 4 bytes, so a payload is at most 114
bytes. The encoded portion before its delimiter is at most 129 bytes. An empty
delimiter is ignored by the streaming decoder; a corrupt or oversize packet is
discarded through its next delimiter, after which decoding resumes.

| Offset | Bytes | Field | v1 rule |
| --- | ---: | --- | --- |
| 0 | 1 | major version | Must be `1`. |
| 1 | 1 | minor version | Must be `0`. |
| 2 | 1 | packet type | Must be one of the table below. |
| 3 | 1 | flags | Must be `0`; all v1 bits are reserved. |
| 4 | 4 | request ID | Little-endian `u32`; `0` is an unsolicited event. |
| 8 | 2 | payload length | Little-endian `u16`, exactly matching the bytes below. |
| 10 | 0–114 | payload | Opaque to this codec. |
| final | 4 | CRC-32C | Little-endian checksum of all preceding decoded bytes. |

| Type | Meaning at the envelope boundary |
| ---: | --- |
| `0x01` | Capability request |
| `0x02` | Capability report |
| `0x03` | Gateway event envelope |
| `0x10` | Transmit request envelope |
| `0x11` | Correlated transmit result envelope |

Unknown versions, types, nonzero flags, inconsistent lengths, malformed COBS,
CRC mismatch, and oversize input are packet errors. They cannot yield a typed
CAN observation, transmission request, or TX result. A future C firmware port
must implement this same wire behavior and run these vectors; it is not yet
implemented by this Rust-only slice.

## Golden vector 1: capability request with embedded zero

This vector checks little-endian fields, COBS insertion around zeros, CRC-32C,
and the delimiter. It is asserted by the Rust contract test and is intended as
the first shared C host-test vector.

```text
Envelope:
  version     = 1.0
  type        = 0x01 (CapabilityRequest)
  flags       = 0x00
  request ID  = 0x01020304
  payload     = AA 00 55

Decoded bytes before CRC:
  01 00 01 00 04 03 02 01 03 00 AA 00 55

CRC-32C (little-endian):
  37 83 FF 10

COBS-framed bytes (including delimiter):
  02 01 02 01 06 04 03 02 01 03 02 AA 06 55 37 83 FF 10 00
```

## Explicit non-claims

- No serial port, USB reconnect, ESP-IDF, or firmware is implemented here.
- No packet payload is yet decoded into `PhysicalGatewayEvent` or a CAN frame.
- No request is authorized, queued, or sent merely because its envelope is
  valid. H1.1b maps it through the session and `BenchLeaseV1` boundary.
- CRC-32C detects accidental corruption; it is not authentication or a safety
  authorization mechanism.
