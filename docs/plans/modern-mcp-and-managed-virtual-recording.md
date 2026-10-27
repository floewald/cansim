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
