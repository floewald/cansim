# V2.2a — receive-only runtime and admission tracer

Base synchronized main `a18e90e`; branch `codex/gateway-v2-rx-runtime`.
One bounded vertical outcome: actual portable C v2 receive runtime emits an
ordered session boundary through its queue/writer; a pure Rust admission
component consumes its actual framed output. This is production component code
behind an opt-in host target, not another fake gateway or deployed firmware.
V1 runtime remains unchanged. V2.2 stays open for guarded TX integration/fences.
No serial owner, retry timer, schema migration, SDK/flash, UI, HIL or CAN TX.

## Local runtime rules

The [session target](../architecture/gateway-session-v2.md) and pure codec
contracts still own semantics. This checkpoint implements the RX-only subset:

- C init starts Idle with epoch/sequence zero. Positive configured bitrate,
  opaque boot/configuration. No TX operation, grant or controller interface.
- One serialized owner; no callback reentry or concurrent mutation. Bounded
  four-entry v2 evidence outbox and one reserved control slot. This outbox is
  the actual v2 production runtime queue, not a test double or a v1 packet cast.
  A reply snapshots how many older entries precede it, preventing later RX
  admission from starving read-only discovery or an immutable retry receipt.
- Discover reports only; never starts capture or consumes an event sequence.
  Start validates full expected boot/predecessor/nonce, checks epoch/sequence
  capacity and reserves the control slot before closing old RX admission.
  Already admitted evidence retains identity/order. New capture activates only
  after the entire encoded Ready frame has been locally written.
- Active/pending exact Start retry does not allocate an epoch or rewind the
  cached Ready floor/time. Changed proposal in the same scoped key is refused.
  A new nonce may reuse a numeric request ID with the correct predecessor.
  A nonce equal to the current attempt cannot masquerade as fresh by changing
  only request ID; no global nonce ledger is promised.
- Exact Stop fences RX, drains its prefix and writes Stopped with None TX
  disposition, truthful only because this runtime cannot admit TX. Cache the
  latest closed Stop; replay cannot close a newer session. Old Start after
  Stop stays refused. Pending requests are not overwritten when the slot is full.
- Writer takes encoded bytes and reports the number completely accepted.
  Short/failed write latches Failed, retains the unconfirmed packet/queue and
  never automatically retries. No clean Ready/Stopped is emitted over failure.
  Full local write is not peer receipt, UART flush or actuator safety.
- Queue overflow or backwards supplied clock latches Failed and closes RX;
  retain the first failure and bounded admitted prefix. Capacity refusal records
  one omitted observation at the closed boundary, not all later bus traffic.
  No clean new Start/Stopped can hide this. Sequence/epoch counters never wrap.
  MAX sequence is reserved as an exhausted next-position sentinel; observing
  at MAX refuses before enqueue. Malformed frames never consume capacity/clock.

## Rust consumer boundary

Pure admission component is explicitly constructed for one validated Start
proposal/request ID and expected bitrate. It does not open a port, drive a
retry, select a device, create canonical physical facts or grant authority.
It returns each complete packet as caller-retained evidence with supplied host
receipt time; it is not a persistent/bootstrap store or original-byte recorder.

Before matching Ready, other packets/concerns are bootstrap, never current
CAN/status or an event horizon. Matching Ready installs the floor, not a fake
event. Exact repeated Ready is a no-op on horizon even while Stop is pending;
it preserves the Stop and cannot reopen a closed capture. Changed/foreign Ready after
admission or malformed/foreign/non-advancing evidence faults closed without
advancing it. A first frame above the floor records the gap and faults, even
if those positions were seen before Ready. Healthy tails cannot clear failure.
Valid source loss, faulted health or bus-off also inhibit further current
admission; their triggering typed evidence remains retained. Supplied host
receipt times and original device metadata stay distinct.
Contradictory discovery reports after Ready also fault without replacing scope.
Forward all real framing results through `ingest_decoded`; error receipts before
Ready stay bootstrap, errors after Ready latch failure. They carry no invented
packet/device metadata. Original serial bytes remain the later owner's concern.

