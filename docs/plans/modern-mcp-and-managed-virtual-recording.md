# Modern MCP compatibility and managed virtual recording

Date:2026-10-27. User accepts the proposed sequence and asks to continue.
Start:036ed88, same explicitly unmerged `codex/servo-workspace-demo` branch;
main/origin-main remain0ef2118. These are related checkpoints toward the
previously agreed virtual/demo workspace outcome, under the existing
demo-ready-before-main exception—not a new dependent branch. No push/merge,
physical bus, firmware, debugger, ESP or servo authority inferred. Preserve
the user's HIL document/PulseView edits. App/dev-server absent at preflight.

## Agreed batch and first checkpoint

1. Dual-era MCP: retain2025-11-25 initialization and add2026-07-28 per-request
   metadata, `server/discover`, supported-version errors and complete result
   envelopes. Use the existing tool dispatch/shared owner/private bridge.
   Verify with current official TypeScript client, explicitly pinned modern
   mode plus ordinary legacy mode. Never replace app identity with client
   metadata or widen access from advertised client capabilities.
2. WT4b managed virtual recording/save/reopen of original fixture emissions.
   Use the existing virtual recording/storage/reader contracts; never export
   the last64 display rows as a complete trace. Complete its bounded scope and
   recording evidence matrix before changing those services.
3. Add bounded read-only recording inspection through the same application
   reader in that recording slice. No AI-selected arbitrary filesystem access.

First checkpoint accepts the existing bounded tool subset, not optional MCP
subscriptions/tasks/elicitation/resources/prompts, remote HTTP or real-time
execution. Per-request modern metadata is validated independently; no inferred
handshake/capabilities from an earlier request. Missing/null/duplicate metadata,
unsupported version and malformed arguments refuse without engine mutation.
Unknown metadata remains data, never permission. Raw nested tool arguments
retain duplicate-field rejection. Modern results include `resultType:complete`;
text/structured evidence stays identical. Discovery is passive and describes
only actual tools. Shared revision/auth/revocation/EOF rules stay unchanged.

## Evidence / near misses

| Boundary | Acceptance / evidence | Closest near miss / non-claim |
| --- | --- | --- |
| Wire→existing application | Modern direct tools without Initialize produce original virtual raw/status and revision; legacy sequence remains valid | Modern metadata required on each call; unknown version returns-32022 with supported list, unchanged owner |
| Metadata→permission | Client info/capabilities cannot grant control or change selected instance/run | Read-only with writable-looking metadata, malformed/duplicate `_meta` and nested arguments refuse |
| SDK→stdio→shared owner | Current official SDK pinned modern and legacy paths operate/inspect the same desktop owner and see identical evidence | Wrong grant/revocation/stale revision remain refused; no physical or vendor-host UI claim |
| Recording emission→storage→reader | To be specified against existing contracts at checkpoint2 | No display-row export, historical loss relabel or saved-recording claim yet |

AI/API impact: covered for protocol compatibility; recording controls and
inspection ship with the recording slice. Guide/schema/example/capability and
current-work/backlog updates belong with each checkpoint. One named read-only
review for modern metadata/version routing vs authority. No review cascade.
TDD and focused composition per checkpoint; reuse unchanged036ed88 evidence.
Final relevant integration gate once at completed feature boundary. Reassess
validation at ten minutes; retain logs in target/cansim, do not widen deadlines
to erase the prior package-only subprocess timeouts.

