# Python-defined motor workspace — first tracer

Status: user-approved direction and bounded implementation plan, 2026-10-24.
WT1/WT2 implementation on `codex/servo-workspace-demo`. The user now
requests keeping the work on a branch until the workspace is demo-ready, with
the servo as the eventual demonstration. This explicitly supersedes the prior
closeout-first integration gate: one expanded demo outcome carries the local
documentation checkpoint `ca03b7a`, based on synchronized `main`/`origin/main`
`0ef2118`. The old closeout pointer remains preserved; no stacked feature PR,
diagnostic-branch merge, push or merge to main. Keep verified local checkpoints
on this one branch; do not merge merely because a virtual checkpoint finishes.
The separately gated WT3 remains pending. This plan is the resumption point
in the [backlog](../backlog.md).

## Related desktop dependency repair — 2026-10-25

The user authorizes the small demo-readiness dependency repair while the
gateway investigation waits for ESP-Prog-2 delivery. Keep this related repair
on the existing unmerged demo branch, starting at `042c09e`; no push/merge,
hardware operation, SPI implementation, runtime migration or broad update.

Acceptance: reproduce the locked development-dependency audit findings; reject
the malicious indexed-source-map offset with the real installed consumer while
preserving ordinary decoding; update only the affected packages and necessary
dependency closure; pass reference Node/npm clean install, production build,
full browserless frontend aggregate, fresh audit and Markdown/diff checks.
Inspect dependency/lockfile drift and preserve the loopback-only dev server.
No security-completeness, native-window, other-OS, HIL or watchdog-fix claim.
The downloaded reference runtime and aggregate log stay under ignored
`target/cansim/frontend-advisory-Go7Ma9/`.

Checkpoint: reference Node24.21.0/npm11.19.0, downloaded from nodejs.org;
archive SHA256 matches its official SHASUMS256.txt
(`bed7eea5325e1108f32ce5228ddd6a5f0f08a499ee42aa7442aea583702f6057`).
The initial lockfile audit confirms two high-severity affected packages:
Vite7.3.6 and source-map-js1.2.1. The corrected valid-map regression passes on
the old consumer, then its oversized-offset assertion fails with "Missing
expected exception" before the repair. Constructor-only rejection does not
execute the expensive generator expansion.

