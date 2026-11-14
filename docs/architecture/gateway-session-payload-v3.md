# Gateway wire3 session-control payloads

Status: pure C/Rust grammar inside [wire3 envelopes](gateway-packet-v3.md).
The grammar itself performs no I/O or admission. Shared
[host ownership](gateway-receive-owner-v3.md) and a
[portable firmware owner](gateway-receive-runtime-v3.md) compose it separately.
The [v2 identity and boundary rules](gateway-session-payload-v2.md) remain the
semantic reference; v3 packets are not passed through a v2 envelope/admission
path. Proposal, identity, capture-state and refusal values are shared types.
See the [slice plan](../plans/c5-fd-session-grammar.md).

## S1: operations, exact lengths and capabilities

Every operation requires a nonzero request ID. All integers are little endian;
no padding, trailing bytes or inferred defaults. Nonce is a nonzero 16-byte
correlation value, not authentication. Software-clock provenance is exactly zero.

| Operation | Ordered payload | Exact bytes |
| --- | --- | --- |
| Discover | Empty | 0 |
| DiscoveryReport | Boot, configuration, capture epoch (each u64), capture state u8, Capabilities | 34 |
| Start | Expected boot u64, predecessor epoch u64, nonce [16] | 32 |
| Ready | Original Start proposal, new epoch u64, configuration u64, next event sequence u64, device time µs u64, provenance u8, Capabilities | 74 |
| Stop | Boot u64, positive capture epoch u64, nonce [16] | 32 |
| Stopped | Stop identity, next sequence u64, device time µs u64, provenance u8, zero disposition byte | 50 |
| Refused | Operation u8, reason u8, context u8, optional proposal/identity | 3 or 35 |

Capabilities is the **same nine-byte record** as wire3 evidence: positive
nominal bitrate u32, modes u8 (1 Classic-only / 3 Classic+FD), data bitrate u32.
Classic-only requires zero data rate (absent); FD requires positive data rate.
Both C and Rust use one shared capability codec/validator for evidence, Report
and Ready. A valid reported profile need not match the selected target; the
owner must explicitly compare it. No readiness follows from this parse.

## S2: identity, epoch, state and refusal

States 0 Idle, 1 Starting, 2 Capturing, 3 Stopping, 4 Stopped, 5 Failed retain v2
rules: Idle requires epoch zero; Starting/Capturing/Stopping/Stopped require a
positive epoch; Failed can report either. Boot/configuration/sequence/time are
opaque unsigned values including zero; parsing does not advance or reset them.

Ready requires a checked `predecessor + 1` equal to its new epoch. Start with
predecessor MAX is valid so a runtime can refuse Exhausted; no Ready can wrap or
skip that boundary. Stop/Stopped require positive epoch and nonzero nonce.
Matching request IDs, identity, configuration, timing/order and capture state
belongs to the owners. A duplicate reply cannot itself reset a horizon.

Refused operations are only Discover, Start or Stop. Reasons 1 Malformed,
2 StaleIdentity, 3 Busy, 4 Capacity, 5 Unsupported and 6 Exhausted are exact.
Context 0 None is required for Discover; Start/Stop may omit context only for
Malformed/Unsupported. Context 1 Proposal is for Start only; context 2 Identity
is for Stop only. Included records obey their normal nonce/epoch rules.
A numeric request ID alone cannot establish correlation across host lifetimes.

## S3: receive-only Stopped

The last byte must be zero: **no v3-session TX work to summarize**. The public
v3 Stopped type exposes no terminal/unknown TX variants. Structurally valid v2
terminal/unknown summaries (tags 1/2) are rejected even if their IDs/outcomes are
valid. This does not mean the controller never transmitted, the CAN bus is
silent, an actuator stopped or a recording finalized. Local echo remains legal
receive evidence. Adding TX requires its own authority/runtime design.

## S4: verification and limits

The Rust session contract test consumes `hil/fixtures/gateway-session-payload-v3.hex`;
CTest compares that exact fixture with the current C producer. Tests cover all
operations, exact lengths, every truncation/trailing byte, zero request IDs,
mutable C output atomicity, epoch overflow, invalid capabilities, identity/state,
boundary provenance, refusal combinations and forbidden TX dispositions.
V1/v2 behavior and prior v3 evidence fixtures remain regression gates.

This foundation performs no physical I/O and changes no product/API capability.
[Pure receive admission](gateway-capture-admission-v3.md), portable ownership
and finite offline receipts now have separate software evidence. SDK binding,
continuous recording and shared desktop/MCP activation remain pending;
codec correctness does not establish live reliability or solve the old fault.