Sources: [current versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning),
[stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio),
[authoritative schema](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts),
[official client SDK](https://ts.sdk.modelcontextprotocol.io/v2/api/@modelcontextprotocol/client/).

## Receipt / next action

Checkpoint1 implemented. Three red-first modern-wire contracts now pass.
The actual official TypeScript client2.4.0 on Node24.21.0 passes pinned
2026-07-28 and legacy2025-11-25 execution: standalone cyclic5commands,
target600/actual8 at100ms; attached exact-owner raw/status/time/revision equality,
native-side Advance visibility, stale refusal and EOF preservation. Read-only
desktop permission cannot be widened by a client flag. The one named review
closed a P2 found by that real consumer: required `ttlMs`/`cacheScope` fields on
modern discovery/tool lists. New assertions failed first;0/private repair and
SDK closure pass. No remaining actionable P1/P2 in the reviewed boundary.

Logs: `target/cansim/modern-mcp-red.log`, `modern-cache-red.log`,
`modern-mcp-green.log`, `modern-mcp-regression.log`. SDK acceptance script:
`/tmp/cansim-mcp-modern-sdk.NTrH22/acceptance.mjs` (temporary acceptance tooling,
not a shipped dependency). Existing package-only timeout evidence stays retained;
no production repair, vendor-host UI, native-window or hardware claim.

Next: recording emission seam plus a representative existing-writer latency
probe before selecting synchronous interactive composition versus a worker.
Do not widen the attached client's5s deadline or silently turn display rows into
a recording. Final feature integration gate remains pending for this batch.

## WT4b recording checkpoint scope

One finite managed recording from Start, through the existing fixture's three
emission sites, to the existing private-v1 writer and immutable application
reader. No second simulation, copied display history, new storage encoding,
physical capture, replay execution or indefinite capture. The fixture exposes
only transmit/lifecycle callbacks; it never depends on a file adapter.

Before adding desktop/API controls, run the real writer at the most demanding
supported one-second step:10ms cyclic command plus10ms status and500ms heartbeat.
Measure drain latency separately from deterministic virtual time. Preserve the
5s attached-client deadline; a slow/uncertain call is never automatically
repeated. If this bounded synchronous path is unsuitable, stop its integration
and select a worker explicitly rather than hide latency behind larger timeouts.

Application checkpoint acceptance: a new recorded run begins before any fact;
all command/status/heartbeat emissions use managed admission; start failure
leaves Ready; a recording failure latches and cannot produce a clean Save.
Stop freezes the engine independently from finalization. One saved/reopened
trace must equal original typed journal facts, including raw sequence/time and
non-frame facts after the64-row display window evicts observations. Invalid
startup/foreign handles and a damaged artifact refuse or expose only a verified
unclean prefix. No whole-scheduler/plant rollback is promised after a failed
Advance. Profile identity must remain `motor-target-v1`, not `motor-v1`.

Start stages a fresh scenario and recorder until both create and initial drain
succeed; only then install Running. A failed initial drain leaves Ready without
that contaminated journal, retains the failed artifact and cannot overwrite it.
A failed later callback latches recording/engine failure while preserving the
admitted original prefix; no early return may silently drop it or claim rollback.
Unsuccessful Save remains failed even if the filesystem obstruction is removed;
Stop still freezes independently. Reopen must refuse an unreadable artifact or
return the existing reader's verified unclean prefix, never relabel it clean.

Retained artifact handles and reader cursors are application-owned and bounded;
AI clients choose owned IDs, not filesystem paths. First reopen is same-process,
as in the existing finite recording workspace. Files persist, but restart
catalog/import and automatic deletion/retention are separate follow-ups. Host
storage binding, native controls and API inspection use this same application
owner; do not ship a working-looking UI before those boundaries compose.

| Boundary | Evidence | Failure / non-claim |
| --- | --- | --- |
| Fixture→managed coordinator | Actual cyclic command/status/heartbeat callback, original typed journal order | Callback rejection propagates; no direct-TX fallback or tick rollback |
| Coordinator→local writer→reader | Actual typed fact equality beyond display eviction, profile identity and clean/prefix disposition | No JSON-report export; writer failure cannot finalize; no universal power-loss claim |
| Interactive owner→storage | Start/advance/drain/Stop/Save lifecycle and representative worst-step latency | Start remains Ready on failure; Stop is not Save; slow replies remain uncertain |
| UI/API→shared recording owner | Same explicit run/revision/owned artifact selection and immutable reader pages | No AI-selected paths, hidden engine or additional physical authority |

### Measured integration gate / lower-level checkpoint

The real maximum-rate1000ms probe emitted202 observations/809 typed facts;
draining808 new facts took4293ms (whole engine+drain4296ms) on this Mac. This is
one local measurement, not a throughput guarantee. It leaves insufficient margin
below the existing attached-client5s deadline. **Do not wire synchronous storage
under the shared request lock.** The user has been asked to approve extending
WT4b with bounded background jobs/progress rather than widening timeouts. Save
and reopen timings are also collected at the small probe size; maximum-history
reader latency remains unproven. No worker design is selected/implemented yet.

The reusable finite lower-level checkpoint adds explicit `start_recorded` and
`save_recording` to the existing interactive session, with real managed callbacks,
staged startup, failure latch and private-v1 profile2. Ordinary `start()` remains
in-memory and all existing shared-owner/tool behavior stays unchanged. Original
typed journal equality, beyond-window persisted observations and startup/partial
write/Save failure contracts are the focused acceptance. This is **not** a
desktop recording workflow, managed catalog, background writer or AI recording
tool. AI/API impact is an explicit bounded deferral under WT4b: shared job/handle
controls, same-reader pages and native parity remain missing acceptance.

Named review: original emission→writer→reader identity/finalization truth.
The two startup/partial-Advance findings are closed against this lower-level
diff and regressions; no remaining actionable P1/P2 in that reviewed scope.
Existing direct fixture timing and physical permissions are unchanged.

### Focused receipt / resume

- Modern adapter checkpoint: `6c20732`. Three modern contracts, ten existing
  protocol/shared/bridge contracts, strict adapter all-target lint, current
  official dual-era SDK composition and Markdown/diff checks pass.
- Recording fixture:22 executable tests, doctests and strict all-target lint
  pass, including the two new managed-emission tests. Application:21 unit,
  three existing interactive, four existing recording-analysis and five managed
  recording contracts pass. The latter includes actual cyclic interactive
  Start/input/100ms/Stop/Save→application reader:five commands, target600/actual8,
  25 typed facts, original status link and persisted target-fixture profile.
- Local storage:47 unit tests pass, including distinct profile roundtrip and a
  CRC-valid cross-profile metadata replacement invalidating an opened reader.
  Strict application/fixture/storage all-target lint and the final new-contract
  lint pass; formatting and Markdown/diff checks pass.
- Added measurement fields repeat the probe, not the whole gate:3571ms drain,
  9ms Save and50ms reopen at809 facts. This does not erase the earlier4293ms
  drain or establish maximum-history/slow-storage latency. No deadlines widened.
- Logs: `target/cansim/managed-emission-{red,green,lint}.log`,
  `managed-motor-{session-red,profile-red,session-green,final-contract,storage,lint,contract-lint,latency,latency-final,docs}.log`.
  The first new startup-failure assertion expected a recoverable prefix while
  an injected unreadable chunk-directory was still present. The existing reader
  correctly refused it. The test now asserts that refusal, removes only its
  obstruction and then verifies the unclean prefix; reader error behavior was
  not weakened.

This is a focused-verified internal checkpoint, **not** completed WT4b or a new
passed full integration gate. User HIL edits remain untouched. No app/server,
hardware, push or merge action. Resume by inspecting Git/current-work and the
user's background-job decision. If approved, define bounded job identity,
admission/revision/uncertain-reply behavior and Stop versus save completion, then
TDD the worker/managed-handle application boundary before UI/MCP integration.
Run the full relevant core/native/frontend gate once that feature completes.

## Approved background extension — 2026-10-27

User explicitly approves background jobs with progress. Continue from49ab7dc
on the same demo branch. The app/dev server are absent at preflight; preserve
the three unrelated HIL edits. No hardware, push or merge authority changes.

Use a small application `BackgroundVirtualWorkspace` facade around the existing
`SharedVirtualWorkspace`, not another engine or writer format. UI and the
enabled desktop MCP bridge share this exact facade. An admitted storage-bound
operation temporarily moves its sole engine owner to one worker; short reads
return the last settled snapshot plus explicit in-flight job/progress. File I/O
never holds the facade's request mutex. The old synchronous standalone/shared
constructors remain compatible and have no managed recording root by default.

- At most one active job, no waiting-command queue and no automatic retry.
  Competing controls/replacement/Stop refuse Busy until completion; Stop is not
  preemption of an OS write. UI shows that limitation rather than a false Stop.
- Mutation admission requires exact current instance/session/revision under the
  same grant check. Reserve a revision at admission, another at completion;
  pending snapshots cannot be mistaken for completed engine evidence. A lost
  admission reply is recovered by inspection/job ID, never repeated blindly.
- Host binds a future-run storage root; clients select no paths. Native Start
  records by default after that binding. Unconfigured standalone stays memory
  only. Creation is create-new, with at most8 retained attempt handles; no
  automatic file deletion or eviction. New run retains prior artifacts/prefixes.
- Stop freezes; explicit Save finalizes a healthy stopped/completed recording.
  Start/action/Advance/Save run off the request lock when storage-bound. Failed
  creation/drain/Save and panic remain failed; no fallback or synthetic success.
- Keep at most16 job results and4 immutable recording inspections. Read-only
  recording Open/range jobs use the same application reader and profile checks;
  pages contain at most256 original typed facts. Saved/prefix disposition,
  fixture decoding/raw links and uncertainty remain separate. No runtime replay.
- Progress reports completed managed fact writes where available, otherwise a
  named stage—not invented percentages. Read-only jobs change bounded inspection
  metadata, never virtual time, control permission or source data. Revocation
  prevents new admission; an already admitted job may finish, like prior tools.
  Client EOF/view unmount do not cancel, Stop or finalize. Process exit can leave
  a recoverable unclean prefix; no universal crash/hung-filesystem guarantee.

AI/API impact: same runtime/job/recording handles and reader pages delivered to
native UI and MCP together, including descriptions, guide/example and bounded
invalid/stale/readonly/busy/revocation cases. No optional MCP task protocol is
advertised: these are explicit Cansim application jobs with passive status tools.

Acceptance adds blocked-worker tests proving current/inspect/revocation remain
responsive, no duplicate/queued mutation or owner replacement, truthful pending
versus completed revisions, spawn/panic/failure ownership, and real recorded
Start→Advance→Stop→Save→read composition with raw equality. The same native DTO
must drive frontend progress/disabled controls and an actual attached SDK must
see the same owner/job/results. One named adversarial review owns job admission,
owner handoff/revocation and terminal truth; close its findings once. Final core,
native and reference frontend gates run at completed feature boundary.

### Implemented boundary and focused acceptance

The extension is implemented across application, native UI and attached MCP.
The single owner moves in a recoverable parcel; spawn failure, caught panic,
disconnected completion and foreign scope preserve original evidence and inhibit
control. Admission returns a frozen pending receipt, then inspection exposes
live write counters. Partial-Advance failure returns the same faulted engine,
its actual partial clock/raw prefix and9 confirmed facts; clean Save refuses.
Five deterministic worker and seven real storage integration tests pass.

Native DTO composition records Start/action/100ms/Stop/Save and reopens9 typed
facts, including raw8 status with target750/model10. Only dynamic owner identity
is normalized in the committed fixture; the real React consumer renders the
same pending/completed revisions, clocks, bytes and raw links. Compact progress,
Busy controls, lost-reply recovery, immutable paging and historical selection
are covered without generated display rows becoming recording truth.

Official MCP client2.4.0 uses the actual stdio→private bridge→same background
owner for cyclic Start/action/100ms/Stop/Save/reopen:five commands, target600/
model8 and25 original typed facts. Native/application revision and virtual time
remain equal. A256-fact response with text plus structured content fits the
unchanged262144-byte reply limit. Existing legacy/synchronous catalogues remain
compatible; no optional MCP task capability or additional physical authority.

One parallel socket run timed out during a newly enabled bridge Hello, before
reader projection. A filtered diagnostic passed; phase-specific transport error
prefixes were added, with no deadline widening or automatic retry. Cause remains
unknown. This does not erase earlier subprocess startup timeouts recorded above.

Named implementation review: **single-owner handoff, admission/revocation and
terminal truth** — PASS, no actionable P1/P2. The admission-counter race found
during native fixture composition has a deterministic0→live19 regression and a
frozen-receipt repair; the review includes that final code. An older shell test
loader initially missed the new real recording component; updating that loader
fixes composition without a production stub or behavior workaround.

### Final gate collection / limits

Final frozen-tree receipts PASS:

- Core: `target/cansim/validation/1793106429560641000-10952-0/receipt.tsv`,
  786 Rust tests/doctests, format/strict lint and280 Markdown files;47m24s.
  Continued after the10-minute reassessment because the recording/concurrency
  feature requires this integration gate. No runtime deadline was changed.
- Native: `target/cansim/validation/1793106430503730000-11016-0/receipt.tsv`,
  all107 tests and strict all-target Clippy.
- Reference frontend: `target/cansim/validation/1793106469531749000-11081-0/receipt.tsv`,
  clean install, TypeScript/Vite build and full regression aggregate.

All three final receipts report unchanged sampled Git state. The following
receipt-only docs updates receive Markdown/diff checks, not another runtime
gate. Native visual acceptance remains pending the locked Mac; that limitation
does not invalidate automated DTO/React or SDK evidence and is not called a
window walkthrough. No app/server/hardware action occurred.

Use ignored `target/cansim/background-final-{core,native,frontend}.log` and their
referenced validation receipt directories for the final status at this boundary.
An initial core precheck failed on native formatting; formatting is corrected.
The initial frontend aggregate exposed the loader gap above; focused shell
composition now passes. Native tests/lint pass, but that first wrapper rejects
its changed Git snapshot while documentation was being updated. No failed or
unfinished wrapper is a passing gate; final frozen-tree runs are collected
after source/docs settle. Native visual check is pending Mac unlock and no
native app/server has been launched for this extension yet.

Storage uses only Settings' effective directory, not physical segment-size
policies. Attempts/inspections are process-owned and finite; no close/forget,
restart discovery/import, artifact deletion, representative maximum-history
reader load or hung-filesystem cancellation is implemented. This is manual
finite virtual time, not real-time pacing, replay, HIL/servo acceptance or a
fix for incident#86. User HIL edits, physical permissions and the unmerged
demo-branch exception remain unchanged. Next after software acceptance is the
separately scoped physical servo/debugger preflight, not automatic transmission.

### User-requested efficiency follow-up

Recording implementation checkpoint: `1d5b67c`. The user then requests a harness
update preferring GPT-6.1 Terra over routine Astra use. The harness now records
that working preference, explicit escalation, compact fresh-context delegation
only when authorized, unchanged quality/safety gates and honest usage telemetry.
It makes no universal quality-equivalence or account-quota claim. Docs-only
validation is Markdown/diff checking; no runtime suite or further agent review
is needed. Model routing does not alter skill selection or action authority:
diagnosis still cannot repair, absent HIL confirmation still blocks hardware,
and a guide edit still uses the narrow documentation lane. No app settings,
running model, hardware, push or merge is changed by a repository instruction.

### Native acceptance and integration approval — 2026-10-27

User unlocks the Mac and authorizes merging the software milestone before
dockable/UI work and a later real servo workspace demonstration. This explicitly
supersedes the older demo-ready-before-main hold, not physical safety gates.

Fresh native development build `c1f0cbf` passes Open example→Start→direction_1→
Advance100ms→Stop→Save→Open owned recording. Visible jobs progress through
writing/complete at1/5/9 facts, with controls disabled while busy. Save reports9
finalized facts; the immutable `motor-target-v1` reader displays original raw4
command at0ns (`0x100`, `ee 02 01`) and raw8 status at100000000ns (`0x101`,
`0a 00 ee 02 03 00 64 00`), target750/model10. Compact controls and collapsible
evidence are legible at the tested window size. Screenshots are ignored local
`target/cansim/virtual-recording-native-{controls,walkthrough}.png`.

The first CUA app selection launched an older installed bundle; its virtual run
was stopped and it was closed, excluded from acceptance. The actual acceptance
uses a temporary app bundle containing the exact freshly built development
executable and local development URL. Owned app/server are now closed. No port,
hardware control, firmware or AI grant was touched. Other OS/native scale/load
profiles and physical-servo behavior remain unverified.

Fresh remote main remains tested base `0ef2118`. Final scope audit contains no
new firmware rewrite or binary capture artifacts. Unrelated HIL files are not
staged. Only documentation receipts follow the gated implementation; run the
Markdown/diff check, not another full unchanged runtime suite. Preserve known
startup/Hello timeout caveats in the PR and leave incident#86 open.
