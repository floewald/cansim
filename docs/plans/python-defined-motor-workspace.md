# Python-defined motor workspace — first tracer

Status: user-approved direction and bounded implementation plan, 2026-10-24.
Not implemented. First integrate the verified `codex/return-to-product-backlog`
closeout; do not stack feature code on that branch. This plan is the resumption
point for WT1 in the [backlog](../backlog.md).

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

The CLI handles bounded local-file reading and serialization; application types
own semantic validation and action selection. The application uses the real
fixture/scenario, whose strict codec and one session scheduler own execution.
Do not route raw frame choices or physical adapter handles into Python.

Expose the status period through a checked fixture configuration preserving
existing default behavior and tests. Keep the plant tick at 10 ms and heartbeat
at its existing 500 ms. Select conservative period/duration/action-count/file
bounds in the implementation; document their units and near misses. No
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
