# Gateway v2 session-control payloads — P1–P5

Pure grammar inside the [2.0 envelope](gateway-packet-v2.md), not the
[session state machine](gateway-session-v2.md). All operations below require a
nonzero envelope request ID. Matching an outstanding request, selecting the
target/profile, fencing queues, preserving audit and permitting control remain
owner/runtime responsibilities. Decoding does not make a peer ready.

## P1 — exact layout

All integers are little-endian. Records below are concatenated without padding;
no trailing bytes are accepted. Nonce is exactly 16 opaque bytes, not an integer
or authentication token, and must contain at least one nonzero byte.

| Record | Ordered fields / byte length |
| --- | --- |
| Proposal | expected boot `u64`, predecessor capture epoch `u64`, nonce `[16]` / 32 |
| Identity | boot `u64`, positive capture epoch `u64`, nonce `[16]` / 32 |
| Capabilities | positive nominal bitrate `u32`, flags `u8` exactly `1` (Classic only) / 5 |
| Boundary | device monotonic time µs `u64`, provenance `u8` exactly `0` (software clock, not CAN-wire timing) / 9 |

Boot/configuration are opaque `u64` values, including zero. Capabilities report
a configuration, not its suitability: 500000 bit/s remains the actual bench
profile; an owner must compare the reported bitrate with the selected intent.
FD/other flag combinations require later explicit grammar support. No silent
hardware timestamp, FD capability or new physical profile is inferred here.

| Type | Payload in order / exact length |
| --- | --- |
| Discover `0x01` | empty / 0 |
| DiscoveryReport `0x02` | boot `u64`, configuration `u64`, capture epoch `u64`, state `u8`, Capabilities / 30 |
| Start `0x20` | Proposal / 32 |
| Ready `0x21` | original Proposal, new capture epoch `u64`, configuration `u64`, first possible event sequence `u64`, Boundary, Capabilities / 70 |
| Stop `0x22` | Identity / 32 |
| Stopped `0x23` | Identity, next event sequence after drain `u64`, Boundary, disposition below / 50, 59 or 58 |
| Refused `0x24` | refused operation `u8`, reason `u8`, context tag `u8`, optional record below / 3 or 35 |

Evidence and TX packet types remain unsupported by this payload codec. Do not
reinterpret their bytes as a session operation. Existing opaque envelope
vectors remain intentionally invalid session-message examples.

## P2 — epochs, state and bounds

Discovery states: `0` Idle, `1` Starting, `2` Capturing, `3` Stopping,
`4` Stopped, `5` Failed. Idle requires epoch zero; Starting/Capturing/Stopping/
Stopped require positive epoch. Failed may report either, preserving a failed
first attempt without fabricating a session.

Ready's new epoch must equal Proposal.predecessor + 1 using checked arithmetic.
Start with predecessor `u64::MAX` is representable so a runtime can explicitly
refuse it as Exhausted; it can never form a valid Ready. A stream-sequence floor
may be zero or any `u64`; parsing does not consume a position or wrap counters.
The runtime must still reserve available sequence/capacity before acceptance.

## P3 — Stopped disposition

- Tag `0`: no earlier controller TX to summarize; no extra bytes.
- Tag `1`: terminal result already reported in the evidence lane, followed by
  nonzero TX ID `u64` and outcome byte: `0` controller success, `1` arbitration
  lost, `2` no acknowledgement, `3` bus-off, `4` controller error.
- Tag `2`: uncertain TX, followed by nonzero TX ID `u64`. It does not prove
  canceled/completed controller work or permit replacement/Arm. The runtime
  retains outstanding identity and the quarantine from the session contract.

This summary does not replace prior acceptance/result/audit facts. No outcome
proves ECU effect or actuator stop. Unknown tags/outcomes, zero referenced TX
IDs, missing fields or trailing padding are rejected, never mapped to success.

## P4 — Refused correlation

Refused operations are only Discover `0x01`, Start `0x20`, Stop `0x22`.
Reasons: `1` Malformed, `2` StaleIdentity, `3` Busy, `4` Capacity,
`5` Unsupported, `6` Exhausted. Context tags:

- `0`: none, no record. Required for Discover. For Start/Stop permitted only
  with Malformed/Unsupported when a trustworthy identity was not parseable.
- `1`: Proposal; permitted only for refused Start.
- `2`: Identity; permitted only for refused Stop.

This avoids inventing a nonce/session when refusing malformed bytes. Identified
contexts still obey their normal grammar. Changed request IDs/nonces remain
distinct data; this codec does not deduplicate them or clear pending requests.
A no-context refusal cannot prove an attempt identity from a reused numeric
request ID alone. The owner must retain that uncertainty rather than invent
correlation across host lifetimes or derive readiness/authority from it.

## P5 — evidence and limits

Encode and decode validate the same rules. C stages output and leaves caller
objects unchanged on failure; Rust returns no message/packet on failure.
Largest control payload is 70 bytes within the existing 114-byte bound. No
unbounded text, I/O, retry, timer, queue, state transition or CAN action.

Shared C-produced synthetic vectors and negative tests are described in the
[slice plan](../plans/gateway-v2-session-payloads.md). Static grammar validity
is not lifecycle/HIL acceptance, build identity, source completeness or durable
recording. A matching Ready and truthful Stopped still need the real owner.
