# Gateway/host startup composition — first repair checkpoint

Base: synchronized main `9998966`; branch
`codex/gateway-host-startup-contract-test`. Preserve unrelated backlog,
bench-plan and hardware-inventory edits. No hardware actions in this slice.

## Bounded outcome

Reproduce the missing fresh-attachment boundary through actual portable-C
gateway output and the real Rust byte-stream/session/application consumers.
Use a small versioned generated synthetic fixture, with a regeneration check
against the producer. Do not require a C compiler in the normal Rust gate.

This is the first repair checkpoint, not a production repair or permission to
flash. The targeted plan review requires explicit wire compatibility, retry,
old-evidence and TX-authority rules before runtime changes. Those decisions
cannot safely be replaced with reply reordering or fault suppression.

## Compact fault tree / evidence

| Hypothesis | Evidence / next discriminating check | Status |
| --- | --- | --- |
| Gateway ignores all host messages | Cold session needs exact capability request and successful local reply write. | Refuted by source/tests; gateway does process requests. |
| Active gateway and fresh host disagree about refresh/start | C writer drains older events before refresh; fresh Rust session requires correlated capability first. | Supported mechanism; reproduce actual output in this slice. |
| Every warm attach fails | Authorized paired baseline had 126 pre-request pin packets but capability-first clean host intake. | Refuted; timing/queued data matters. |
| Earlier malformed bytes have the same cause | Historical captures differ and are incomplete. | Unknown; do not close them from this mechanism. |

## Behavioural boundary and evidence matrix

| Boundary | Producer guarantee / consumer assumption | Owner and failure rule | Composition evidence |
| --- | --- | --- | --- |
| C runtime/queue/writer → Rust session → live H2 state | Refresh preserves older-before-reply order; fresh host admits no event without correlated scope. | Gateway owns ordering, host owns scope and conservative fault latch. Local write is not peer acceptance. | Generated cold/warm/recovery bytes through real Rust parser/application; legitimate established refresh is the near miss. |

Acceptance checks:

- Cold gateway emits capability before its first admitted observation.
- Warm refresh emits old event, capability, new event: fresh host retains the
  ordering fault and later facts; healthy tail never restores Arm/Move.
- Established host accepts the same ordered refresh without a false fault.
- Write-failure recovery retains unknown loss; a deliberately reordered reply
  demonstrates why simply sending capability first breaks stream semantics.
- Fragmented supplied reads do not change these results. Producer-generated
  bytes remain exact; no UART timing/HIL/root-cause claim or new simulator.

## Implementation and review

- [x] Red-first fixture consumer tests: five tests fail on the missing ten
  produced packets before generation; stale-fixture CTest fails before update.
- [x] Portable C producer and generated v1 fixture; stale-fixture CTest check.
- [x] Focused C/Rust tests and one final core gate.
- [x] Integrated through [PR #28](https://github.com/floewald/cansim/pull/28)
  at `b2a4cce`; tested implementation `0c62921`.
- [x] One targeted independent plan review: first checkpoint approved;
  production repair is gated on the lifecycle decisions below.

## Next repair contract — direction accepted, details pending

The operator accepted explicit fresh Start/Stop and a correlated session/Ready boundary,
separate from capability refresh, recording and transmit permission. Preserve
boot/configuration/per-boot sequence meanings. No per-frame acknowledgement.
Use a new wire version with explicitly selected legacy operation and no silent
fallback. This direction is agreed; it is not implemented by the regressions.

Before implementation select: (1) explicit wire version/extension and legacy
mode with no silent fallback; (2) idempotent retries and duplicate replies;
(3) how queued/in-flight/pre-Ready bytes stay identifiable evidence; and
(4) revocation of old grants/queued intent while retaining admitted-TX outcomes
and existing fault latches. Do not reuse the transport-failure clear operation
as a convenient session reset: it erases pending evidence and control state.

## Recording-derived regression checkpoint

Branch `codex/recorded-startup-regressions` from synchronized main `b2a4cce`.
The operator authorized using the own-bench recording as regression input.
Promote only a tiny exact byte prefix, not the private waveform/diagnostic log.
No runtime, firmware, physical access or authority changes.

| Acceptance / near miss | Focused evidence | Still unproven |
| --- | --- | --- |
| Original successful host-read chunks admit capability then first CAN observation without false loss. | Real Rust stream, original request ID and read fragmentation, plus rechunk widths 1/7/256; assert scope, sequences, identity and payload. | Full capture replay, original firmware identity and historical failure cause. |
| An earlier pin-only packet before that prefix is rejected explicitly. | Derived concatenation of original bytes; `EventBeforeCapabilities` remains before later capability/frame. Existing actual-C tests retain the application fault-latch check. | This derived concatenation was not received by the host in the successful HIL run. |

Plan: preserve exact bytes and source hashes/provenance; run focused composition
tests red-first; one bounded provenance/claim review; final core gate once at
the merge boundary, then integrate. No new C producer or duplicate simulator.

Completed evidence: both new tests failed with the intentionally empty selection
before the six original rows were populated; all seven composition tests then
PASS. Offline comparison verified all 194 selected bytes, original call lengths,
pin bounds and both source hashes. The single read-only review returned PASS
with no actionable findings about provenance or clean/derived claims.
Final `cargo xtask check` PASS (formatting, Clippy, deterministic core tests,
164 Markdown files); log `/tmp/cansim-recorded-startup-final-gate.log`.
Final receipt-only updates use Markdown/diff checks. Original hardware remains
untouched; runtime repair and historical root-cause closure remain unclaimed.
Next focused check: `cargo test --locked -p cansim-application --test gateway_startup_composition_contract --offline`.

## Evidence so far

Five focused Rust composition tests PASS using generated bytes, including the
application's no-write Arm/Move fault latch. Selected portable-C runtime and
fixture consistency checks PASS, including Release/NDEBUG generation. The
bounded independent review closed with PASS and no actionable P1/P2 finding.
The deterministic warm case reproduces the
specific gateway/host mismatch; it is not a replay of the clean HIL run or the
unknown original failing bytes. No production Rust/C or firmware image changed.

Final `cargo xtask check` PASS: formatting, Clippy, deterministic Rust tests,
and 163 Markdown files. Selected portable runtime/producer consistency tests
PASS; Release/NDEBUG producer consistency PASS. Diff check PASS. Full gate
log: `/tmp/cansim-startup-composition-final-gate.log`. Later receipt-only text
uses Markdown/diff checks, not another unchanged-code full gate. Exact tested
commit/base belong in the PR receipt after committing this verified tree.

The plan review approves this first checkpoint, not an unspecified runtime
protocol repair. The operator subsequently accepted the versioned-session
direction above. Detailed retries, old-output admission and grant/pending-result
handling still need review together before implementing it; no hardware action
is required now.

Follow-on: the accepted direction is now specified in
[ADR 0011](../adr/0011-explicit-gateway-capture-sessions.md) and the
[staged v2 contract/implementation plan](gateway-session-v2.md). The old tests
remain legacy reproductions, not proof of that unimplemented repair.