The only resolved-package changes are Vite7.3.6->7.3.7 and
source-map-js1.2.1->1.2.2. The direct Vite lower bound is now `^7.3.7`;
source-map-js remains transitive through PostCSS. Both are development
dependencies; no direct application-source consumer was found. This narrows
the observed exposure to build/development tooling, not a proof that hostile
inputs cannot reach it. The Vite dev server remains loopback-only, and Windows
editor paths are not exercised on this Mac. Upstream references:
[source-map fix](https://github.com/7rulnik/source-map-js/pull/79),
[Vite affected/patched versions](https://github.com/advisories/GHSA-587h-7wmj-h5pm).

Reference clean `npm ci`, focused `test:tooling`, production build and full
`test:frontend` aggregate pass. Fresh `npm audit --json` and
`npm audit --omit=dev --json` both report zero known vulnerabilities. Existing
esbuild/fsevents install-script approval warnings remain; no approval policy
or global runtime was changed. Aggregate output is `frontend.log` in the
ignored directory above. One targeted read-only dependency/regression review
returns PASS, no actionable findings. Markdown/diff validation completes this
checkpoint; no Rust behavior changed, so no unrelated full Rust gate is added.

This is a local demo-readiness repair, not incident#86 closure, SPI support or
hardware acceptance. No new source connection, flash, reset or actuator action.
Next software priority is the representative recording/session acceptance
already queued below; do not rebuild the existing storage or workspace panel.

## Outcome and scope

An engineer edits a small Python definition in any editor, explicitly generates
a saved Cansim workspace, validates it, then runs one named virtual motor action
through the existing Rust target-position fixture. A configured status period
changes native execution; the report distinguishes requested target from
ECU-reported simulated position and links those values to actual virtual frames.

This is the first technical tracer, not a complete desktop authoring workflow.
WT2 adds a reusable rendered panel and desktop workspace; WT3 separately binds
the existing guarded physical profile and its actuator preflight. Neither
editor installation nor hardware is a prerequisite for WT1 development/tests.

## Decisions carried forward from discussion/review

- Python is a **definition/code-generation frontend**, not the execution loop.
  Use normal Python execution during explicit generation, not a Python-to-Rust
  compiler, embedded interpreter or runtime Python callbacks. The initial
  generator should use the standard library and a tiny supported vocabulary.
- Generate an inert, bounded, versioned Cansim-owned document. A native reader
  validates it into application-owned types before creating any run. Running
  an already-generated workspace does not execute Python.
- Generation is explicit: do not execute project Python on open/import. It is
  trusted local code, not sandboxed by the fact that it generates definitions.
- Use one execution definition, not competing editor/Python runtimes. Generated
  files are labeled; do not promise to reconstruct arbitrary Python from GUI
  edits. Never overwrite user code with scaffolding generation.
- Reuse `motor-target-v1`, not the older direction/speed `motor-v1` fixture.
  Keep its strict standard Classic-CAN identities and tick units; do not call
  `0..=1000` ticks degrees or physical shaft feedback.
- Rust remains the single engine/clock. C/Rust custom models and external
  generated models are later boundary tracers, not selectable loaders now.

## WT1 implementation boundary

Keep the first saved profile deliberately narrow: workspace identity/name,
explicit virtual `motor-target-v1` profile/version, a supported status-publication
period and two named fixed-target actions with validated tick values. No port,
hardware mode, arbitrary CAN sender, callback, import path, expression language
or general project topology is accepted by this profile. Unknown fields and
unsupported versions fail closed rather than being ignored.

The shared local-workspace adapter handles bounded file reading; application types
own semantic validation and action selection. The application uses the real
fixture/scenario, whose strict codec and one session scheduler own execution.
Do not route raw frame choices or physical adapter handles into Python.

Expose the status period through a checked fixture configuration preserving
existing default behavior and tests. Keep the plant tick at 10 ms and heartbeat
at its existing 500 ms. Select conservative period/duration/action-count/file
bounds in the implementation; document their units and near misses. WT1 selects
16 KiB input, exactly two actions, 10..1000 ms status in 10 ms steps and
1..60000 ms finite duration. No
unbounded run, journal or live display is introduced by this finite tracer.

The first command-line operations are validate and finite run with an explicit
named action and virtual duration. Use the existing CLI conventions. Invalid
input must fail before scenario creation/advancement, with field paths and
actionable detail. Source-to-generated line maps are later improvements; do
not claim them from ordinary JSON field errors.

## Scheduling and lifecycle

Preserve [ADR 0009](../adr/0009-session-owned-virtual-scheduler.md): one virtual
clock, Input -> Plant -> Publish phases and no-drift recurring deadlines. The
existing target fixture receives a command and applies it at the next strictly
future 10 ms plant tick. Retain that command instead of requiring retransmission.
Do not schedule earlier-phase work at the same timestamp, silently discard a
command, or add an arbitrary nanosecond to bypass the guard.

Each finite run creates fresh state and ends at the requested virtual instant;
the report remains historical. Opening/validating a workspace starts no run.
The run command selects the named action before execution. Native Start/Stop,
interactive action admission, reset and independent passive snapshots belong
to WT2; do not label this completed finite report a live controllable session.

## Evidence matrix and review

| Claim / boundary | Focused evidence and closest near miss | Still unproven |
| --- | --- | --- |
| Python producer -> saved definition -> native reader | Generate the real example in a temporary directory; read it with the real CLI/application consumer. Reject unsupported version, unknown/duplicate fields, duplicate/unknown action and out-of-range values. | Arbitrary user Python safety, full project/import support. |
| Validated period -> real fixture scheduler | Status frame timestamps follow changed period without drift across a large finite advance; default fixture output unchanged. Reject zero/unsupported period before execution. | Host pacing, arbitration, physical CAN timing. |
| Named action -> command codec -> ECU -> status | Actual target command produces a later strict-decoded status with separate target/actual position. Boundary command/tick order and invalid action produce explicit outcomes. | Native panel behavior and servo motion. |
| Repeatability and bounded lifetime | Same generated definition/action/duration yields equal ordered observations/values; a second run starts from fresh state. Reject oversized document/excessive duration before run creation. | Long-running recording or memory/load acceptance. |

Use TDD at the fixture/application boundary before behavior changes, then a
thin CLI composition test. Run focused tests and `git diff --check` during the
checkpoint; `cargo xtask check` once at the completed feature boundary. Python
generation must participate in a documented explicit composition check, not
silently disappear from verification when Python is unavailable. Report that
check as blocked if its interpreter is missing; no cross-OS packaging claim.

One targeted adversarial delivery review checks producer/consumer disagreement,
wrong fixture/units, sampled ordering and accidental execution/authority. Stop
after resolving concrete findings; do not repeat the three-role broad design
review. Required instructions remain the [harness](../engineering/harness.md),
[simulation contract](../architecture/simulation-contract.md) and
[target fixture](../fixtures/motor-target-v1.md).

Planning-only delivery check: the read-only product reviewer checked the actual
backlog/contract/plan diff and found one stale "no language selected" sentence;
it is corrected to distinguish Python generation from undecided runtime
extensions. Documentation/link and whitespace gates pass. This is not the
later WT1 implementation/test review or evidence that WT1 exists.

## Non-goals and next slices

No physical open/flash/transmission, servo actuation, generic active rest-bus
permission, Python control callbacks, general C ABI/plugin loader, MATLAB
importer, own language/compiler, drag-and-drop designer, VS Code extension,
embedded IDE, RAG service, full DBC support or hard-real-time claim.

WT2 consumes the same saved definition and real application actions to render
the small panel. Document any extension to panel bindings in that slice rather
than reserving unused schema fields now. WT3 uses the separately reviewed
[measurement policy](../architecture/measurement-run-policy.md) and
[servo preflight](../../hil/docs/servo-actuator-preflight.md); virtual success
does not grant physical permission or prove shaft position. Continuous-recording
acceptance remains the next independent backlog priority after a useful virtual
workspace/panel, not blocked on later editor or plugin work.

## WT1 checkpoint — local implementation

The checked fixture constructor, validated application definition/finite runner,
strict local JSON adapter/CLI and explicit standard-library Python example are
implemented on the demo branch. See the [user walkthrough and narrow reference](../user-guide/motor-workspace.md).
WT2 desktop panel/session control is recorded below; WT3 physical binding remains
unimplemented.

Red-first evidence: missing fixture/application APIs and unsupported CLI command
failed before implementation. Focused application tests pass (4), including the
maximum 60 s virtual run; fixture tests pass (16); CLI composition passes (4),
including actual Python generation, overwrite refusal, strict near misses and
linked native observations. These are virtual-only checks, not physical time.

The targeted runtime reviewer found one special-file ordering defect: metadata
was checked after open. A local FIFO regression first timed out, then passed
after rejecting nonregular paths/symlinks before open and retaining the
descriptor check. The reviewer closed the finding against the stated
non-adversarial local-file contract; concurrent path replacement is not claimed
safe. No physical file/device was opened by that regression.

WT1 is a verified local checkpoint, not the complete demo/merge boundary.
`cargo xtask report core` completed formatting and strict all-target Clippy,
then entered the broad test suite. It was deliberately interrupted after
460098 ms to reserve the full gate for the expanded demo outcome; its receipt
is **failed/incomplete, not a pass**. There was no assertion failure in that
run before interruption. Original log/receipt:
`target/cansim/validation/1792856249780645000-45812-0/`.
Focused 4 application + 4 CLI + 16 fixture tests pass. Final full core/native/
frontend gates remain due at the affected completed demo boundary.

The documented explicit generation/validate/run path also passes at
`target/cansim/workspace-example-QN4yiJ/bench.json`:20 ms publication,
100 ms virtual duration, one command and five statuses at20/40/60/80/100 ms;
reported actual2/4/6/8/10 ticks versus target750. No hardware was involved.

WT2 below is the next local checkpoint on this same unmerged branch. Do not
merge/push or claim physical demo readiness from virtual software evidence.

## WT2 — interactive virtual panel checkpoint

Scope: open the existing saved WT1 definition in Bench, explicitly Start a
fresh virtual run, select either named fixed target, Advance100 ms, inspect
requested target versus raw-linked reported position/status, Stop, and create
a new run. This first panel uses **manual virtual stepping**, not a background
pacer or a UI timer. Merely rendering, refreshing or hiding it cannot advance
time, transmit, start Python or close a running session. Labels state this.

The application owns the lifecycle and real fixture. Stop freezes history and
refuses further commands/advancement; a new run creates fresh state. Retain the
60 s virtual-time cap and add a 256-command/run cap so repeated clicks at one
timestamp cannot grow history indefinitely. Native snapshots expose the last64
logical observations with exact display omissions and the latest raw-linked
status separately. No received status exists before publication; do not display
the requested target or internal plant state as received feedback.

CLI and native share one coarse local-workspace adapter for the versioned file
reader, avoiding duplicate permissive JSON parsers. Native file I/O runs outside
the session mutex; a running session cannot be replaced on load/reset. Owned
canonical decimal tokens reject stale session commands and reads after reload
or New run. The frontend serializes explicit actions, rejects mismatched/late
replies and performs no mount/unmount lifecycle mutation. Browser preview
refuses these commands. Explicit passive current-owner recovery restores
presentation after a lost replacement reply/webview reload; ordinary token
checks remain strict. Uncertain replies inhibit new input until Refresh/recovery.
No file editing, general panel schema or saved live
state is introduced: the two-action built-in renderer consumes WT1's definition.

| Boundary / claim | Smallest check and near miss | Still unproven |
| --- | --- | --- |
| Definition -> interactive model | Start/action/advance/stop/new-state tests using the actual fixture; stopped/unknown/excessive actions preserve state. Reverse toward a lower target in the same run, not by restarting at0. | Host pacing, physical motion. |
| Shared file reader -> native owned session | Open actual Python-generated JSON via the shared strict reader; passive snapshots do not change time. Unknown token, running replacement and invalid file leave the old session intact. | Native window/file-dialog experience; adversarial filesystem sandbox. |
| Native DTO -> panel | Real native-serialized Ready/100 ms golden checked in Rust and consumed by the real component; controlled missing/mismatched replies, lost-token recovery, double/stale actions and intent/status/omission labels. | Native window, physical use and live timing. |

Use TDD, then one targeted lifecycle/producer-consumer review of the actual
diff before final checks. Inner checks are the new application contract, focused
native module tests and new browserless panel test. At the completed WT2 boundary
run strict affected Rust lint, frontend install/build/aggregate and documentation
checks. The complete core gate remains required before the demo/main integration;
do not repeatedly run the full repository suite for each intermediate checkpoint.
No hardware open, firmware mutation, physical command or push/merge is authorized.

### WT2 software checkpoint — 2026-10-24

Implemented application session, shared strict file adapter, native owned
commands/bundled example and Bench panel. Red-first application/session and
frontend checks precede implementation. The actual JSON boundary test exposed
extra fields ignored on no-argument serde unit variants; empty struct variants
now reject them. The targeted lifecycle reviewer found lost replacement replies
could strand the old token. Passive explicit current-owner recovery plus
lost-New-run/reload regressions close that P2; reviewer independently confirms
the browserless test and producer-fixture consumption. No second design review.

Evidence:3 interactive application tests,3 native tests and4 shared-reader CLI
composition tests pass. Native tests use actual Python generation and the real
fixture/serializer. Node24.21.0/npm11.19.0 lockfile install, TypeScript/Vite build
and full fail-fast frontend aggregate pass, as does affected all-target strict
Clippy (application/local adapter/CLI/desktop). Docs/whitespace gate accompanies
the checkpoint. The full Rust-core gate interrupted at WT1 remains incomplete;
it is still due before demo/main integration, not silently relabelled passed.

Install audit reports two high-severity findings in existing development
dependencies (`vite`, `source-map-js`); `npm audit --omit=dev` reports0. No
dependency/lockfile repair is included here. Resolve in a separately reviewed
tooling patch before promoting/distributing a draft or exposing the dev server.
At that software checkpoint, native-window walkthrough, other OS runtime,
pacing/load and physical servo acceptance remained unproven. The bounded macOS
walkthrough below adds native visual evidence only. HIL is untouched. No push
or merge.

Next: native-window walkthrough of **Bench → Open example**, then WT3's explicit
guarded workspace/action binding and fresh actuator preflight. The version1
definition remains virtual-only; do not silently retarget its buttons to ESPs.
Continue related software on this branch; physical actions need fresh authority.

Local feature commit: `b49bf1d`. Native walkthrough was attempted only as a
read-only surface-availability check: the Mac is locked, so native applications
are inaccessible. No launch/unlock/UI operation or hardware action was attempted.
Manual unlock is the next external prerequisite; software evidence above is
not relabelled native-window acceptance. Main remains unchanged.

### WT2 native visual walkthrough — 2026-10-24

The user unlocked the Mac. The registered app initially resolved to an old
Oct17 bundle with the Bench placeholder; it was not used as WT2 evidence.
Built the current clean source at `a0c56c5` with Node24.21.0/npm11.19.0:
`npm run tauri -- build --debug --bundles app`. Frontend and macOS debug bundle
build pass. Used the exact rebuilt local bundle at
`target/debug/bundle/macos/Cansim.app`; executable SHA256
`e023f2448002a5f4618e39704471593447a6fb05bedb7afa8b550e01e0536548`.
Environment: macOS26.6.2, build25G83. This is a local debug app, not a packaged
distribution/release or another-platform claim.

Observed through the real native window/accessibility and screenshots:

- Bench → Open example produces Ready at0 ms, zero observations and no received
  status; target/Advance/Stop are disabled. Start leaves time0.
- Target750 changes requested input only. Advance100 ms yields reported
  actual10/target750, status raw#7 and `0a 00 ee 02 03 00 64 00` at100 ms.
- Refresh and Settings → Back preserve the running session at100 ms.
- Stop freezes100 ms and disables target/Advance. New run changes token1→2,
  Ready at0 with empty history and no received status.
- Open generated workspace reads the actual earlier Python output
  `target/cansim/workspace-example-QN4yiJ/bench.json`, not Python itself. Run3
  reports the selected20 ms period. One100 ms advance shows five status rows
  at20/40/60/80/100 ms, actual2/4/6/8/10, plus command raw#3.
- The second target250 at100 ms leaves reported target750/actual10 until
  Advance. At200 ms reported actual20/target250 links raw#47. The visible
  table contains12 observations: two commands and ten20 ms statuses.
- Left the native app open in Bench, run3 **Stopped at200 ms**. No physical
  tool was visited, no serial connection/control/flash/servo action occurred;
  pre-existing development processes were not terminated.

Visual labels/controls/table are readable and scrollable in the tested native
window. Caveat: after returning from Settings the automation accessibility
tree omitted the visible Bench contents. Screenshot-guided interactions still
worked and verified native results. Cause and screen-reader behavior are not
established; retain this as a native accessibility follow-up, not a functional
session failure or fully passed accessibility acceptance. Passive current-owner
recovery/lost-reply cases remain the automated software evidence, not manually
injected failures in this walkthrough.

Next: WT3 explicit guarded workspace binding and fresh actuator preflight.
Full core, physical demo, load/pacing and Windows/Linux runtime remain pending.
No source behavior changed, no push/merge, main remains unchanged.

## WT3a — named workspace actions on the existing disconnected-actuator bench

Next bounded software outcome: explicitly bind a saved version1 virtual
definition's two fixed targets to an already selected guarded-v2 attempt in
Operate. This is a copied action map, **not** retargeting the virtual run or
changing the saved file's mode. It opens no connection, arms nothing and creates
no new sender. The existing explicit isolated/servo-disconnected Connect,
selection token, required audit, one-use grant and one-cycle limit remain.

Application owns the immutable named-target map. Native reads the same strict
bounded file outside the owner lock, then checks the exact displayed physical
attempt/selection again. Bind once, only while healthy and before Arm/pending
commands; stale/closed/started attempts refuse without replacing evidence.
After binding, native numeric-target submission is refused: named dispatch
resolves inside the native owner, never by trusting target bytes from the UI.
Arm/Disarm/cancel remain existing operations; names do not grant authority.
No file IO, binding or dispatch occurs on mount/navigation/poll.

UI exposes a deliberate path/bind action and labels copied targets/name on the
selected physical attempt. Bound named buttons obey the existing target guard
and error latch. Copy survives source-file edits and is retained as historical
display after close; replacement attempts begin unbound. Existing unbound
numeric controls remain compatible. Workspace-name provenance is process-local;
the existing command audit still records exact native target intent/results,
not the Python source or a persisted workspace catalog.

| Boundary / claim | Smallest evidence / near miss | Non-claim |
| --- | --- | --- |
| Definition -> named map | Actual validated definition; exact ID lookup, preserved name/target, unknown ID refusal | Generic models or signals |
| Named map -> native guarded owner | Actual-C target725 cycle via copied named action and required audit; stale/armed/rebind/unknown/numeric bypass refused | Serial or physical effect |
| Native DTO -> UI | Producer-checked binding DTO consumed by component; explicit bind, exact physical token, duplicate/error/stale guards, numeric control disabled after bind | Native physical connection or powered actuator |

TDD, focused application/native/component checks, one targeted stale-binding/
authority review, affected strict lint and frontend final gate. Same branch;
no push/merge or hardware action. No firmware change or repeat of parked USB
investigation. The existing0..1000 CAN range is unchanged **only with actuator
disconnected**. Powered-servo support is WT3b: explicit neutral500 first,
400..600 targets, verified external power/GPIO/independent power-off, and an
explicit answer to the current one-command-cycle-per-connection limit. WT3a
does not weaken those gates or claim the servo demo is ready.

### WT3a software receipt — 2026-10-24

Application-owned immutable action map, native bind-once saved-file command,
server-side name resolution and the existing Operate renderer are implemented.
The virtual definition/session remains unchanged. Native numeric-target calls
on a bound attempt are refused; unbound legacy behavior is unchanged. The
existing servo-disconnected/isolated Connect confirmations remain mandatory.

Acceptance evidence:

- New application contract passes exact/case-sensitive lookup, unknown-name
  near misses and unchanged inert virtual definition. Its missing API test was
  red before implementation; the new component controls likewise failed before
  their implementation.
- All25 guarded native contracts pass, including the actual-C target725 cycle
  through copied names, original transport, required audit and optional trace.
  File edit after binding still dispatches725; foreign/repeated/armed bindings,
  unknown names and numeric-target bypass produce no target write. A separate
  prepared-but-unbound map loses an Arm/Close race and cannot install, even
  with a fresh post-Arm token. Native binding DTO equality feeds the real panel
  test, not an independently matching mock shape.
- Browserless component test passes duplicate bind, exact attempt/selection,
  explicit names-only dispatch, disabled numeric path, bind-reply recovery and
  retained command-failure latch/Disarm. No mount or poll binds/dispatches.
- Reference Node24.21.0/npm11.19.0 lockfile install, frontend production build
  and full regression aggregate pass. Affected application/desktop all-target
  Clippy passes with warnings denied. Docs/diff checks accompany the receipt.
- One targeted read-only review of actual application/native/frontend diff
  reports no P1/P2; requested independent unbound-owner race coverage passes.

No hardware/serial/flash/actuator action, native connected-window acceptance,
new firmware or general rest-bus authority is claimed. Existing development
dependency audit warnings are unchanged; no lockfile upgrade was mixed in.
Full-core and powered demo acceptance remain due at the expanded branch
boundary; no push/merge.

The user selects repeated movements on one continuous connection, with soak
acceptance for longer runs. Reconnect-per-movement is rejected.

## WT3b1 — repeated explicit cycles without reconnecting

Software-only checkpoint: native guarded attempts opt into up to32 explicit
Arm/target/Disarm cycles using the same observer/port, scope and required audit.
The original finite CLI owner stays one-cycle by default. Each new cycle needs
a healthy source/audit, all prior audit entries acknowledged, confirmed current
Disarm and no dispatched command still awaiting a gateway/controller outcome.
Faults, uncertain writes and pending cancellation never become retry permission.
Use distinct request IDs, excluding capture IDs1/99/100; keep all command and
audit evidence within the existing1024-entry/128-intent/1 MiB v1 bounds. Reserve
32 entries per admitted cycle and never silently reset history or authority.

Application owns eligibility; native/UI consume it instead of treating any
historical target/Disarm as a permanent veto. Workspace binding remains only
before the first Arm, not between cycles. Required-audit budget exhaustion
refuses new Arm but leaves receive/recording alive; show the32-cycle budget.
Mailbox remains one slot; its old eight-lifetime-request ceiling must not
prevent repeated native cycles. No automatic Arm, target, Disarm or cyclic sender.

| Claim / boundary | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Application cycle ownership | Multiple cycles through real admission/correlation/store; old pending/in-flight/failed/uncertain cycle cannot re-arm; each intent persists before write | Physical bus/servo effect |
| Bound and lifetime |32 cycles with unique non-capture IDs, <=1024 audit entries/96 commands; next Arm refused without source close or fault; reopen audit preserves all intents | Unlimited command soak or audit rotation |
| Native producer -> UI | Same native attempt/binding can re-arm after confirmed completion; stale token/rebind refused; serialized budget consumed by real panel | Native connected-window/HIL acceptance |

TDD and one targeted stale-authority/budget review; focused contracts and
affected lint/frontend gates, no HIL operation. This is a useful repeated-move
tracer, **not completed soak acceptance**: continuous traffic already has a
growing store, but sustained commands beyond32 cycles require a separately
verified growing/rotating required audit with bounded reopen. Do not reconnect
automatically or present this finite companion as endless recording. Powered
neutral500/reduced400..600 policy and fresh supply/pinout/GPIO/power-off
preflight remain the next separate actuator gate.

### WT3b1 software receipt — 2026-10-24

Application-owned repeated-cycle eligibility, distinct request IDs (excluding
capture1/99/100), current-cycle Disarm, and native/UI budget projection are
implemented. Native opts in explicitly; the legacy finite attachment and its
eight-admission mailbox contract remain compatible. Repeated native attempts
retain only one pending mailbox/result sender; all96 possible command
correlations and <=1024 compact audit entries remain bounded in the existing
finite companion. No history/permission reset or implicit control is added.

Focused evidence:

- The new application API/eligibility regression was red before implementation.
  All16 owner contracts pass, including32 cycles/96 distinct commands on one
  source and finalized real-audit reopen; budget refusal leaves Capturing
  with no invented source/audit fault. Four new regressions cover that limit,
  Disarm-before-terminal plus delayed previous grant, uncertain-write no retry,
  and blocked real Disarmed-outcome persistence before re-arm.
- All26 background,6 audit-worker and10 correlation contracts pass. This is
  scripted I/O plus actual admission/correlation/worker/store, not physical CAN.
- All25 guarded native contracts pass. The actual-C-body composition now
  performs four explicit cycles/12 controls through one Discover/Start, one
  attempt/action map, required audit and optional growing trace. First-cycle
  original bodies remain unchanged; later synthetic cycles re-encode fresh
  request/grant/controller/sequence/time values, not newly measured C/HIL data.
  A producer-checked next-cycle eligibility DTO is consumed by the real panel.
  Separate unbound-owner coverage refuses late installation after Arm/Close;
  additional completed-cycle coverage passes and keeps binding restricted to
  before first Arm, even when the next Arm is available.
- Strict application/desktop all-target Clippy, reference Node24.21.0/npm11.19.0
  lockfile install, frontend production build/full regression aggregate and
  Markdown/whitespace checks pass. Existing two high development-dependency
  audit findings remain unchanged; no lockfile upgrade or false clean-audit claim.
- One targeted read-only review and its focused test closure report no
  actionable P1/P2. It checks stale results/grants, unsettled outcomes, audit
  reservation and native binding eligibility. Portable firmware has no lifetime
  32-cycle ledger limit; its outbox is transient. This is source inspection,
  not physical repeated-cycle acceptance.

No native connected-window/HIL/servo operation, flash, push or merge. No
representative duration/load or unlimited command-soak claim. Full core gate
remains due at the expanded demo/main boundary, not relabelled passed from the
earlier interrupted receipt. Preserve the user's PulseView file unchanged.

Next: growing/rotating required audit must address the worker's retained ACKs,
owner command history and bounded verified reopening together—not merely raise
the numeric cap. Long-run acceptance then uses one continuous connection, with
explicit duration/load/storage bounds. Powered-neutral/reduced-range policy and
fresh actuator preflight remain separate prerequisites before servo operation.

## WT3b2 — growing required audit and bounded live command history

Software-only continuation from `3eb19a5`, same unmerged demo branch. Remove
native's32-cycle lifetime restriction without changing firmware, transport,
one-use grants, per-move explicit actions or failure latches. No HIL access.

Use a new private `CSGAV002` growing companion, same74-byte scoped/CRC header
and indexed length/body/CRC chain as v1. Existing data tags0..3/footer255 stay;
tag4 is CycleBoundary: host time `u64`, last request ID `u32`. It is a storage
reference-retirement fact, not a confirmed bus/actuator stop. V1 rejects tag4
and keeps all original bounds/readers. Growing requests strictly increase;
boundary matches the highest request ID and clears only the reader/writer's
bounded intent-link table. References to retired intents and reused IDs refuse.
Bodies stay<=512 bytes, live link table<=128, pages1..128; file limit is explicit
4096 bytes..1 GiB (native64 MiB for this tracer), u32 indexes never wrap.
This is bounded disk capacity, not infinite recording or power-loss assurance.
The instance byte reservation is writer policy; this header identifies growing
format but does not attest the historical native64 MiB selection. The reader
enforces the format's1 GiB maximum and returns history, not a policy receipt.
Reserve a worst-case40*(512+12) cycle bytes before Arm (remaining capacity
already excludes the footer); expected capacity refusal stays healthy with
capture alive. Unexpected storage errors retain the existing required-audit
fault/gap behavior. Boundary submission enters an explicit retiring state:
subsequent old-cycle results are unlinked and faulted, status stops linking,
and only its exact ACK plus healthy state allows compaction.

Keep exact opaque ACKs in ticket-owned slots rather than an ever-growing worker
ACK vector. Queue/status remain bounded and no lock spans sink I/O. Growing
owner admits a boundary only after current-cycle Disarm, settled controller work
and all preceding ACKs. Only its exact boundary ACK permits compaction/re-arm.
Keep last64 historical command snapshots plus at most3 active correlations,
exact omitted-row count, monotonic cycle/request/audit indexes; never reuse IDs
or clear faults. Late retired results retain unlinked evidence and fault; they
cannot restore authority. Boundary delays do not block intake. Source closes
before audit finish/join; interrupted prefixes remain historical/uncertain.

Reader verifies full prefix with bounded link state and returns only the
requested page. Growing finish uses the same zero-output streaming verifier,
not a whole-run Vec. No indexed seek/performance guarantee. Legacy finite
whole-archive reader refuses v2 rather than allocating/returning a partial run.
Native/UI show growing audit policy and exact command-display omissions; copied
workspace binding remains before first Arm, not before each cycle. Optional
trace settings/limits remain independent of required audit.

| Boundary / claim | Focused evidence and near miss | Still unproven |
| --- | --- | --- |
| Store -> reader | >1024 entries/>128 lifetime intents via boundaries, paged equality and full-prefix corruption/partial/sidecar/byte-limit tests; old-reference/reused-ID reject | Indexed performance, filesystem power loss |
| Worker -> owner | Exact ticket ACK survives dropped unrelated tickets, foreign/wrong ACK refuse; blocked boundary cannot re-arm or stall source | OS deadlines/high-load fairness |
| Owner -> native/UI | >32 cycles on one connection, bounded recent history with exact omissions, actual saved intents before every write; stale/late/fault paths stay inhibited | Physical movements or representative long-duration soak |

TDD, one targeted read-only review of bounded memory/ACK identity/retirement
ordering and recovery truth. Focused checkpoint tests, strict affected Rust and
frontend checks at the composed boundary. Full core remains due before demo
integration. Next is a bounded software soak/load receipt, then separately
gated powered-neutral policy/preflight; no automatic hardware trial.

### WT3b2 software checkpoint — 2026-10-24

Growing writer/reader, ticket-owned ACKs, explicit retirement state, bounded
history and native/UI integration are implemented on the same demo branch.
`attach`/`attach_repeating` keep their finite one/32-cycle contracts; native
selects the growing64 MiB companion with64 queue slots and40-entry whole-cycle
reservation. A CycleBoundary is storage history, not a physical-stop fact.

Focused checks pass:

- Nine private audit storage checks plus ten existing companion contracts:
  1200 entries/400 lifetime intents via boundaries, bounded page and streaming
  finish, retired-reference/reused-ID refusal, corruption outside a requested
  page, actual byte limit, partial-write/sync/seal recovery and v1 compatibility.
- Twenty owner contracts, including the attachment-mode near miss:
  160 cycles/480 unique intents preserved in a finalized real file, last64
  historical command rows, whole-cycle capacity refusal with healthy capture,
  and blocked-boundary late-TX/ordinary-RX input. Prior source/audit/uncertain
  dispatch guards remain covered. Explicit finite/growing/capacity mismatches
  refuse before attachment and release the source without a command.
- 26 background,6 audit-worker and10 command-correlation contracts pass.
  New unit checks prove ACK slots release while the worker remains alive and
  passive accounting does not change selection authority; actual eligibility
  changes still do. Example CLI synthetic simultaneous-success/audit-failure
  check passes after updating its test-only snapshot fields.
- All25 guarded native contracts pass, including40 cycles/120 controls on one
  Discover/Start with saved copied actions and a growing optional trace. Real
  serialized history reports64 retained rows/56 display omissions; the real
  panel consumes that golden and shows budget refusal without reconnect.
- Reference Node24.21.0/npm11.19.0 install, production build and full frontend
  aggregate pass; desktop strict all-target Clippy passes. Existing two high
  development dependency audit findings are unchanged, not a clean-audit claim.
- One targeted review closes both P2 plan findings: reserve full cycle bytes
  before Arm; unlink old evidence from boundary admission, not only its ACK.
  Completed-diff review has no remaining actionable P1/P2. The40-cycle test
  caught a separate passive-byte-accounting selection invalidation, now fixed
  with a lowest-layer semantic regression and passing native rerun. Its old
  short-trace helper was replaced by real bounded growing-page verification.

The first broad core attempt at
`target/cansim/validation/1792874982390720000-74837-0/` is **failed**, not a pass:
it caught the legacy serial example's test-only snapshot initializer missing
new fields. It also reports changed Git state while documentation was being
updated. The initializer is repaired and its focused test passes. This failed
attempt remains failed, not relabelled by the successful rerun below.

Final selected core gate **PASS** on the frozen feature worktree based on
`3eb19a5`: `cargo xtask report core`,713 Rust tests, format/strict core lint,
doc-tests and266 Markdown files. Receipt/log:
`target/cansim/validation/1792875401274782000-77943-0/`. It records
`sampled-git-state unchanged` and `final passed`; unselected profiles are not
claimed run. Desktop strict lint,25 guarded-native checks and frontend gates
are the separate evidence above. The full run took2210450 ms; this is validation
wall time, not an application throughput measurement. Subsequent changes are
documentation-only receipt/handoff updates, followed by docs/diff checks.
This current core pass supersedes the outstanding core gate at WT1/WT3b1 for
the present source; earlier interrupted/failed receipts remain unchanged.

No HIL/serial/analyser/flash, connected native-window, physical timing/motion,
long-duration soak, cross-OS runtime, power-loss or indexed-performance claim.
No push/merge. User PulseView file stays unchanged. Next eligible product work:
representative bounded software soak/load, powered-neutral/reduced-range policy
and fresh hardware preflight; no parked-incident experiment is resumed.

## WT3b3 — host servo restriction, software preparation only

One narrow checkpoint adds an explicit growing-owner attachment that restricts
targets to the existing ECU servo policy. It is not selected by native Connect:
that path still requires the actuator disconnected. No preflight checkbox,
hardware mode, serial open, flash or powered operation is added here.

The restricted owner initially admits only neutral500. Only its correlated
ControllerSuccess terminal permits subsequent400..600 targets, including500;
queued/written/Accepted/rejected/Unknown evidence is insufficient. This is host
controller evidence, not ECU receipt, PWM acceptance or physical neutral. The
ECU's independent no-boot-pulse/neutral-first guard remains essential, including
after ECU-only reset (not detectable from gateway capture identity). Existing
fresh-grant, persisted-intent, settled-Disarm/boundary ACK, fault and byte-budget
guards remain unchanged. Policy survives history compaction; new attachment
starts neutral-required. Default finite/repeating/growing APIs stay compatible.
The selected policy is process-local state; the existing audit retains the
exact target/dispatch/controller evidence, not a persisted preflight or servo
policy receipt. No saved configuration or incoming message can select/widen it.

| Claim / boundary | Focused evidence / near miss | Still unproven |
| --- | --- | --- |
| Owner admission -> sole audited writer | Real owner/storage with scripted peer: reject399/601 and first400/600 without intent/write or grant consumption; admit500 then400/600 after exact terminal and ordinary new-cycle gates | ECU PWM/shaft motion |
| Terminal -> restricted policy | Delayed/failed/uncertain neutral cannot unlock; repeated cycles retain restriction after compaction, default owner still admits725 | Physical timing, ECU receipt/reset detection |
| Lifecycle | Fresh restricted attachment starts neutral-required; no reconnect, auto-neutral or implicit Arm | Native powered UI/preflight and long-duration soak |

TDD, one targeted read-only review of neutral-evidence/authority ordering, focused
owner/background tests, strict affected Rust lint and docs/diff checks. This is
an intermediate application checkpoint: no repeat of the unchanged full-core
suite, no powered native integration claim and no push/merge. Next compose an
explicit powered-preflight/native-neutral action only after its required facts
are available; representative soak/load remains pending separately.

### WT3b3 software checkpoint — 2026-10-24

`attach_growing_servo_demo` now opts into the host-only target restriction;
ordinary attachment APIs and native selection remain disconnected-fixture.
The application snapshot reports the restriction separately from permission.
No setter, incoming result or workspace document can select a less restricted
policy after attachment. Existing command correlation validates the exact
neutral request/dispatch/Accepted controller identity before success can change
its restriction. Compaction does not derive this state from evictable rows.

Evidence: the new API regression was red before implementation; three new owner
scenarios pass, exercising40 cycles/120 audited controls on one source, last64
historical rows/56 omissions, fresh-owner reset and finalized real audit reopen.
They cover first-target refusal without intent/write/grant consumption,
queued/Accepted/cancelled/uncertain/Unknown and all four unsuccessful terminal
outcomes, plus a blocked persisted cycle boundary. One test initially waited
without driving the owner after Disarmed; that harness ordering timed out,
was corrected to poll until boundary admission, and the focused rerun passes.

Final focused owner suite passes23 tests; application library unit suite passes17;
background contract suite passes26. Strict all-target application/serial Clippy
and docs/whitespace checks pass. The targeted read-only review reports no
actionable P1/P2, with the polling-order correction closing its test note.
No second broad design review or unchanged full-core rerun was performed.
The WT3b2 full-core receipt remains evidence for that earlier checkpoint; this
new application checkpoint still needs the final demo/integration gate later.

No native/frontend implementation, powered connection, serial/flash, actual
servo policy receipt, PWM/shaft verification, long-duration soak, push or merge.
The existing independent ECU servo guard remains required, especially across
an ECU reset that the gateway scope cannot identify. No physical preflight
fact is invented and the user PulseView configuration is preserved.

## WT3b4 — explicit desktop servo preflight and neutral action

Software-only integration of WT3b3. Keep the default disconnected fixture
profile and its existing request compatibility. A distinct opt-in servo
preflight is mutually exclusive with `servoDisconnected`; validate before
storage/serial open, copy it onto the attempt and persist an operator-declaration
JSON beside the required audit before opening. It records selected ECU PWM
GPIO, exact ECU image SHA256 and explicit external regulated5V/at-least2A,
connector, shared-ground, mechanical-clearance, independent-power-off and
matching servo-enabled ECU configuration confirmations. These are operator
assertions, not capability discovery, measured supply or deployment proof.
Supported candidate GPIOs match the optional ECU adapter; no default is picked.

The application owns validation and safe workspace-range checks; native owns
the immutable attempt copy, selects the restricted growing owner and projects
its neutral-required/reduced-range state. The UI never selects/widens policy
from a result, saved workspace or restored checkbox. Draft preflight cannot
retarget a running attempt. Defaults and missing fields never opt into servo.

`neutral` is a separate explicit canonical500 action through the same audited
owner, not an arbitrary numeric bypass. It requires the servo profile and the
same one-use grant/selection/uncertainty guards. Powered numeric target requests
are refused; bound direction names resolve server-side and all copied targets
must be400..600. Binding stays before first Arm; neutral can be sent without
a workspace, but binding cannot be installed afterward. An engineer binds
the reduced-range definition first when both directions are wanted. No auto
Connect/Arm/neutral/Disarm/retry or reconnect between movements.

UI states that the operator must verify safe neutral PWM/output before moving
on; a ControllerSuccess only narrows the host evidence gap, not that physical
verification. ECU-only reset remains undetected, so the independent firmware
guard remains required and any noticed ECU reset requires a fresh preflight/run.
Disarm/Stop/link loss never means servo power-off. No firmware/local bench
configuration changes or hardware operation occur during implementation.

| Boundary / claim | Focused evidence / near miss | Non-claim |
| --- | --- | --- |
| Preflight -> native opener | Application validation plus native rejection before opener/attempt; contradictory/missing checks, GPIO and hash refuse; saved operator declaration matches copied request | Actual wiring, power or image deployment |
| Native -> restricted owner | Real fake-I/O composition sends neutral500 then named400/600 on one source; initial direction, numeric bypass, unsafe map, stale selection and uncertain completion refuse | Physical bus/PWM/motion or long-session reliability |
| Native DTO -> panel | Actual serialized servo snapshot consumed by real component; default-off/missing confirmations, deliberate neutral, grant/fault/duplicate guards and immutable attempt display | Connected native-window/other-OS acceptance |

TDD, one targeted read-only authority/preflight review, focused application and
native tests, affected strict lint and reference frontend install/build/aggregate
plus H2 checks. Keep the unmerged demo branch and user PulseView file. The final
whole-core/demo gate and fresh HIL preflight remain separate; no permission is
inferred from the ability to render these controls.

### WT3b4 software checkpoint — 2026-10-25

Implemented application-owned `ServoDemoPreflight` validation and map range
checks, strict native preflight DTO/default compatibility, synced create-new
`servo-preflight.json` before opener, copied attempt policy and the restricted
owner attachment. Canonical neutral500 uses the same audited Target operation;
native refuses both numeric targets and pre-neutral named500 aliases. The
new snapshot carries declarations and neutral-required host state separately
from authority. Actual disconnected snapshots omit the new optional field.

Operate defaults to disconnected fixture. Its separate powered draft requires
all six declarations plus selected ECU GPIO/image SHA256; draft fields freeze
while an attempt owns resources and reset after any Connect completion/error.
Current controls consume the native snapshot, never those editable choices.
Neutral/directions share duplicate/stale/fault/uncertain gates; Disarm remains
independent. The view states physical neutral must be verified, cannot detect
ECU-only reset and never calls controller success physical feedback. File
wording permits absent/incomplete declarations on setup/storage failure.

Red-first application/native/component checks preceded implementation. Focused
results:

- Two application contracts pass every confirmation, supported/forbidden GPIO,
  canonical hash and reduced-range/virtual near miss. No physical evidence is
  inferred from complete input declarations.
- All28 guarded-native contracts pass, including the original40-cycle audit
  composition. The new servo composition separately passes three explicit
  500→600→400 cycles on one Discover/Start, original intent-before-write checks,
  finalized real audit and exact saved declaration already present at opener.
  It generates the actual `define_servo.py` file and binds the real reader/map;
  unsafe750/250, early direction, numeric/stale/one-use and canonical-alias
  near misses refuse. Final focused3-servo and configured-binding reruns pass
  after adding actual Python generation and configured-preflight copying.
  A final malformed-neutral regression caught serde's unit-variant extra-field
  tolerance: the new no-argument action now uses an empty struct variant, so
  caller-supplied target fields refuse instead of being silently ignored. Its
  red/green focused servo rerun is part of this checkpoint, not a wire change.
- The actual native-produced servo DTO golden is consumed by the real panel.
  Browserless checks pass default-off/incomplete/invalid-GPIO, explicit neutral,
  named-handler gating, duplicate prevention and persistent uncertainty latch.
- Reference Node24.21.0/npm11.19.0 lockfile install, production build and full
  frontend aggregate (including H2) pass. Existing two high development audit
  findings remain unchanged; no dependency or lockfile change is included.
- Strict all-target application/desktop Clippy passes. Formatting/docs/diff
  checks accompany this checkpoint. One targeted read-only authority review
  reports no actionable P1/P2 and independently passes the guarded UI check.

No unchanged whole-core rerun at this intermediate demo checkpoint; the final
branch/demo integration gate remains due. Earlier WT3b2 whole-core evidence is
not relabelled evidence for these new code paths. No push/merge or HIL action.

The native visual availability check reports **Mac locked**, with no accessible
native apps. Only the availability query ran; no app launch, explicit unlock
request, UI operation or serial action was performed.
The form's native-window/keyboard/layout acceptance is therefore pending; the
earlier WT2 walkthrough is not evidence for WT3b4. Next: unlock for a bounded
offline form/default-off check, then separately supply fresh physical role/
port/owner, power/pinout/GPIO/image/cutoff facts before any powered HIL attempt.
Representative sustained-load/duration acceptance remains separate and pending.

### WT3b4 bounded native form check — 2026-10-25

The user unlocks the Mac and requests UI verification plus one separately gated
analyser check, with12% session budget remaining. The first registered window
was still the older bundled app: its Operate screenshot lacked the actuator
selector. It is not evidence against current source. After confirming both
serial ports unowned, quit that old test bundle through its UI and rebuild from
clean tracked source `1c1422f` using the reference Node/npm:
`npm run tauri -- build --debug --bundles app`. Frontend/native bundle builds
pass; this is a debug app, not a distributed release. Exact launched executable:
`target/debug/bundle/macos/Cansim.app/Contents/MacOS/cansim-desktop`, SHA256
`873202c790c12d7c011638bb2cc60f053a54cfea595043a0f7312946f3fceb07`.
macOS26.6.2/build25G83.

Native observations through the actual window/AX tree and screenshots:

- Operate shows the new same-connection wording and actuator selector,
  disconnected by default; isolation/servo/record/diagnostic checks are off.
- Selecting powered demo reveals blank ECU GPIO/image fields, all six unchecked
  declarations, clear power/neutral/cutoff warnings and no implicit connection.
- Configured Connect stays disabled. Expanding manual endpoint shows a blank
  endpoint and disabled Connect. No confirmations, fake hardware facts or
  connection/control actions were entered.
- The entire preflight scrolls into view; six labels and bottom warning remain
  readable/reachable. The AX tree includes the fields and checkboxes. This is
  bounded visual evidence, not full accessibility or connected-control proof.
- Return to disconnected default and verify both confirmations remain unchecked
  and both Connect controls disabled. Leave Operate open in that safe state.

Both gateway0001/ECU6 ports remain unowned afterwards. No Connect/Arm/neutral/
target/reset/flash or firmware change occurred. This closes the offline form
visual gate, not the connected native/HIL/servo or sustained-load gate.

## WT3b5 — adverse optional trace after repeated native cycles

User selects the next software recording acceptance checkpoint,2026-10-25.
Continue this unmerged demo outcome from `c784687`; no new feature branch,
push/merge, physical operation, format change or recording rewrite.

Compose the existing real native owner, immutable saved workspace actions,
growing required audit, optional trace and C-derived scripted replies. Reuse
the existing40-cycle baseline rather than inventing a second simulation. Add
two adverse cases after35 complete cycles, beyond finite32-cycle capacity and
64-command display history: explicitly close optional trace admission, or
reach its configured trace-size limit. Then complete all40 cycles on the same
connection and explicitly Stop, close, finish and reopen both evidence lanes.
Pace synthetic delimiter growth to storage; this is not a throughput test.

| Claim | Acceptance / near miss | Not proved |
| --- | --- | --- |
| Trace lifetime remains independent after history compaction |40 cycles/120 audited intents, one Discover/Start, last64 commands with56 omissions; old selection token still refused after optional stop/limit | Physical transmission or movement |
| Source Stop does not turn a partial trace into a complete recording | Actual confirmed source Stop and finalized required audit, but explicit-close/limited trace reopens Incomplete without terminal summary; baseline stays Finalized | Crash/power-loss durability |
| No hidden whole-history fallback or manufactured storage failure | No trace queue/I/O failure during paced size growth, empty growing source receipt, real bounded-page reopen with exact persisted count | Allocator/RSS bounds, representative rate or elapsed soak |

This adds missing combined acceptance evidence, not a speculative runtime fix.
Focused new cases first; final relevant gate: all guarded-native contracts,
strict desktop all-target Clippy, formatting and Markdown/diff checks. No
frontend or core behavior changes, so do not repeat their unrelated full suites.
One targeted read-only review owns false finalization, fixture pacing and
post-compaction evidence/permission independence; stop at PASS/resolved findings.
Slow-writer/fault barrier coverage already exists at the application boundary;
do not relabel this test as new slow-disk or long-duration acceptance.

### WT3b5 checkpoint — 2026-10-25

The shared native fixture now runs three cases: its original complete trace,
explicit optional-trace admission close after35 cycles, and a256KiB trace
limit after35 cycles. All finish40 cycles/120 persisted Arm/Target/Disarm
intents through one Discover/Start. The saved action map, original first-cycle
DTO golden, stale-token refusals and intent-before-write assertions are retained.
Live commands remain64 with56 historical omissions; the growing source receipt
has no whole-history records Vec after optional recording stops.

Both adverse traces reopen as Incomplete without terminal summary, with the
verified disk record count exactly matching the recorder's acknowledged count.
The actual source still reports confirmed Stop and the separately paged audit
is Finalized with all120 intents. The baseline remains Finalized with confirmed
Stop. Delimiter intake is explicitly paced to persistence and is not a CAN-rate
or throughput measurement.

The first focused run exposed a fixture assumption, not a runtime defect:
native deliberately refuses `finish_trace` after explicit admission close.
The test now asserts that existing refusal and waits for the writer's passive
closed state, rather than weakening the guard or claiming finalization. No
production behavior was changed.

Final relevant evidence PASS:

- `cargo test --locked -p cansim-desktop guarded_v2 --offline`:30 native
  contracts, including both new cases and the original full-trace baseline.
- Existing application blocked/failing growing-trace/source-release regression
  passes separately via `guarded_v2_background_contract` and the exact filter
  `blocked_or_failed_growing_trace_releases_source_before_storage_join`.
- Strict desktop all-target offline Clippy with warnings denied; formatting
  and Markdown/diff checks. Full core/frontend suites are not selected for this
  tests-only change, and earlier results are not relabelled as new acceptance.
- One targeted read-only review PASS, no actionable P1/P2; it checked the real
  producer/consumer lifecycle and retained baseline assertions.

This closes the combined post-compaction optional-trace acceptance gap only.
Representative throughput, allocator/RSS, long elapsed duration, other-OS,
native-window, crash durability and physical bench acceptance remain pending.
No physical I/O, firmware, authority policy, wire/schema, dependency or runtime
change; no push/merge. Next scope a named rate/duration/storage budget for
representative software load/RSS evidence, not another small-cycle correctness
test or a storage rewrite. Compact local receipt directory:
`target/cansim/recording-cycle-acceptance-0DPgzg/`.
The saved one-shot analyser/receive tools are prepared unchanged in new local
directory `target/cansim/watchdog-check-20261025-7y5eI0/`; fresh physical bench
confirmation is requested separately before execution. Preparation is not a run.
