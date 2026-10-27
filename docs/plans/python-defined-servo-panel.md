# Python-defined servo panels

Status: **P1/P2 implemented and software-verified**,2026-10-26. The user accepts the concrete
continuation of the recorded Python-definition approach, not a new language
selection. Related demo work stays on `codex/servo-workspace-demo`; P1 started
at `cd99461`, P2 at `f4ee9a7`. No push/merge, hardware operation or SDK installation.

## What is already agreed

The [workspace decisions](python-defined-motor-workspace.md#decisions-carried-forward-from-discussionreview)
and backlog L3a/L3i/L3j select Python as a definition/code-generation frontend.
Rust executes supported behavior; React renders application-owned state. No
Python-to-Rust translation, live Python callbacks, user async programming or
second scheduler. Current `definitions.py`/`define_servo.py` already generate
two named targets. P1 adds configurable Bench presentation; P2 now copies that
validated panel onto an existing guarded Operate attempt without moving its
host-owned lifecycle or permission controls into the layout.

This slice makes the small panel configurable without requiring a designer,
editor extension or generic model SDK. It does not replace the accepted
execution, recording, authority or physical preflight contracts.

## Accepted author experience

Keep the existing `MotorWorkspace` and `TargetAction` vocabulary. Add one
`Panel` builder with ordinary method calls. The accepted P1 layout separates
`config/workspace.py` from `panels/main.py` inside the authoring workspace.
An explicit `generate.py --workspace DIR --output NEW_JSON` runs exactly these
two entrypoints, in that order, not an implicit recursive directory scan.
It supplies definition names so these small files need no imports:

```python
# config/workspace.py
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Servo bench",
    status_period_ms=100,
    actions=(low, high),
)
```

```python
# panels/main.py (receives Panel, actions, motor)
panel = Panel(title="Servo controls")
panel.button("Low preset", action=actions.low)
panel.button("High preset", action=actions.high)
panel.value("Requested target", source=motor.requested_target_ticks)
panel.value("ECU-reported model position", source=motor.reported_actual_ticks)
panel.indicator("Status received", source=motor.status_available)
```

The config exports one `workspace`; the panel exports one `panel`. Their
namespaces are separate. `actions` exposes the exact configured action objects
by ID; the writer refuses a foreign action even if its ID matches. The `motor`
catalogue exposes typed source references. Stable IDs remain in generated JSON
for native validation/binding, not as repeated author-facing action strings.
The old explicit-import scripts and version1 writer remain supported. Ordinary
Python imports/helpers are still allowed: this convenience is not a sandbox.

An engineer edits names, presets and the list of widgets in any editor, runs
generation explicitly to a **new** file, validates it, then opens it in Cansim.
Editing a label or swapping widget declarations changes presentation without
writing a callback. Generated files are inert; opening never executes Python.
Python generation is ordinary trusted local code, not a sandbox. Loops/helpers
may simplify generation, but generated artifacts contain no executable code.

## First widget and binding vocabulary

| Widget | Authored fields | Runtime meaning |
| --- | --- | --- |
| `button(label, action=...)` | Plain label and an existing action object | Requests the same application action as current target buttons; does not own a target value, port or permission |
| `value(label, source=...)` | Plain label and an approved numeric source reference | Shows a typed value, authoritative units and availability/provenance; no expression evaluator or unit override |
| `indicator(label, source=...)` | Plain label and an approved boolean source reference | Shows whether supported status was received; no script/condition string |

Start with this fixed `motor-target-v1` source catalogue, not a promise that
arbitrary signal names already exist:

| Source | Type / meaning |
| --- | --- |
| `motor.requested_target_ticks` | Optional integer in fixture ticks; latest target intent admitted by this run/attempt, not a button echo or proof of dispatch/controller success |
| `motor.reported_target_ticks` | Optional integer in fixture ticks from the latest actual supported status observation |
| `motor.reported_actual_ticks` | Optional integer in fixture ticks from that observation; simulated/model position, not measured shaft angle |
| `motor.status_available` | Boolean indicating whether this run/attempt has a supported status observation; not a claim of freshness, health or physical connectivity |

Native projections own the values and their source/run identity. Received
values carry their raw reference and clock/source description. Before receipt,
show "No status received" rather than zero; a missing boolean is unavailable,
not automatically false. Requested/observed values must survive presentation
history eviction according to their owning read model, not through a UI cache.
No arbitrary `eval`, Python, JavaScript, HTML, URLs or hardware endpoint fields.

Declaration order is display order in a simple wrapping layout. Custom grid
coordinates, charts-as-widgets, sliders, editable numeric targets, drag-and-drop
and arbitrary CSS are later requests against a concrete example. A slider is
not needed to prove two safe fixed presets and would widen action semantics.

## Implemented schema and compatibility

Keep version1 definitions and their behavior unchanged. Their existing fixed
panel remains available. Version2 contains the same execution fields
and two named actions, plus a required `panel` with `title` and ordered
`widgets`. Do not add a second nested schema version for this first tracer.
`write(output)` continues to emit version1; explicit `panel=` emits version2.
Old readers may reject version2 honestly; new readers must retain version1.

Implemented bounds: keep the existing16KiB regular-file input limit, exactly two
actions, action/target/status-period bounds and virtual-only mode. Permit1..16
widgets. Titles/labels are nonblank plain text, at most120 UTF-8 bytes without
control characters. Button action IDs must resolve to the validated action
map; value/indicator references must match their catalogue type. Reject unknown
fields, versions, widget kinds, duplicate JSON keys and unsupported references
before installing/replacing any owner or binding. No silent partial rendering.
The two-action limit is inherited from this existing tracer, not a permanent
panel-platform restriction; expand it only with a concrete next use case.

For example, native validation identifies the widget/source field:

```text
panel.widgets[2].source: unknown source or wrong catalogue type; use
motor.requested_target_ticks, motor.reported_target_ticks or
motor.reported_actual_ticks for value; motor.status_available for indicator
```

Imported DBC/ARXML definitions remain separate. Their future decoding can
supply additional typed sources only through a separately specified catalogue
extension; a panel string does not itself implement an importer or codec.

## Execution and safety stay outside the layout

The host-owned strip always identifies source/mode, run/attempt state, units
and data limitations. Virtual Start/Advance/Stop/New run and guarded connection,
preflight, Arm/Disarm, canonical neutral500, faults/uncertainty and recording
health remain host controls, not removable or redefinable panel widgets.

The file stays virtual configuration. Using its copied target map/panel in
Operate requires the existing explicit immutable pre-first-Arm binding and
physical preflight. It cannot configure a port/bitrate, enable PWM, change a
running attempt, widen400..600 powered limits or satisfy neutral-first policy.
The separate canonical neutral500 action is not a third generated preset.
Capture Stop and Disarm remain distinct and neither proves actuator stop.

Changing files or switching views does not auto-load, connect, start, arm,
advance time, retry or resend. Rust remains the single engine; virtual runs
retain manual advance,60s/256-command bounds and no real-time claim. The virtual
status period does not reconfigure physical ECU firmware on binding.

## Small implementation sequence

1. **P1: virtual panel definition and renderer (implemented).** Extend the current generator,
   strict native reader/application types and DTO, then render the three widget
   types in Bench from actual native projections. Preserve version1 behavior,
   existing owner tokens, manual stepping and passive recovery. No hardware.
2. **P2: guarded panel binding (implemented and software-verified).** Copy the validated panel onto the existing
   guarded attempt alongside its action map, after the same file-I/O/selection
   revalidation. Specify each physical projection's availability and intent
   stage explicitly; do not infer values from clicks or reuse a virtual run.
   Reuse the renderer with host-owned eligibility gates. Prove with actual
   owner/storage and scripted I/O before any separately authorized HIL run.
3. **P3: author walkthrough (first virtual walkthrough included with P1).** One complete example, the small catalogue,
   signatures/units/errors and an edit/generate/validate/preview exercise.
   These are the first AI-friendly authoring resources; no RAG service needed.

P1/P2 are bounded implementation checkpoints, not a commitment to complete
a general panel platform before the servo can move. Existing fixed controls
already suffice for the first separately verified physical demonstration.

## Acceptance and review

Use lowest-layer TDD, then real producer/consumer composition:

| Claim | Focused evidence / nearest invalid case |
| --- | --- |
| Python definitions agree with native execution input | Actually run the example generator, validate/read its exact output; reject unknown source, widget/type mismatch, oversized input and existing output file |
| Presentation changes do not change model behavior | Different labels/order produce the same native target/status/raw observations for equal actions/advances; version1 still passes its original contracts |
| Widgets consume real bounded native state | Native-serialized DTO feeds the real component; missing values, wrong run/attempt, stale replies, stopped run and display eviction retain honest meanings |
| No authority hidden in layout | Load/render/refresh/navigation do not dispatch or advance; generated callbacks/ports and unsupported lifecycle widgets reject; existing grant/neutral/fault/audit tests remain unchanged |
| Physical binding is immutable and source-correct | P2 real binding race and numeric/unsafe-target near misses; a virtual source/token cannot satisfy the guarded attempt |

One targeted deep-lane review owns generator/validator/renderer agreement,
source identity and preservation of the host control strip. Stop at PASS or
resolved concrete findings; no repeat of the broad language-selection review.
Select relevant core/native/frontend gates at the completed implementation
boundary. Software composition is not native-window or physical evidence.

P1 non-goals: guarded panel binding (P2), physical execution, runtime Python,
generic plugins/editor integration, timing changes and arbitrary source types.
Performance contract: retain the16KiB input and1..16-widget bounds; no new
background work, polling or scheduler. Existing run/history limits are unchanged.

| Changed boundary | Producer / consumer agreement | Failure rule / composition |
| --- | --- | --- |
| Explicit Python generator → local native reader | Inert version2, ordered widgets, stable action/source IDs, catalogue types | Create-new output; actual Python output consumed by strict reader, malformed near misses rejected |
| Validated application session → native DTO → React | Optional panel on same run token; values from existing intent/status snapshot, no inferred zeros | Native-produced fixture consumed by real component; lifecycle/uncertainty controls unchanged |

## P1 evidence —2026-10-25

- Red-first checks: Python import fails before `Panel` exists; valid version2
  reader contract fails on unknown `panel` before extension. Both are green
  after implementation, with foreign-action/type/version/bounds/duplicate-key
  near misses retained.
- Four Python authoring tests cover direct writing, split entrypoints, separate
  namespaces/no recursive scan, catalogue types, exact action-object identity,
  labels/widget bounds and create-new output. The normal CLI composition test
  runs these tests and the actual folder generator, then validates/runs its JSON
  in the real native reader/fixture without runtime Python.
- Local reader contracts compare raw observations/status for version1 versus
  version2 and changed labels/order. Valid16-widget/120-byte bounds and invalid
  17-widget/oversized/null/unknown/duplicate inputs are explicit.
- Application contracts retain passive snapshots, sampled timing, stale-order
  refusals, finite limits, guarded action/servo preflight boundaries. No fixture
  execution or transport semantics changed.
- Native `defined_virtual_panel_python_native_dto_and_lifecycle_contract`
  generates the actual example and checks ready/observed serialized DTOs against
  the fixture consumed by the real React component. It also verifies that70
  later commands evict the raw status row without losing status/projection,
  malformed loading cannot replace the old owner, and New run clears evidence.
- The existing real component test now also checks custom labels/actions,
  unavailable versus zero, intent versus status, raw linkage, stale-token
  uncertainty, passive render/refresh, stopped runs and new-run clearing.
- One read-only adversarial review of generator/validator/DTO/renderer agreement
  and host lifecycle preservation: **PASS**, no actionable findings. No extra
  language/framework review or physical operation.
- The first full native run had97 passes and one unrelated temporary-directory
  collision in the diagnostic test helper. Fixed-clock reproduction is red with
  timestamp-only names; adding a process-local atomic sequence makes the four
  focused diagnostic tests green. This changes only test isolation, not runtime
  diagnostics. The parallel full-suite follow-up is part of the final receipt.
- [Author walkthrough and catalogue](../user-guide/motor-workspace.md#define-your-own-panel-without-imports)
  include entrypoints, signatures, units, errors and explicit commands.

Final gate: Node24.21.0/npm11.19.0 clean install, build and full frontend
aggregate **PASS**; strict desktop Clippy **PASS**; full parallel native suite
**99 passed /0 failed** after the test-helper repair. Full `cargo xtask check`
**PASS** (formatting, strict core lint, workspace tests/doc-tests and272-file
documentation validation). No suppressed/skipped failing test or serial retry.
The regular generator also produced a CLI-validated, not-started ready example
at `target/cansim/servo-panel-ePEfJr/servo-panel.json`; local Rust/red-green logs
are retained alongside it. Node install-script approval warnings remain unchanged;
no global toolchain/dependency/approval change. Final docs/diff checks also pass.
Still unproven: native-window
visual usability of this new layout, physical panel binding/P2, servo effect,
representative rate/load and the independent intermittent gateway incident.
Next smallest implementation: P2 immutable copied panel and source-correct
guarded projections through existing grants/audit/preflight, software-first.

## P2 acceptance —2026-10-25

Authorized continuation from `f4ee9a7` on the same unmerged demo branch. Use
delivery and HIL-verification workflows for software preparation only; no ESP
open/reset/flash, motor command or native connected walkthrough is authorized.
Preserve the user's unrelated HIL/PulseView edits.

- Copy the validated optional panel with the existing immutable action map.
  Reuse exact pre-first-Arm selection validation before and after file I/O,
  including unsafe servo presets and Arm/Close/foreign-attempt races. No new
  command endpoint, grant, neutral alias or editable numeric target path.
- Native Bench and Operate share a plain widget renderer/projection shape.
  Operate's buttons request only existing named actions with unchanged native
  resolution, audit, neutral-first, fault, uncertainty and one-use gates.
  All lifecycle/preflight/neutral/fault/recording controls remain host-owned.
- An inward-owned, constant-space background projection consumes the same
  settled records before display eviction; it does not add a reader, poller,
  recorder, clock or permission reducer. It retains only one staged target and
  one supported received status. Reading a view is passive.
- Requested means latest successfully **staged** target intent, including the
  host's canonical neutral, with original request ID/preparation time. It is
  not queue submission, audit persistence, dispatch/controller/ECU success;
  rejected calls cannot change it. Later cancellation/failure leaves history.
- Reported means last concern-free, packet-anchored exact fixture status at
  AdapterBusCapture in the same captured scope. Keep original record index,
  device/host clocks and boot/epoch/nonce/configuration. Do not substitute chart
  pages, virtual values, local echoes or malformed/foreign traffic.
- Every received value/indicator is explicitly **historical receipt**, not
  current continuity/freshness/health. Loss/fault/close does not erase that
  history or turn it into permission; a fresh attempt starts unavailable.
  `status_available=false` means no supported status has been received in this
  attempt, not offline/failed. Units stay fixture ticks, not shaft degrees.
- Read-only panel metadata must not change the worker's authority revision.
  Bounds remain1..16 widgets, existing64 command/128 native raw display rows,
  constant extra retained state and O(batch) projection; no performance claim.

| Boundary / claim | Composition / nearest invalid | Still unproven |
| --- | --- | --- |
| Validated file → copied binding | Real Python v2 output; same post-I/O races/unsafe-map refusal as v1; later edits cannot change labels or targets | Authenticated firmware identity or powered preflight |
| Existing worker → retained panel evidence | Actual admitted status and successfully staged intent survive raw/command eviction without UI queries; packet/scope/form/echo near misses refuse; readout updates do not revoke selection | Freshness, measured shaft position, representative rates |
| Native DTO → shared renderer → existing request | Producer fixture consumed by actual component; passive mount/poll, neutral/fault/uncertainty/stale attempt/one-use guards, v1 fallback | Native-window/HIL motion or actuator-stop proof |

One targeted read-only review covers source provenance/retention versus
authority and the shared renderer's unchanged gates. Stop at PASS or resolved
actionable findings. Focused red-first checks first, then affected Rust/native,
reference frontend and docs/diff gates; record whole-workspace gate scope
honestly rather than inheriting P1's pass for new source.

## P2 evidence —2026-10-26

Implementation/review began2026-10-25; final verification completed2026-10-26.

- Red-first action-binding contract failed before the panel accessor/copy
  existed; it now passes for both version1/no panel and exact version2 metadata.
  The strict reader remains the only file-definition admission boundary.
- `guarded_motor_panel` tests verify real prepared request ID/time, target
  retention beyond a simulated command window, exact packet/scope/codec checks,
  original clocks beyond JavaScript's exact-number range, and refusal of
  foreign/echo/extended/malformed/concerned/unanchored observations. New state is
  empty; staging never fabricates received status.
- All26 background-owner contracts and both binding contracts pass. The actual
  worker retains a successfully staged target across closure and refuses stale
  intent without changing it. A synchronized source publishes supported status
  without UI queries; later raw eviction preserves its scalar/provenance and
  the same authority selection. Intent/control publication shares one lock.
- The native `guarded_v2_defined_panel_uses_the_same_restricted_owner_and_retains_staged_intent`
  test runs the real folder generator, copies its validated output and uses the
  actual owner with C-produced replies/real audit storage. Neutral500, high600
  and low400 complete on one connection through the existing barriers. Later
  file edits cannot retarget it; custom binding uses the same Arm/Close race
  refusals and numeric bypass/neutral-first checks as the old map.
- Native `guarded_v2_chart_uses_real_admission_and_retains_ready_origin_after_eviction`
  also binds the generated panel, admits200 exact status packets on the actual
  C-established capture scope, then evicts every status row with unrelated
  traffic. The retained last status/provenance survives eviction and source
  failure; neither phase restores command authority.
- `guarded-defined-panel.json` and `guarded-defined-status.json` are producer
  fixtures consumed by the actual shared React renderer. Only nondeterministic
  host times are normalized; raw/device/scope/value identity is preserved.
  Browserless checks cover passive mount/poll, real custom action IDs,
  neutral-first/duplicate/stale reply/uncertainty/fault guards and historical
  receipt after close. Version1 and original virtual fixtures stay unchanged.
- One targeted read-only review of retained evidence versus authority and
  shared-renderer gates: **PASS**, no actionable findings. Final frontend
  aggregation exposed one test-loader import gap after sharing the renderer;
  the shell harness now loads the real module, not a stub. Runtime behavior
  did not require a repair.

Reference Node24.21.0/npm11.19.0 clean install/build and the full frontend
aggregate **PASS** after that test-loader correction. Strict desktop Clippy
**PASS**; all100 native tests **PASS**. The first full core gate exposed an old
example-test snapshot literal missing the new read-only field; its empty
initialization is updated and all7 example tests pass, with no example
runtime/authority change. Final `cargo xtask check` **PASS**: formatting, strict
core lint, all workspace targets/tests/doc-tests and272-file documentation
validation. Final docs/diff checks also pass. Logs are local under
`target/cansim/guarded-panel-gbYDyZ/`. No serial access, firmware change,
actuator command or user HIL/PulseView edit. Still unproven: native-window
usability of the shared layout, physical control/motion/stop, representative
load and resolution of the independently parked gateway incident. The next
smallest acceptance step is a bounded **virtual** native-window walkthrough;
any physical step needs its own fresh preflight and authorization.
