# Gateway receive wire 3.0

Status: portable C and Rust codecs with a separate software-only
[finite host owner/serial/archive](gateway-receive-owner-v3.md). No deployed
product wire3 firmware or desktop/MCP activation. See the [slice plan](../plans/c5-fd-wire-v3.md).
The private C5 bench ASCII exchange remains a separate reference protocol.

## E1: explicit envelope selection and bounds

Version 3.0 is explicitly selected. No auto-detection, fallback or successful
parse can establish capabilities, readiness, current-session identity or TX
permission. Wire v1/v2 remain unchanged (128 decoded / 129 encoded bytes).
The earlier `gateway_raw_restart_v3` is a diagnostic payload schema carried by
wire v2, not this envelope version.

| Field | Bytes | Encoding |
| --- | --- | --- |
| Major, minor | 2 | `03 00` |
| Operation | 1 | Table below |
| Flags | 1 | Exactly zero |
| Request ID | 4 | Unsigned little endian |
| Payload length | 2 | Unsigned little endian, exact following payload length |
| Payload | 0–242 | Opaque until selected grammar validates it |
| CRC32C | 4 | Little endian, same polynomial/initialization as wire v2 |

COBS encodes the complete envelope including checksum; a zero byte terminates
it. Bounds are **256 decoded, 258 encoded before delimiter, 259 framed bytes**.
The extra COBS byte covers runs of 254 nonzero bytes. A stream exceeding its
encoded bound produces one error and discards through the next delimiter;
empty delimiters are ignored. Fragmentation never resets the parser. Explicit
parser reset discards pending input, but does not reset a session or fault.

Recognized tags: `01 Discover`, `02 DiscoveryReport`, `03 Evidence`, `20 Start`,
`21 Ready`, `22 Stop`, `23 Stopped`, `24 Refused`. These are vocabulary only;
Evidence and [session control](gateway-session-payload-v3.md) have separate exact
grammars. Envelope recognition alone admits neither. **No TX tags or grammar**.
Unknown tags, versions, reserved bits, invalid lengths/CRC/COBS are rejected.
C encoders/decoders publish output bytes/object/length only after all checks.

## E2: unsolicited receive evidence

Evidence requires operation `03` and request ID zero. Its first 57 bytes are
exactly the [v2 metadata record](gateway-evidence-payload-v2.md): boot, nonzero
capture epoch, nonzero 16-byte nonce, configuration, stream sequence, device
microseconds and provenance zero (software observation time). Metadata types
and bounded readers are shared; the Classic-only v2 body validator is not used.
No host timestamp or endpoint is inferred. An owner must later admit identity,
Ready ordering, sequence and configuration before publishing current facts.

The next byte selects the body. Exact length is required: neither truncation
nor trailing bytes are accepted.

### E3: frame (tag 1)

After the tag: capture point (1 byte: 0 bus / 1 adapter-local TX echo), frame
flags (1 byte), identifier (4-byte little endian), DLC (1 byte), data bytes.
Local echo is evidence, never a transmit request/result or ECU acknowledgment.
Virtual capture points are not legal in this physical wire grammar.

Flags: bit 0 extended ID, bit 1 RTR, bit 2 FD, bit 3 BRS, bit 4 ESI
(error-passive when set). Bits 5–7 must be zero. FD forbids RTR; Classic forbids
BRS/ESI. Standard IDs are at most `0x7ff`, extended at most `0x1fffffff`.

Classic DLC is 0–8; remote frames contain no data despite their requested DLC.
FD DLC 0–15 maps to lengths `0,1,2,3,4,5,6,7,8,12,16,20,24,32,48,64`.
No padding or arbitrary-length FD payload is inferred. BRS and ESI are preserved
independently, including false. A full FD payload consumes **129 payload bytes**
(57 metadata + 8 frame header + 64 data), which does not fit wire v2.

### E4: capabilities (tag 2)

After the tag: nominal rate (u32 LE), supported modes (u8), data rate (u32 LE).
Modes 1 means Classic-only and requires data rate zero (absent); modes 3 means
Classic+FD and requires positive data rate. Nominal rate must be positive.
All other mode combinations are rejected, consistent with the domain's rule
that FD support includes Classic. The rates describe the reported configuration,
not hardware maximum ratings. No arbitrary upper bound or faster-than-nominal
relationship is inferred. This report is evidence, not negotiation or readiness.

### E5: unchanged health/controller/loss bodies

Tags 3 (health), 5 (controller state), 6 (loss) retain the exact v2 grammar and
meaning. Health is not a state-machine transition; controller state is not
actuator state. Unknown loss is not zero; exact loss must be positive. Wire
loss describes source/controller omissions, not host storage or UI omissions.

## Verification and limits

`gateway_packet_v3_contract` exercises bounds, fragmentation, corruption,
truncation, recovery and legacy rejection. Unit tests exercise COBS long runs
and CRC-valid reserved headers. `gateway_evidence_payload_v3_contract` checks
FD lengths/flags, identifier/identity/provenance near misses and the actual C
producer fixture `hil/fixtures/gateway-receive-v3.hex`.

The portable C target `h1_gateway_v3_tests` checks mutable input, unchanged
outputs on failure, framing and the payload grammar; its CTest consistency
check compares current producer output with the exact Rust-consumed fixture.
These are synthetic offline composition tests, not serial timing, controller
behavior, physical reliability, lossless sustained throughput or HIL proof.

Both future desktop and AI/API consumers must use the shared application
session owner; neither gets a private serial path from this codec foundation.
