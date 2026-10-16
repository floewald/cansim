# V2.3b — finite background RX owner

Base `d4ff00c` (PR #42); branch `codex/session-v2-background-rx`.
The user also explicitly approved committing the three pre-existing CANoe/
motor-bench planning documents in this slice, in a separate docs checkpoint.
Those notes are plans/user-reported inventory, not newly verified purchases,
electrical compatibility, CANoe access or permission to power/test hardware.

## Outcome / non-goals

Reuse the real finite RX-v2 owner in one autonomous application worker. Cloneable
passive handles expose bounded original-evidence pages and capture state without
driving reads. Explicit capture Stop differs from resource shutdown. Keep the
connection reservation through source closure and explicit worker join.
Display cache capacity is 1–1024 records and page size 1–256; these count
ingress/admission receipts, not CAN frames. Empty-tail cursors remain reusable.
No hardware access, firmware/native/UI changes, TX, recorder attachment or
indefinite intake. The existing 8192-record/byte bounds remain in force. This
is an RX-only ownership prerequisite, not full guarded V2.3 or shared recording.

## Acceptance / boundary matrix

| Boundary | Guarantee / refusal | Evidence and near miss |
| --- | --- | --- |
| Start → worker | Validate options and reserve before factory; one owned port/decoder; no factory/I/O under view locks | Blocked factory still permits snapshots; conflict/invalid options never call factory |
| Worker → passive views | Autonomous bounded polls; immutable ordered records, reusable session-scoped tail cursors, exact local display omissions | Actual C fixture without UI polling; two independent readers, evicted/foreign cursors, empty-tail continuation |
| Stop → source | Deliberate Stop runs once through existing protocol reducer; finish drains the returned batch | Actual-C Ready/evidence/Stopped; duplicate Stop has no new writes; shutdown is not Stop/actuator proof |
| Failure → ownership | First source/worker failure remains latched; valid returned tails survive; views retain history marked closed | Failed open/read/panic plus blocked in-flight read; reservation refuses replacement until join and port closes first |

Implementation keeps a private shared lifetime of the existing non-cloneable
reservation across outer/worker owners, not a public lease-release API. Existing
finite CLI still reserves and closes in the same order. Polls/writes/factory/
join run outside the bounded view mutex; poisoning fails closed. A supplied
clock and bounded port remain mandatory. Idle pacing is wakeable. Cancellation
cannot preempt an external factory/read/write that violates its deadline; no
forced thread termination, automatic restart or reset-to-green is added.

Evidence records here are v2 ingress/admission receipts, not canonical v1 facts
or a recording sink. Cache eviction changes neither the finite source ledger
nor recording semantics. Open/panic errors may have no closed source receipt;
they must not invent one. A closed snapshot reports historical phase, never
current capability/status. Session IDs/cursors are process-local, checked and
non-wrapping; no persistent identity or multi-adapter resolver is introduced.

TDD with actual-C fixture and synchronization channels/barriers, not decisive
sleep-based assertions. One targeted read-only review: close/join/reservation
ordering, passive-view isolation and Stop/failure truth. Stop at pass/closed
findings. Focused owner/CLI regressions, then one final `cargo xtask check`.

## Checkpoint

- [x] User-approved planning notes committed separately after docs/diff checks.
- [x] Red-first test failed on missing background API before implementation.
- [x] Finite RX worker and six contract tests: actual-C autonomous intake,
  independent readers/eviction/tail cursors, foreign/refused cursor/options,
  blocked factory/read, in-flight cancellation retaining returned evidence,
  current corruption with valid tail, open/read/panic failure and retained lease.
- [x] Private checked-ID exhaustion and poisoned-view refusal tests. Existing
  finite RX owner contracts and CLI regressions remain in the focused gate.
- [x] One targeted review passes with no material findings; no extra test/review
  tier or hardware action. Public non-cloneable reservation semantics remain;
  lifetime sharing is private to the two cooperating application owners.
- [x] Focused tests: six background contracts, two new private ID/poison checks,
  all nine finite RX owner contracts and two CLI regressions pass.
- [x] `cargo xtask check`: PASS, 517 Rust tests, formatting, warnings-denied lint
  and 185 Markdown files. Final log `/tmp/cansim-v2-background-final-gate.log`;
  whitespace checks pass. Source/worker ordering is software evidence, not
  native desktop, Windows/Linux runtime, load, firmware or HIL proof.

Ready for GitHub integration; inspect actual Git/PR state before resuming.
The same PR includes the explicitly approved notes checkpoint `c05bb48`.

Next focused command:
`cargo test --locked -p cansim-application --test session_v2_background_contract --offline`.
Next boundary: attach finite recording without a second serial reader; guarded
TX, native work and long-running queue/storage still need their own slices.

Recorder follow-on must define ordered Start/Stop barriers and use a bounded
handoff to a separate storage worker. Never put file writes or writer joins
under the port/view lock, or read the evictable display cache as canonical
recording input. Test blocked/failed storage independently of observation and
keep recording finish distinct from capture Stop. This slice implements none
of those attachment claims; it supplies the single connection they will share.