An explicit Stop request may be prepared for a known scope even after an intake
fault, without clearing the fault. Matching Stopped is only confirmed when its
identity/request/final horizon and None disposition agree. Faulted attempts do
not become clean after Stopped. TX results are unsupported by this RX-only
component and cannot establish readiness or completion.

## Acceptance / evidence matrix

| Claim | Smallest evidence / near miss | Still unproven |
| --- | --- | --- |
| Passive discover and cold Start fence | Actual C producer and Rust consumer: no pre-Ready frame, Ready before first fact at floor; wrong Ready cannot seed scope. | Serial startup, real timing or retained bootstrap capacity. |
| Same-boot replacement | Old prefix → Ready → new frames, fresh nonce/same ID, immutable retry floor; deliberately missing first Ready exposes gap. | Guarded TX cancellation and controller disposition. |
| Stop/dedup and output reservation | C assertions: pending duplicate, changed key, stale Start/Stop, full outbox/control slot; actual cached Ready crossing host Stop plus changed-field/identity/closed-boundary near misses; Rust final-horizon checks. | Host retry/deadline and shutdown/join. |
| Failure is not readiness | Short/error writes, overflow, backwards clock and exhaustion retain Failed/prefix; no wrap/retry/clean stop. | OS flush, physical loss counts or recovery. |
| Exact end-to-end grammar | Versioned actual-runtime C output through real Rust framing/admission at all split points; v1 regressions unchanged. | SDK/platform, recording schema, native UI or HIL. |

Deep lane: failing tests first; one bounded plan/implementation review for
ordering/dedup, buffer/write failure and false readiness. Focused C/Rust then
Release checks, final core gate once. No independent handwritten fake runtime.
Preserve unrelated backlog/bench/inventory edits and original captures.

## Checkpoint

Actual C RX runtime and pure Rust admission implemented; nine new Rust tests
and 24 actual-runtime producer packets PASS. Plan review PASS. Implementation
review's one P2 (duplicate Ready arriving while Stop is pending) reproduced
red-first using actual C output, repaired, and closed by the same reviewer.
Combined Rust checks PASS (9 admission, 30 earlier grammar, 7 legacy startup);
12 selected C checks and 10 Release checks PASS, including fixture consistency.
Final `cargo xtask check` PASS (176 Markdown files); diff check PASS. Local gate
log: `/tmp/cansim-v2-rx-runtime-final-gate.log` (ephemeral, not a repository artifact).
Ready for integration under the standing verified-slice policy; inspect Git/PR
state before resuming. Code evidence is against base `a18e90e` and this branch's
verified delivery commit; no base/code change followed these checks.
V2.2 TX and V2.3 owner/bootstrap/deadline integration remain pending.

Reproduce without devices:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_rx_runtime_tests h1_gateway_v2_tx_tests h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests h1_portable_cores_tests h1_gateway_startup_vectors
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(gateway_v2_|portable_cores_tests|gateway_startup_vectors_consistency)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_capture_admission_v2_contract --test gateway_tx_payload_v2_contract --test gateway_evidence_payload_v2_contract --test gateway_session_payload_v2_contract --test gateway_packet_contract --test gateway_packet_v2_contract --offline
cargo test --locked -p cansim-application --test gateway_startup_composition_contract --offline
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-release -DCMAKE_BUILD_TYPE=Release
cmake --build target/cansim/v2-envelope-release --target h1_gateway_v2_rx_runtime_tests h1_gateway_v2_tx_tests h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests
ctest --test-dir target/cansim/v2-envelope-release -R '^h1_gateway_v2_' --output-on-failure
```

Deliberate reviewed fixture generation only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_rx_runtime_tests > hil/fixtures/gateway-rx-runtime-v2.hex
```

TDD: Rust first failed for absent admission API; C for absent runtime header.
Fixture consistency failed before reviewed producer output was generated.
Contradictory post-Ready discovery and framing-error intake each had a failing
focused test before their guards/API were added. The Stop-crossing Ready test
failed before the guard repair; changed floor/nonce/request, closed capture and
faulted Stop remain protected. Legacy tests stay unchanged.
C checks retain active Release/NDEBUG assertions. Software failure tests do not
explain the historical malformed-byte incident or establish physical margins.
