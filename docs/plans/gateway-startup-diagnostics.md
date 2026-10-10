# Gateway startup diagnostics — H3b checkpoint

## Outcome and limits

Replace the misleading catch-all host `CorruptPacket` classification with
specific rejection reasons, reproduce startup ordering deterministically, and
retain those reasons through recording/reopen. Do not weaken admission,
capability correlation, source/sequence validation or physical authority.

The [Oct9 recording](../../hil/fixtures/esp-stream-2026-10-09-basic.md)
contains eight host-only faults before capability, one capability-only retry,
then 53 CAN frames. The rejected serial bytes were not saved. Their exact
causes, and why the first capability request did not establish readiness,
are **unknown**. Historical facts must remain coarse rather than being
retroactively classified from timing alone.

## Analysis

Use the [diagnostic analysis workflow](../engineering/diagnostic-analysis.md).
The proven defect is diagnostic information loss: valid pre-capability packets,
scope/order rejection and envelope damage become the same label. It is not
yet proof of damaged USB bytes, a CAN electrical fault or an ECU crash.

```text
Startup receive does not establish readiness promptly
├─ Envelope rejected: framing, CRC, size, length or unsupported envelope
├─ Valid envelope rejected: payload, request, scope or sequence mismatch
├─ Valid event arrives before correlated capability (not admitted as CAN)
└─ Capability reply absent/delayed
   ├─ Request delivery / serial-open reset or partial packet
   ├─ Firmware receive / response scheduling
   └─ Host reply intake / rejection
```

| Hypothesis | Evidence now | Smallest discriminating check |
| --- | --- | --- |
| Valid traffic arrives before capability. | Code maps this to the historical label; roughly periodic startup faults are compatible, not proof. | Feed valid encoded events before a fragmented capability reply; next bounded passive run records specific reasons. |
| Serial framing/CRC failure. | Possible because decoder errors are discarded; no rejected bytes retained. | Feed malformed/CRC-damaged envelopes and require distinct reasons; raw ingress capture is a follow-up if needed. |
| Wrong correlation/scope/sequence. | Current guards exist but discard their reason. | Near-miss tests must reject without changing the accepted stream horizon. |
| First capability reply was lost or delayed. | One retry succeeded; no delivery/firmware evidence. | Observe newly classified startup first; then capture bounded request/reply bytes and matching firmware evidence if still unresolved. |

## Scope, acceptance and evidence

One narrow backend slice, no UI/firmware redesign or new fault-tree framework.
Reason enums stay bounded; processing remains per packet with no added byte
retention, timers, sleeps or queues. Legacy recording tag 1 remains unchanged;
new private-format reason tags are additive. Older readers reject unknown tags,
not silently reinterpret them. This is not a public format compatibility claim.

| Acceptance | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Valid pre-capability traffic is not called damaged data and cannot establish scope. | Encoded startup sequence with fixed host times and fragmented correlated reply; rejected high sequence cannot poison the horizon. | Actual cause of the historical eight faults. |
| Envelope, correlation, payload, scope and order failures remain distinguishable. | Lowest-layer reason tests, including CRC/framing and exact near misses. | Raw rejected bytes, complete parser details and firmware request delivery. |
| New reasons survive storage; original coarse fixtures remain unchanged. | Reason round-trip plus real ESP recording regressions. | Old-reader support for new tags (explicitly not promised). |
| H2 safety behavior remains intact. | Focused serial/control tests plus final Rust gate; one independent review. | New physical TX or servo acceptance. |

## Checkpoints and handoff

- [x] Analysis workflow linked from engineering entry points.
- [x] Red regression demonstrates diagnostic ambiguity before repair.
- [x] Specific reasons implemented without admission changes.
- [x] Persistence round-trip and historical fixtures pass.
- [x] Focused review and relevant final gate pass.
- [x] Optional bounded receive-only HIL check, only if confirmed port is free.
- [x] Commit/push and record unresolved root-cause work in H3b.

Branch: `codex/gateway-startup-diagnostics`, based on `e63f3d4`.
Next focused command: `cargo test --locked -p cansim-physical startup`.
Do not claim the capability-retry mitigation fixes the missing-reply cause.

Current follow-up: [bounded HIL fault bench](hil-fault-bench.md). It records the
temporary fault-testing detour and the return to R2 recording. The unresolved
H3b items below remain open; controlled injection is not their root-cause proof.

## Results and remaining uncertainty

The red test first observed `CorruptPacket` instead of
`EventBeforeCapabilities`. The storage regression then failed because every
reason reopened as the legacy kind. Repairs pass the focused physical,
recording and serial tests. New tests cover valid early traffic, rejected
high-sequence non-mutation, fragmented/concatenated replies, malformed early
payload, capability correlation, scope/duplicate/type rejection, CRC/framing/
oversize recovery, both storage formats and all 14 stable reason tags.
Original Oct8/Oct9 fixture regressions retain historical facts unchanged.
One independent reviewer passed plan and diff with no P1/P2 findings.
`cargo xtask check` passed (format, lint, deterministic Rust tests, docs);
the subsequent documentation-only run checked 114 Markdown files. No native
UI or firmware-build verification is claimed for this host-only slice.

The [passive HIL check](../../hil/fixtures/esp-stream-2026-10-09-diagnostics.md)
received 60 CAN frames, one capability and zero faults without retry. It does
not reproduce the intermittent missing-first-reply issue; no further bench
repeats were made to obtain a preferred outcome.

H3b remains open for bounded raw ingress evidence: exact byte/read boundaries,
host receipt times, capability writes/retries and explicit truncation. Separately,
the reviewer identified unchanged H2 batch behavior: `read_once` decodes an
entire read but returns early on an error, discarding local valid output and
remaining decoded items. Reproduce capability → malformed envelope → event
in one read versus split reads before selecting a repair. The subsequent
[H2 batch repair](h2-read-batch-evidence.md) now proves and repairs that
software defect while preserving command lockout. This does not resolve H3b
startup causes or prove native/HIL recovery.
