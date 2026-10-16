# Demo delivery checkpoint and next decisions

Updated 2026-10-16. Base synchronized `a98ab24` (PR #50); branch
`codex/demo-next-steps`. This is a bounded planning checkpoint, not an
implementation receipt or hardware permission. The 2026-10-16 follow-up accepts
the run/recording distinction in the [measurement-run contract](../architecture/measurement-run-policy.md). The
[backlog](../backlog.md) owns item identities; this document does not create a
second queue. UI design remains open.

## Fixed demo outcome — do not keep expanding it

One explicitly selected gateway connection lets an operator request a motor
target, see controller evidence and the later ECU status, inspect live messages
and the position chart, save the run and reopen it. The ECU plant can remain
virtual; real servo movement is an optional, separately verified extension.
Generic frame composition, panel editing, rest-bus authoring, docking, other
protocols and two-day capture are not prerequisites to this first combined
demo. Long-running recording remains a separate committed product milestone,
not removed because a bounded demo can work sooner.

## Completed foundation

- [x] Explicit RX-v2 lifecycle, bounded background source/storage ownership and
  finite CLI recording/reopen. One authorized HIL run saved 61 real frames in
  465 records with clean Stop; see the [receipt](../../hil/fixtures/session-v2-recording-2026-10-16.md).
- [x] General [provider–consumer integration verification](provider-consumer-verification.md)
  (PR #49), not only transport/startup checks. No new blanket suite.
- [x] [Bounded offline record pages](session-v2-record-pages.md) (PR #50): real
  writer → parser → application → CLI composition, damaged-tail near miss,
  fixed parser buffers and retained page. Final gate 542 Rust tests plus
  format/lint/docs; saved HIL input reopened unchanged, no new hardware run.

The gateway's current verified RX-only v2 profile cannot serve the old v1 H2
desktop controls. Earlier v1 guarded HIL is useful evidence, not proof that
the combined v2 demo is ready. Optional servo PWM software exists; no movement
or measured shaft position is claimed.

The [guarded-result observer checkpoint](session-v2-guarded-observer.md) now
composes the real C producer, host intake and archive/page readers without
originating commands. It advances row 1 below, not the full guarded host or
firmware/native acceptance. Effort ranges below are the original planning
envelope; reassess after the pending-command vertical slice rather than
counting this observation seam as a completed control demonstration.

The [command-correlation checkpoint](session-v2-command-correlation.md) adds
the pure prepared/settled intent consumer and actual-C/owner/archive composition.
It does not yet dispatch commands or persist required audit. Next is the
persisted audit/acknowledgement contract before binding the guarded host owner;
the table below remains a planning envelope, not a decrement per plumbing PR.

## Next work and effort envelope

These are planning estimates, not measured throughput or a calendar promise.
A slice includes focused tests, one risk-based review and integration; it is
not a prompt or a fixed token allowance. Existing components are reused.
Re-estimate after the first guarded vertical slice; newly found HIL faults can
add work. Counts below describe remaining outcomes, not new backlog items.

| Order / existing anchors | Deliverable and acceptance | Approximate remaining effort |
| --- | --- | --- |
| 1 — V2.3/V2.5, S2, H2 | Guarded v2 host owner and explicit firmware/controller binding; actual C-produced replies through the real host reducer, stale/canceled/unknown-result cases, no generic TX. Compile matching profiles; no flash implicit. | 2–3 focused slices |
| 2 — V2.4, S3, H3a | Persist versioned host intent, authority, dispatch uncertainty and correlated controller/raw status; real writer/reader equality and audit failure inhibits according to the selected policy. Keep host/device clocks and source/storage faults distinct. | 2–3 slices, after audit-policy decision |
| 3 — S4, R0/R2, H2c | Bind shared v2 ownership to existing native controls, monitor/chart and recording actions. No second reader, polling-driven intake or automatic authority. Fake-native/component checks then operator walkthrough. No visual redesign required. | 2–3 slices; UI design review remains separate |
| 4 — V2.6, H2/H2d | Freshly authorized matching-profile HIL: receive baseline, explicit Arm → target → controller result → later ECU status → confirmed Disarm, record/reopen. Regress any observed defect before a new authorized attempt. | 1–2 verification/fix slices if the loop is healthy |
| Optional — H2b | External supply/common ground/GPIO/independent power-off preflight; default-disabled servo profile, reduced range and observed movement. Disconnect ECU USB only after its independent power arrangement is verified. | 1–2 additional slices/checkpoints; operator needed |
| Separate scale milestone — M2a/R2L, shared-session L1/L2 | Remove whole-attempt retention/finish dependence as well as finite file limits; linked bounded chunks/index/range reopen, byte budgets/rotation, recovery and load evidence. | Roughly 6–10 implementation/verification slices, then real elapsed-time soak |

The combined bounded TX/RX/recording demo is therefore roughly **7–11 focused
slices**, plus optional servo work and operator availability. It does not need
all later authoring/platform work below. The current page reader uses O(file)
scan time and the existing finite format; it does not complete R2L.

## Accepted direction before guarded recorded control

For the fixed recorded-control demo, select required command audit. When that
audit recorder refuses/fails,
latch **new Arm/Move off**, retain bounded receive/diagnostic evidence and
preserve protocol-valid explicit Disarm. Do not retry storage/control, silently
detach audit, clear the latch after healthy traffic or claim actuator stop.
Already controller-admitted work retains its real terminal/Unknown outcome;
writer failure cannot cancel physical work. RX-only capture keeps its current
independent source/storage failure behavior.

The user accepted the distinction: optional full trace recording is not required
command audit. Optional trace failure/Stop does not automatically stop the run
or disable otherwise-valid control; independent source faults still apply.
Required audit must not detach when a trace stops. This resolves the earlier
overbroad "attached recorder" gate, not every profile's cyclic-output failure
policy. Select the persisted audit schema and host/firmware acceptance before
changing runtime authority. Current H2 Arm/Disarm and one-use grants remain;
normal product Start/Stop measurement will orchestrate scoped permission only
after its separately verified implementation, not by a UI-only rename.

Before R2L code, review the run/container and summary model: the current source
retains a whole finite receipt, so merely rotating files or increasing a cap is
not enough. Preserve original ingress and decisions via bounded streaming and
exact acknowledgements, not UI-cache reconstruction. Segment-size stop versus
linked-next-trace is Start-bound and distinct from total run budget. Recommend
no deletion/overwrite; budget/full/uncertain-write failure stops recording with
explicit health/prefix evidence, not endless rotation or invented CAN loss.
Exact format, accounting/reserves, index/recovery and range-query semantics need
their own reviewed ready contract. Do not start a 48-hour soak without selected
rates, storage allowance and separate authority.

## Panels and a more approachable CAPL alternative — later design

Existing anchors: F4/W4/W5, L3a/L3i/L3j, L3c; Rust engine direction is agreed,
the authoring schema is not. Start with one concrete small rest-bus use case.

1. A small versioned Cansim-owned project declares logical buses, nodes,
   definition references and named typed signals/actions, separate from hardware
   bindings. The application validates it before starting a session.
2. A declarative panel binds a target input/button to a named action and a value
   display/chart to observed signals. Requested, pending, controller outcome,
   ECU observation, failure and timeout are separate; no optimistic position.
3. Declarative periodic/receive-triggered rules run in the existing Rust engine,
   not React, a second scheduler or a panel callback. Bound work, define time/
   cancellation/order, and test expected traffic/silence/faults virtually.
4. Manual editing, a later visual editor and an external AI generate the same
   validated definitions. Publish schemas, small examples, catalogs and useful
   diagnostics; require deterministic preview. Generated text grants no physical
   authority. A read-only diagnostic API precedes separately authorized actions.
5. Evaluate a scripting/compiled extension only for behavior those rules cannot
   express clearly. No CAPL compatibility claim, new language/compiler, Python
   dependency, embedded chat or RAG platform is required to start.

Next discussion inputs: which first periodic/request-response behavior, which
minimal widgets/actions, editable versus read-only signals, units/ranges,
timeout meaning and the trust boundary for user/AI-authored code. A runtime
renderer comes before drag-and-drop. Budget several further slices for each
validated project/runtime and panel-renderer tracer; do not fold these into the
7–11-slice fixed demo estimate before scope is selected.

## Planning evidence and exact resume

Inspection anchors: [shared-session plan](shared-live-session.md),
[staged v2 plan](gateway-session-v2.md),
[roadmap](mvp-milestone-roadmap.md),
[ownership/rotation direction](connection-ownership-foundation.md),
[D3 workload](d3-representative-virtual-workload.md) and current code/receipts.
No new architecture outcome, feature, hardware result or elapsed-time soak is
claimed by estimates. Validate Markdown/links and whitespace only; do not rerun
the unchanged 542-test suite for this planning document.

Planning gate PASS: `cargo xtask docs` validates 193 Markdown files;
`git diff --check` passes. Scope/status self-inspection against the linked
plans and PR #50 confirms implemented versus proposed versus pending HIL are
separate. No runtime change or additional code review/suite is required here.

Resume: write the guarded v2 vertical-slice ready contract using the actual
provider/consumer seams and accepted required-audit policy. UI/panel product
choices stay open. No hardware action is authorized by this checkpoint.
