# Gateway capture session v2 — target contract

Status: architectural target under [ADR 0011](../adr/0011-explicit-gateway-capture-sessions.md),
with runtime migration incomplete. Current v1 parsers, authority guards
and captures remain unchanged. This document settles lifecycle semantics;
the separate codec contracts freeze byte offsets/type tags and shared golden
vectors, not operational readiness.
The standalone [v2 envelope codec](gateway-packet-v2.md) and
[session-control payload codec](gateway-session-payload-v2.md) now fix wire
grammar only. The [receive-evidence codec](gateway-evidence-payload-v2.md)
now preserves session-tagged CAN/capability/health/controller/loss bodies.
The [guarded TX codec](gateway-tx-payload-v2.md) now preserves scoped requests
and truthful results. The first [RX-only runtime/admission tracer](../plans/gateway-v2-rx-runtime.md)
now implements discovery and ordered Start/Stop through a real bounded C writer
and pure Rust admission. It cannot admit TX and is not a deployed firmware or
host owner. The [guarded runtime tracer](../plans/gateway-v2-tx-fences.md) adds
software-only pending-intent cancellation and retained controller-work fences
through that same writer. A separate finite [receive CLI tracer](../plans/session-v2-rx-cli.md)
now owns bounded bootstrap retention, discovery/Start/Stop and diagnostics,
with an opt-in RX-only ESP binding. Two explicitly authorized
[RX HIL runs](../../hil/fixtures/session-v2-rx-2026-10-15.md) verified first Start
and fresh-host-after-clean-Stop on the selected bench gateway. Default native
UI/guarded paths remain v1. A [finite RX archive](../plans/session-v2-rx-recording.md)
now preserves closed receipts for offline inspection. A separate
[incremental sink](../plans/session-v2-incremental-recording.md) adds bounded
per-entry saving during the actual-C software demo. A finite
[background RX owner](../plans/session-v2-background-rx.md) adds autonomous
software intake and passive views. Hardware/native recording and guarded
ownership/audit migrations remain pending. The target below
describes the full design.

A separate [finite storage worker](../plans/session-v2-recorder-worker.md)
provides bounded nonblocking handoff and receipt-bound finish for the existing
stream sink. [Finite whole-attempt attachment](../plans/session-v2-recorded-owner.md)
now connects it to the one background RX reader, with explicit recording finish
after source close/join. It does not lift finite bounds or support arbitrary
record intervals/guarded audit.

## Versions, identities and bounded state

- Select `LegacyV1` or `SessionV2` explicitly before opening an endpoint. V2
  uses major 2/minor 0 with the existing bounded COBS/CRC-32C framing strategy.
  V1 rejects v2 and v2 rejects v1; a timeout never causes automatic fallback.
  A firmware profile binds its selected protocol mode to its manifest. No
  auto-detecting command path or switch while capture/control is active.
- Preserve boot ID, configuration epoch, per-boot event sequence and independent
  device/host clock provenance. A session transition resets none of them.
- Add a non-wrapping `capture_epoch: u64`, initially zero per boot, incremented
  exactly once per accepted fresh Start. Add a host-generated nonzero 128-bit
  attempt nonce, fresh for each deliberately new host attempt. The identity is
  `(boot, capture_epoch, nonce)`; nonce is correlation, not authentication.
- One active/pending transition and bounded cached replies only. Start names
  the expected boot and predecessor capture epoch obtained by passive discovery.
  Compare-and-advance rejects stale proposals before mutation. An exact retry
  of the active Start is handled before that stale-predecessor check. After
  Stop, replaying its old Start cannot reactivate it. Counters never wrap.
- Start deduplication key is `(boot, attempt nonce, request ID)`, not numeric
  request ID alone. Changed fields within that key are rejected. A fresh nonce
  with the correct predecessor is a new proposal even if its request ID equals
  the previous host's. Stop deduplication uses `(full session identity, request ID)`.
- Every v2 event and TX request/result identifies its capture session. A packet
  from an old session cannot advance the current session's event horizon or
  satisfy an Arm/target/result correlation. Adapter/channel remain host-owned.

## Operations and ownership

All requests use a nonzero request ID. All replies echo it and the operation's
identity. Unsolicited evidence uses request ID zero. Session control replies
are not CAN observations and do not consume gateway event-sequence positions.
Their boundary fields are immutable snapshots; retrying a reply never rewinds
the event horizon. Capability/TX/loss facts in the evidence lane still consume
the single per-boot sequence, including rejected TX outcomes.

