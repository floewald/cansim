# Guarded v2 optional whole-attempt trace attachment

Base `206c717` (PR #63); branch `codex/guarded-v2-full-trace`. Continue the
agreed demo batch, software only. Panel/CAPL design remains open and deferred.

## Outcome

Attach the existing finite recorder worker to the established guarded worker,
not another source or the display cache. Require a fresh accepting recorder
with declared source/origin matching required audit, and no prior command.
The caller preflights storage before opening the source. Attachment feeds the
retained bootstrap/Ready prefix and every later settled original record.
Full trace and mandatory compact audit retain independent health/lifetimes.

Keep the current whole-attempt schema and limits. Explicit trace admission
close is nonblocking, closes only optional submission, and leaves a recoverable
**unfinalized prefix**; it cannot later claim a complete whole-attempt file.
Successful finish instead needs source close/join and its exact whole receipt.
This does not implement arbitrary recording intervals, live restart/reattach,
indefinite storage, native/UI/setup changes or physical access.

## Acceptance and evidence

| Boundary | Evidence / near miss | Non-claim |
| --- | --- | --- |
| Original source → optional storage | Existing actual-C full guarded cycle → real audit + real stream → independent reopen, exact whole receipt despite display eviction | Hardware, power-loss guarantee, representative load |
| Recorder admission → source/control | Blocked/failed/overflowed sink or explicit optional close leaves intake, command audit and protocol-valid control independent; no storage joins on source worker | Finalized mid-session intervals |
| Start identity/lifecycle | Wrong/unknown source, nonfresh recorder, prior command refuse; source closes before any rejected recorder destructor can join | Device identity certificate or new opener |
| Close/unwind → finalizers | Source and outer reservation close/join before either storage join; source panic/trace close prevents false finish; audit can still finish independently | Abort, hung OS or actuator stop |

Use focused red-first contracts at existing worker/owner seams. One targeted
review checks source identity, original-prefix ordering and source-before-sink
destruction (including early error/spawn/unwind). Then one relevant workspace
gate; no unchanged frontend or firmware suites. Native binding follows after
integration; no fresh HIL authorization is implied.

## Checkpoint

- [x] Focused contracts and implementation.
- [x] Review and final gate.
- [x] Integration, main sync and exact next action.

Focused evidence: 18 guarded-background contracts and eight recorder-worker
contracts pass. Actual C-produced peer replies and real audit/stream files
cover whole-prefix equality, display eviction, explicit/late admission close,
blocked/failing/overflow storage, unknown/used/closed/post-command refusal and
source-panic/rejected-attachment lifetime ordering. Initial API contracts failed
before implementation. No source opener, firmware, native or hardware change.

Targeted review closed three P2 findings: clock-panic source retention,
finalized-empty sink freshness and failed-spawn outer-reservation lifetime.
Clock and finalized-empty regressions failed before repair; private injected
spawn failure proves source/lease release while optional storage remains
blocked. Closure takes the source before calling the clock; a startup-owned
guard closes raw resources and releases its lease before storage destruction.
The returned worker result retains the outer lease until explicit source join.
Final review PASS, no remaining actionable finding. A test race was corrected
by waiting for actual lease reclaim, rather than assuming Port Drop acknowledged
the later reservation release.

Implementation checkpoint `026ab62`: `cargo xtask check` PASS (610 Rust tests,
format/lint and 209 Markdown files), log
`/tmp/cansim-guarded-trace-final.log`. The final test-barrier-only correction has
38 focused owner/background/recorder contracts, the injected-spawn unit check,
application all-target Clippy and format checks; production code is unchanged
by that correction. Later receipts are docs-only. No frontend/firmware suite
was rerun because those sources are unchanged. Native, Windows/Linux runtime,
sustained load, flash and physical CAN/servo behavior remain unverified here.

PR #64 integrated at `80f5b0a`; local main fast-forwarded and its tree matched
reviewed `f4aaa94`. Continue explicit guarded serial binding, not another
recording/command owner. Native setup/control/monitor and fresh HIL follow.
