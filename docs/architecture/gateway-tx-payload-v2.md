# Gateway v2 guarded TX payloads — T1–T5

Pure grammar inside the [v2 envelope](gateway-packet-v2.md), not a grant,
controller enqueue or [live session](gateway-session-v2.md). Keeps the existing
[H2 tracer](../plans/h2-motor-target-tx-tracer.md): Arm, one enabled
[motor-target-v1](../fixtures/motor-target-v1.md) target, Disarm. No raw CAN ID,
arbitrary payload, generic transmitter, authentication or automatic retry.

## T1 — scope and requests

All integers are little-endian. No padding/trailing bytes. TX request `0x10`
and result `0x11` require nonzero envelope request ID. Replies echo that ID;
the owner still matches the complete pending context, not numeric ID alone.
Scope is Identity (boot `u64`, positive capture epoch `u64`, nonzero nonce `[16]`)
plus configuration `u64`: 40 bytes. Boot/configuration are opaque, including zero.
Nonce and grant tokens are correlation, not authentication. Grant `[16]` must
have at least one nonzero byte. An encoded valid request never grants authority.

Requests begin with Scope, then operation:

| Operation | Remaining fields / total payload bytes |
| --- | --- |
| `1` Arm | none / 41 |
| `2` MoveTo | grant `[16]`, target ticks `u16` 0–1000, enabled `u8` exactly `1` / 60 |
| `3` Disarm | grant `[16]` / 57 |

Only the fixed standard Classic data `0x100` / DLC3 enabled target is intended;
the codec builds no CAN frame and invokes no policy/controller. Lease duration,
selected adapter/channel/500-kbit profile, audit, one-use/rate/expiry guards,
fault latch and final enqueue check stay owned by the runtime/application.

## T2 — results are ordered evidence

Results begin with the same 57-byte metadata record as
[receive evidence R1](gateway-evidence-payload-v2.md#r1--identity-and-exact-layout):
identity, configuration, per-boot sequence, software observation time µs and
provenance exactly zero. This describes the **evidence lane**, not necessarily
the rejected request. All result kinds consume that one sequence in the opt-in
[guarded runtime tracer](../plans/gateway-v2-tx-fences.md). The codec only
preserves its value, including MAX; no counters advance in this grammar layer.

| Result tag | Remaining fields / total payload bytes |
| --- | --- |
| `1` Grant | grant `[16]`, expiry device µs `u64` strictly after metadata time / 82 |
| `2` Accepted | positive TX ID `u64` / 66 |
| `3` Terminal | positive TX ID `u64`, known outcome `u8` 0–4 / 67 |
| `4` Disarmed | revoked grant `[16]` / 74 |
| `5` Rejected | reason `u8`, request-context tag `u8`, optional context below / 60 or 101 |
| `6` Unknown | positive TX ID `u64` / 66 |

Known terminal outcomes match session-control P3: controller success,
arbitration lost, no acknowledgement, bus-off, controller error. Outcome `5`
is not a known terminal: Unknown is its own result and retains uncertainty.
Accepted means controller admission, not host dispatch or ECU effect. Disarmed
identifies grant invalidation, not capture Stop or actuator-stop proof. Unknown
cannot release old controller work, permit replacement/Arm or become success.
The guarded tracer allocates checked, increasing per-boot TX IDs; its explicit
host mode rejects a reused/decreasing Accepted ID before horizon advancement.
This prevents a delayed old terminal satisfying newer work. The wire codec
itself validates positive IDs only; application pending-command/grant/audit
correlation remains a separate host-owner responsibility.

## T3 — refusal without identity laundering

Reasons `1` NotArmed, `2` GrantMismatch, `3` Expired, `4` AlreadyConsumed,
`5` InvalidRequest, `6` ControllerQueueUnavailable, `7` ControllerFault,
`8` StaleScope, `9` SessionFenced, `10` Capacity.

Context tag `0` has no fields and is permitted only for InvalidRequest when
scope/operation cannot be trusted. Tag `1` contains the originally requested
Scope (40 bytes) and operation byte 1–3. It does not invent a grant, target,
TX ID or acknowledgement. Original ingress remains separately retained.

StaleScope requires a known request context different from metadata's scope.
Other reasons require the same scope, except InvalidRequest may carry either
known scope or no context. Thus a current-lane rejection can retain an old
attempt's identity without injecting a foreign-session event after Ready.
No-context refusal cannot correlate a reused request number across host lives.
The owner must not complete an unrelated pending request based on that number.

These are sequenced TX-path rejections only when a valid evidence identity
exists. Before the first capture, invalid/out-of-lifecycle TX ingress remains
protocol/bootstrap evidence: no TX, fabricated capture identity or sequenced
result is allowed. Codec refusal itself emits no reply. Runtime retention and
failure behavior are V2.2/V2.3 acceptance work, not implemented by this grammar.

## T4 — exact validation, bounded rejection

Both directions validate positive identities/TX IDs, nonzero tokens, target,
expiry relation, context/reason relationship, enum tags, provenance, exact
length and request ID. Rust mutable fields are rechecked; C validates enums
before narrowing, stages output and leaves caller objects unchanged on failure.
Maximum payload 101 is within 114. Other packet kinds cannot become TX data.
No local deadline, retry, state mutation, I/O or canonical-event conversion.

## T5 — evidence and remaining boundaries

Shared C-produced synthetic framed vectors pass through real Rust framing and
typed decoding, with invalid-CRC-independent field/length near misses. See the
[slice plan](../plans/gateway-v2-tx-payloads.md). These are not HIL recordings.
Valid bytes do not prove a matching pending request, active grant, fresh clock,
controller completion, safe motor, durable audit or runtime startup repair.
V2.1 can finish its pure grammar while V2.2–V2.6 remain explicitly pending.