| Operation | Required semantic fields and rule |
| --- | --- |
| Discover / Report | Read-only report of boot, configuration, current capture epoch/state and capabilities. Starts no capture, changes no grant and grants no scope for live facts. |
| Start | Expected boot/predecessor epoch, fresh nonce, request ID. No generic CAN payload or TX permission. Accepted only after transition/output capacity is reserved and any already-admitted controller TX has a known terminal disposition. Otherwise explicit Busy/refusal with no state change. |
| Ready | Echo Start and nonce; new epoch, boot/configuration, capabilities, device boundary time/provenance and first possible new-session event sequence. Emitted after the old evidence prefix, before new-session facts. No grant. |
| Stop | Exact current session identity and request ID. Immediately closes new command/capture admission, invalidates grants and cancels not-yet-controller-admitted intent with explicit dispositions. It does not undo a controller enqueue. |
| Stopped | Echo Stop/session; final evidence boundary and explicit terminal/unknown dispositions. Emitted only after earlier admitted evidence/TX outcomes are ordered ahead of it. Not actuator-stop or writer-finalization proof. |
| Refused | Correlated operation/session plus bounded typed reason (malformed, stale identity, Busy, capacity, unsupported or exhausted). No fabricated success or implicit retry. |

Only one owner handles UART, transitions and controller-enqueue ordering.
Application reservations still own endpoint exclusion. UI/recorder subscribers
do not send their own Start or open another serial reader.

### Guarded source-fault visibility

The guarded-v2 wrapper implements a bounded exception to failed-source UART
silence: only an initial **Source** failure enables passive Discover replies
with DiscoveryReport/Failed, preserving boot/configuration/capture epoch. One
separate fixed reply slot uses the same serialized UART owner and codec. It
does not drain or overwrite frozen ordinary evidence/replies, consume event
positions, admit Start/Stop/TX, clear any latch or retire controller work.
An incomplete pre-fault request remains discarded through its delimiter.

Non-source failures, including an uncertain ordinary write, enable no such
path. A failed/partial diagnostic write permanently closes diagnostic output
for that instance, preserving the original Source reason and unconfirmed reply;
another source-failure notification cannot reopen it. This is not recovery,
retransmission or a clean Stop. A Failed report contains state, not a detailed
fault reason, authenticated image identity or delivered queued outcomes. The
host retains it and fails discovery without Start/control. The RX-only runtime
and v1 behavior are unchanged. See the [repair evidence](../plans/failed-discovery-regression.md);
the [healthy deployed image](../../hil/fixtures/guarded-discovery-repair-2026-10-18.md)
has receive acceptance, but its on-device source-fault response and the original
live cause remain unverified.

## Fresh Start and old evidence

1. Validate the exact request, identity, capacity and controller disposition
   before mutation. Unresolved controller acceptance is Busy: Start may not
   erase it, call it canceled, or replace it with a successful new session.
2. On accepted Start, fence old capture admission, invalidate unused grants
   and cancel pending pre-controller command intents with explicit old-session
   rejection/audit facts. The final enqueue guard and transition are serialized;
   a target cannot slip through after fencing.
3. Drain the bounded, already admitted old-session prefix in assigned sequence
   order. Never clear/relabel/reorder it to put Ready first. Failure/overflow
   retains explicit uncertainty/loss; do not emit clean Ready over an uncertain
   transition. The existing transport-failure clear routine is not this fence.
4. Emit Ready for the fresh identity with the next admissible sequence floor.
   Activate new capture only after its full local write succeeds. Local write
   is not peer receipt. Failed/partial write leaves the transition failed,
   command-ineligible and visibly uncertain; no automatic reset/retry-to-green.
5. New observations use the new identity. The fenced interval before activation
   is an explicit capture-inactive boundary, not promised retroactive coverage.
   Keep controller-overflow evidence separate; CAN normal-mode ACK activity can
   continue while protocol capture is inactive.

The host has `AwaitingReport → AwaitingReady → Capturing → Stopping → Stopped`
plus explicit Failed/uncertain outcomes. Only an exact matching Ready can
establish current scope. Pre-Ready or foreign-session packets cannot seed the
new current status, horizon or command authority.
Matching Ready establishes an expected-next floor, including zero, without
inventing an observation. A later first event above that floor reports a gap;
events seen only before Ready cannot conceal it. This matters if the first
Ready was lost and an identical retry returns its original boundary. Duplicate
Ready after activation never resets that expectation or the accepted horizon.

