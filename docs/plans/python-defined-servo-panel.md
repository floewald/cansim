# Python-defined servo panel proposal

Status: **proposal, not implemented**,2026-10-25. The user requests a concrete
continuation of the recorded Python-definition approach, not a new language
selection. Related demo work stays on `codex/servo-workspace-demo`, current
checkpoint `0563c4a`. No push/merge, hardware operation or SDK installation.

## What is already agreed

The [workspace decisions](python-defined-motor-workspace.md#decisions-carried-forward-from-discussionreview)
and backlog L3a/L3i/L3j select Python as a definition/code-generation frontend.
Rust executes supported behavior; React renders application-owned state. No
Python-to-Rust translation, live Python callbacks, user async programming or
second scheduler. Current `definitions.py`/`define_servo.py` already generate
two named targets; Bench/Operate currently have fixed presentation.

This proposal makes the small panel configurable without requiring a designer,
editor extension or generic model SDK. It does not replace the accepted
execution, recording, authority or physical preflight contracts.

## Proposed author experience

Keep the existing `MotorWorkspace` and `TargetAction` vocabulary. Add one
`Panel` builder with ordinary method calls. The following is **proposed syntax**;
`Panel` and the `panel=` argument do not exist yet:

```python
from pathlib import Path
from definitions import MotorWorkspace, TargetAction, Panel

workspace = MotorWorkspace(
    name="Servo bench",
    status_period_ms=100,
    actions=(
        TargetAction(id="low", target_ticks=400),
        TargetAction(id="high", target_ticks=600),
    ),
)

panel = Panel(title="Servo controls")
panel.button("Low preset", action="low")
panel.button("High preset", action="high")
panel.value("Requested target", source="motor.requested_target_ticks")
panel.value("ECU-reported model position", source="motor.reported_actual_ticks")
panel.indicator("Status received", source="motor.status_available")

workspace.write(Path("servo.workspace.json"), panel=panel)
```

An engineer edits names, presets and the list of widgets in any editor, runs
generation explicitly to a **new** file, validates it, then opens it in Cansim.
Editing a label or swapping widget declarations changes presentation without
writing a callback. Generated files are inert; opening never executes Python.
Python generation is ordinary trusted local code, not a sandbox. Loops/helpers
may simplify generation, but generated artifacts contain no executable code.

## First widget and binding vocabulary

| Widget | Authored fields | Runtime meaning |
| --- | --- | --- |
| `button(label, action=...)` | Plain label and an existing named action ID | Requests the same application action as current target buttons; does not own a target value, port or permission |
| `value(label, source=...)` | Plain label and an approved numeric source ID | Shows a typed value, authoritative units and availability/provenance; no expression evaluator or unit override |
| `indicator(label, source=...)` | Plain label and an approved boolean source ID | Shows the actual state or unavailable state; no script/condition string |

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

## Schema proposal and compatibility

Keep version1 definitions and their behavior unchanged. Their existing fixed
panel remains available. Proposed version2 contains the same execution fields
and two named actions, plus a required `panel` with `title` and ordered
`widgets`. Do not add a second nested schema version for this first tracer.
`write(output)` continues to emit version1; explicit `panel=` emits version2.
Old readers may reject version2 honestly; new readers must retain version1.

Proposed bounds: keep the existing16KiB regular-file input limit, exactly two
actions, action/target/status-period bounds and virtual-only mode. Permit1..16
widgets. Titles/labels are nonblank plain text, at most120 UTF-8 bytes without
control characters. Button action IDs must resolve to the validated action
map; value/indicator references must match their catalogue type. Reject unknown
fields, versions, widget kinds, duplicate JSON keys and unsupported references
before installing/replacing any owner or binding. No silent partial rendering.
The two-action limit is inherited from this existing tracer, not a permanent
panel-platform restriction; expand it only with a concrete next use case.

For example, native validation should explain:

```text
panel.widgets[2].source: unknown motor source 'motor.angle_degrees';
use a supported catalogue entry such as 'motor.reported_actual_ticks'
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

1. **P1: virtual panel definition and renderer.** Extend the current generator,
   strict native reader/application types and DTO, then render the three widget
   types in Bench from actual native projections. Preserve version1 behavior,
   existing owner tokens, manual stepping and passive recovery. No hardware.
2. **P2: guarded panel binding.** Copy the validated panel onto the existing
   guarded attempt alongside its action map, after the same file-I/O/selection
   revalidation. Specify each physical projection's availability and intent
   stage explicitly; do not infer values from clicks or reuse a virtual run.
   Reuse the renderer with host-owned eligibility gates. Prove with actual
   owner/storage and scripted I/O before any separately authorized HIL run.
3. **P3: author walkthrough.** One complete example, the small catalogue,
   signatures/units/errors and an edit/generate/validate/preview exercise.
   These are the first AI-friendly authoring resources; no RAG service needed.

P1 is the next proposed implementation checkpoint, not a commitment to complete
a general panel platform before the servo can move. Existing fixed controls
already suffice for the first separately verified physical demonstration.

## Acceptance and review before implementation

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
boundary. A proposal/docs gate is not evidence these APIs or widgets exist.

Planning checkpoint: decisions, example and staged acceptance only; no runtime,
generator, UI, firmware or hardware changes. Markdown/diff validation applies.