Retain pre-Ready complete packets and partial/corrupt ingress as bounded,
identified bootstrap evidence with explicit omissions/truncation and original
clocks. A packet already begun before Start dispatch remains bootstrap through
its delimiter; completing it later cannot make it a response to that Start.
Before Ready, valid foreign-session traffic is old evidence, not corrupt
CAN. It is not silently discarded or relabelled as current observations. After
matching Ready, a foreign-session event violates the single writer's fence:
retain it as rejected evidence, do not advance the current horizon, and latch
current authority off. Malformed ingress after Ready also remains a current
fault. Only the exact duplicate current Ready rule below is a no-op; there is
no broad stale-packet exception. A healthy tail or another Ready never clears
a fault. A pre-Ready concern remains in the attempt receipt, not
retroactively assigned to the new capture interval. If required evidence cannot
be retained, the owner refuses readiness/control and reports exhaustion.

## Retry, Stop and disappeared peers

- At most two identical Discover or Start retries at supplied-clock 500 ms
  intervals while awaiting their matching reply; fail the wait at 1500 ms from
  its first dispatch. Stop retrying on a matching reply,
  rejection, uncertain write, fault or exhaustion. These are idempotent session
  requests, never CAN commands. An unknown Stop outcome is exposed; no automatic
  Arm/target/Disarm or new-session retry follows it.
- The host Stop wait is bounded to 2 seconds from its first dispatch on a supplied
  monotonic clock. Expiry closes no device-side claim; the owner retains failure
  and outstanding identity and requests no automatic controller abort or retry.
- Exact duplicate Start while pending does not restart fencing; while active it
  replays the immutable Ready control reply without granting/renewing authority
  or restarting capture. Changed fields within the scoped deduplication key
  above are rejected, not request-ID reuse by a distinct fresh attempt.
  A matching duplicate Ready in Capturing or Stopping is a no-op, not a new
  scope: an earlier Start retry may reply after the host begins Stop. It never
  changes the horizon or pending Stop, reopens a closed capture, or clears a
  fault. Unexpected identity/fields is a fault. Retries consume no event positions.
- Stop uses the same close/drain fence, but can encounter already-admitted TX.
  Keep accepted identity/outcome until its terminal result. If the host's bounded
  Stop wait expires first, retain an unconfirmed/failed Stop and the outstanding
  identity, not a fabricated terminal result. Explicit Unknown is evidence of
  uncertainty, never proof that controller work was canceled; replacement/Arm
  stays blocked until the platform proves that no old enqueue can still execute.
  The current wrapper has no verified controller-abort/deadline procedure; V2.2
  must keep this blocked case rather than invent one. Stopped must report the
  disposition. If evidence cannot be delivered, Stop is unconfirmed/failed,
  not clean. A duplicate exact Stop can replay its immutable Stopped receipt;
  it never closes a newer session. A new Start remains Busy until drain resolves.
- Keep only the active Start receipt and most recent closed Stop receipt; epoch
  checks reject older replays without an unbounded deduplication ledger.
- Peer disappearance is not detectable from UART write acceptance alone. No
  heartbeat lease is added here. Existing finite TX expiry/final enqueue guards
  remain mandatory. Explicit Stop is best effort on a healthy link; failed
  writes, host crash or device reset cannot be reported as confirmed Disarm.

## Authority, recording and integration gates

Ready is receive readiness only. Grants and queued intent bind the full session
identity in addition to existing target/scope/expiry/payload policy. New Start,
Stop, reboot/configuration change or transport failure invalidates authority.
A new instance cannot recover a prior grant from capabilities. An already
latched application fault remains in that instance and its receipt; creating a
deliberately new attempt is not automatic fault recovery. No wire operation
authenticates an operator or authorizes physical transmission on its own.

Record Start/Ready/Stop/refusals, bootstrap retention/omissions, capture boundaries,
authority dispositions and canonical observations separately. Use a new explicit
private recording schema before persisting them; never map them to a fake CAN
frame, v1 capability or clean artifact. Reject unsupported schemas. UI/cache
eviction cannot control capture or canonically persist this evidence. Stop of
capture and Stop/Finalize of a recording remain independent.

Required software evidence is listed in the
[implementation plan](../plans/gateway-session-v2.md). Keep legacy runtime
entrypoints unchanged until both producer/consumer and storage/owner boundaries
are ready. Deployment needs selected source-bound host/firmware builds and a
new operator-authorized receive-only HIL attempt before guarded TX. No ECU
firmware change follows merely from changing the laptop-facing gateway protocol.
Servo motion, historical malformed-byte cause, analogue margins, sustained
load, native UI and indefinite recording remain separate claims.
