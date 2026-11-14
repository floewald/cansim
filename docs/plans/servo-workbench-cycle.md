# Servo workbench: complete project-to-operation concept

2026-11-01. User-authorized continuation of `codex/workbench-reset`, after
`014f0b2`, on main base `b077bdb`. Preserve the primary/HIL worktrees and the
older docking experiment. This is related work on the deliberate UI trial,
not a new stacked branch or an integration approval.

## User outcome

Create a bench, add a gateway with a wizard, arrange its controller/network/ECU,
build an understandable panel, rehearse virtually, then explicitly connect and
control the servo through the existing guarded gateway owner. Save/reopen the
configuration as one project. The same panel and action definitions should be
used by simulation and physical operation, with physical permission and
actuator declarations remaining separate from saved configuration.

## Overall interaction concept

### Python round-trip slice — 2026-11-01

The next bounded outcome is explicit import of generated version-2 Python
workspace JSON into this trial. Project → Configuration source offers a file
selection, validated preview and Apply to draft. The imported name, status
period, presets and panel replace those fields; topology, participant names and
gateway binding stay intact. Version 2 means panel-driven commands, so import
also clears a prior virtual cycle. Version 1 and cyclic version 3 are rejected
explicitly in this first import path, rather than silently losing information.

Python execution remains an explicit local generator command. No watcher,
automatic code execution, source-file overwrite, rich widgets, general ECU
model or chart-axis changes. The current draft's Python view is a generated
export, not the original source or a bidirectional editor. Apply makes unsaved
draft changes, not changes to an active run; Start is a separate operation.

Deep-lane checks: real Python output → shared parser/composition → native
virtual owner; strict invalid/duplicate/oversized/cyclic near misses; cancelled,
late and stale preview handling; preservation of the saved baseline/topology;
native rendering and reference frontend regressions. AI/API uses the same
composition through optional `workspace_document` on the read-only
`cansim_servo_bench_prepare` tool. One targeted review covers inert import and
stale preview identity. Hardware and full user workflow review remain pending.

### User review refinement — 2026-11-01

After `f0e668c`, the user accepted the topology/icons but found clipped interface
rows and unnecessary separation of Panel and Run. This related UI checkpoint
keeps Bench and Run as the primary views; panel design becomes an explicit Run
editing mode. Project operations live in a persistent menu. A source viewer
shows Python generated from the current draft, with topology/bindings separately
shown as bench JSON. It does not execute Python or change a running definition.
Nodes expand into known message bindings and latest signal values, keyed by
network/node/message; command intent remains separate from received evidence.

Fast-lane acceptance: (1) long candidate labels/paths remain readable and scroll
without collapsing rows; (2) Run shows controls and data together, Edit panel
returns to the same run and remains disabled while active; (3) Python config
and panel text round-trip through the existing generator, including escaped
labels and optional virtual cycle; (4) node/message expansion replaces values
in place and preserves raw-frame selection; (5) native light/dark rendering and
the reference frontend gate pass. No Rust owner, authority, protocol or timing
changes. AI/API impact: presentation of existing typed project/snapshot data;
the same definitions remain accessible via `cansim_servo_bench_prepare` and
existing virtual tools. No new GUI-only execution capability.

Product direction: participant-level real/simulated roles, additional ECUs,
multiple networks and diagnostic rest-bus stubs belong in the general bench
model. The current bounded motor profile does not provide these capabilities.
Keep the current whole-run Virtual/Physical choice explicit until mixed runtime
ownership exists. A disconnected physical ECU must never silently become a
simulation. For a hardware presentation, select Physical deliberately; no
virtual rehearsal is required. This refinement supersedes the three-primary-
view navigation below; earlier verification remains historical evidence.

The top-level workspaces are **Bench**, **Panel**, **Run**, with the project name
and saved/changed state in the title strip. Navigation changes presentation only.
The command strip changes with the workspace. A persistent status strip shows
selected mode, current source/run, recording and any fault/uncertainty.

| Workspace | Main job | Commands and working area |
| --- | --- | --- |
| Bench | Describe the test setup | New / Open / Save project, Add or edit gateway; topology canvas with PC/controller, adapter, network and ECU; properties for the selection. |
| Panel | Make the controls needed for the test | Add button/value/status, arrange widgets, edit labels and select explicit action/signal bindings; preview values clearly marked as preview. |
| Run | Execute the saved setup and inspect the result | Mode, Start/Stop and recording actions; docked Panel, Signals and Nodes; contextual original-frame inspector. |

The gateway wizard has three short pages: **Interface** (supported provider and
endpoint), **Channel** (network/name, supported CAN channel/bitrate), **Review**
(saved intent and compatibility). Listing serial candidates is explicit; adding
a gateway never opens a port, probes, flashes, connects or arms it. USB labels
are candidates, not authenticated role/firmware identities.

The topology represents configured participants. The gateway is an adapter,
not a simulated ECU. The host controller supplies the missing control behavior;
the motor ECU is simulated in Virtual mode and real in the guarded physical
mode. Other protocol families can acquire their own network/port editors later;
unsupported protocols are not presented as operational choices.

Panel creation starts from a useful servo template. Widgets bind to named
actions and the existing typed signal catalogue, not arbitrary JavaScript or
CAN bytes. Dragging has visible drop targets and a keyboard/button alternative.
The first profile has two editable target presets and up to 16 existing
button/value/status widgets. The host retains Start, Stop, Arm, neutral-first
control, Disarm, source identity and faults outside the editable panel.

Run defaults to Virtual. Selecting Physical does not connect. Physical Start
opens a compact review of the exact selected binding and current actuator
declarations; Cancel has no effect. Incoming data updates the same node rows.
Requested intent, correlated controller result and received ECU model status
are separate. A chart dot is received evidence; dashed joins are display
assumptions. Reported model position is not measured servo shaft angle.

After Start, the validated panel is copied onto that exact pre-Arm attempt.
Later editing cannot change that copy. Guarded control remains explicit:
Arm, canonical Neutral 500 first for the powered profile, then deliberately
Disarm; subsequent fresh grants permit named targets 400–600. Stop closes the
measurement and reports actual source/trace/audit outcomes separately. A lost
link, Disarm or Stop is never labelled physical power-off.

## Scope decision: rest-bus execution

The existing virtual scheduler supports one periodic motor command in the
version-3 definition. Existing physical action binding explicitly rejects
cyclic definitions; the gateway grants one target per Arm. The accepted
[measurement policy](../architecture/measurement-run-policy.md) requires a
selected physical cyclic permission profile and audit-failure disposition.

The user selected panel-driven control: send a target when a panel control is
operated. This is the complete first workflow, not a continuous physical sender.
Virtual rehearsal also defaults to panel changes only; the existing optional
virtual cycle remains explicitly labelled. No auto-rearm or physical timer
sender is part of this scope. Other profiles may need periodic traffic later.

## Engineering concept

Keep Tauri/React, Fluent UI and Dockview. Keep the sole Rust virtual owner and
guarded native worker. A strict, bounded Cansim-owned servo-bench document
contains configuration plus presentation placement, never live handles,
authority, preflight confirmations or imported Vector material. Validation
reuses the existing motor workspace, CAN binding and guarded action rules.
Project save/load is explicit inert I/O; execution requires a separate action.
The active run owns a frozen validated definition.

UI commands call structured application/native services. Configuration
validation and virtual execution remain available to AI/API clients through
the same rules. Physical automation remains outside the current MCP grant,
with that coverage gap named rather than a silent GUI-only permission path.
No hardware access, firmware build/flash, actuator power change or incident
retry is authorized by this software implementation task.

## Implementation checkpoints

1. Strict project definition and persistence, real validation/composition tests
   and structured authoring access. No source mutation.
2. Native Bench/gateway wizard and Panel editor, shared project state and clear
   light/dark surfaces; saved/reopened project drives a real virtual run.
3. Guarded physical run controller and new presentation over existing owner,
   copied panel binding, neutral-first workflow, persistent fault/uncertainty
   and original evidence. Verify with actual native producer fixtures and
   external-I/O fakes only; no device opening during development.
4. Native workflow/rendering walkthrough and
   final relevant core/native/reference frontend gates. Powered HIL is a later
   separately confirmed run with fresh preflight and current roles/images.

## Acceptance and evidence

| Claim | Smallest evidence | Near miss / limitation |
| --- | --- | --- |
| One saved project owns valid setup and panel | real parser/validator/save/reopen + virtual owner composition | duplicate/unknown fields, malformed bindings, existing file, no source side effects |
| Adding hardware is a wizard, not permission | UI/native boundary tests with counted fake opener | cancel, stale binding, unsupported provider/channel; no physical proof |
| Panel controls use copied named bindings | real definition -> owner -> native DTO -> new renderer | stale draft/reply, wrong run, invalid widget/target, edits during active run |
| Run commands cannot be replayed by UI layout or polling | focused controller tests and targeted adversarial review | duplicate clicks, wrong identity, lost Start/bind/command/Stop reply, late polls |
| Powered profile preserves current guards | existing owner plus changed composition tests | missing declaration, non-neutral first command, out-of-range presets, audit/source fault |
| User can find the next step and read current values | actual native light/dark workflow and populated screenshots | no claim of user-study, broad accessibility, physical motion or throughput |

Use the deep lane for configuration/lifecycle/authority boundaries: red-first
tests, independently compilable checkpoint commits, one targeted read-only
review of identity and uncertain-control recovery before the final gate.
Reuse existing producer fixtures and record software/HIL evidence separately.

## Verification receipt — 2026-11-01

Implementation uses the shared Rust owner and native bridge, not a standalone
mockup. Native macOS walkthrough at 1280 × 820 logical size verified:

- Gateway wizard Interface → Channel → Review with an explicitly fake endpoint
  `/dev/cansim-review-only`; the configured gateway was draggable and Arrange
  restored its position. No serial enumeration/open was performed.
- Panel labels, an edited 550-tick high preset, add/remove a value widget, native
  pointer reordering with the moved control remaining selected, and the up/down
  alternative. Saving and reopening retained labels, targets and order.
- Starting that edited project loaded the real native virtual owner. High then
  Step reported 550; Low then Step reported 400, with position reaching 60 at
  600 ms. Two node rows updated in place. Legend toggling and selecting the
  received sample showed original frame #36, CAN 0x101,
  `3C 00 90 01 03 05 64 00`. Stop and Save recording completed.
- Light and Dark, separated settings, closing/reopening Signals and restoring
  the default split preserved the stopped recording. The run source remains
  visible even when the editable project changes.
- Physical review displayed the exact fake endpoint, disconnected/unpowered
  and powered choices, GPIO/hash and six unchecked declarations. Connect stayed
  disabled; Cancel left Sessions empty. No hardware was accessed or commanded.

Panel HTML drag was unreliable in WKWebView and was replaced with pointer
capture and rectangle hit testing. A final pane-tab drag also failed to move
reliably. Its replacement uses pointer capture, visible group/split previews,
and Dockview's public move API; Dockview retains layout ownership and storage.
Threshold, cancelled gesture, outside drop and valid group-drop tests pass.
After manual unlock, native dragging grouped Nodes with Signals and split it
back below the chart. Closing the custom tab and restoring the default worked.
The library’s registered default-tab serialization initially triggered the
strict preference validator; a failing regression and exact-name allowance
fixed that. The grouped layout then survived leaving Run and returning, with
the same stopped recording and values. Foreign tab names remain rejected.

Local ignored screenshots in `target/workbench-reset-evidence/`:
`servo-bench-dark.png`, `servo-panel-dark.png`, `servo-run-light.png`, and
`servo-physical-review.png`, plus `servo-run-dark.png` after the final pane-tab
fix. These are native implementation captures, not concept images.

Final software gates passed:

- `cargo xtask check` (core format/lint/tests and 339-file docs check).
- `cargo test -p cansim-desktop`: 131 passed, including the real native
  project-to-virtual owner and project-to-guarded powered-cycle compositions.
- `cargo clippy -p cansim-desktop --all-targets -- -D warnings`.
- Reference Node 24.21.0 / npm 11.19.0: frontend build and full
  `npm run test:frontend`; focused `npm run test:reset` repeated after final
  pointer and source-label edits. Build retains a nonfatal 815.44-kB reset
  chunk warning (208.44 kB gzip); no startup performance claim.

The first core pass caught two catalogue-count expectations after the read-only
API addition; these were corrected and the complete core check then passed.
A targeted independent read-only review of attempt identity and uncertain
control found two issues: lost-Start reconciliation and incomplete gateway
identity checking. Both were fixed with regressions. Healthy polling never
clears uncertain command authority; explicit reconciliation requires closed
native resources, and binding now validates provider/channel/bitrate plus exact
endpoint/network. Review did not perform hardware actions.

## Handoff

Concept and panel-driven scope are implemented on `codex/workbench-reset`.
Keep this as an isolated UI trial pending user workflow review. No push/merge has been performed. Primary/HIL and older
UI worktrees remain untouched. Hardware verification still needs a separately
confirmed current bench/preflight; the unresolved gateway investigation is not
closed or fixed by this UI work. Arbitrary participants/protocols, native
popouts, continuous physical traffic and general model editing remain outside
this first servo profile.

## User-review refinement evidence — 2026-11-01

The related frontend-only refinement is implemented and verified:

- A synthetic 12-interface rendering fixture reproduced the original clipping:
  rows were 26 px high with 56–76 px scroll content, and label bounds exceeded
  the row. With the repaired CSS, long rows were 90/130 px high, all label bounds
  fit, and the 252 px list scrolled over 1208 px of content. Light and Dark
  passed. This is browser rendering evidence, not device enumeration or native
  hardware verification. The same nonshrinking rule fixes saved-project rows.
- `reset-refinement.cjs` starts from the real bench template, exports current
  presets/labels/order, and runs the existing Python generator. Both on-demand
  and 20 ms virtual-cycle documents round-trip. Quotes, Unicode, backslashes,
  hyphenated action IDs and code-like labels remain data; an unknown signal is
  rejected. Component checks cover the two main tabs, disabled project mutation,
  inert interface selection, stable node rows and raw-frame selection.
- Native macOS review reopened the saved 400/550 project through Project,
  entered Edit panel and returned to the same stopped/saved 1.0 s run. Source
  showed the actual draft and panel order. Node/message expansion, collapse and
  raw link #60 displayed original bytes `64 00 90 01 03 09 64 00`; the measurement
  stayed stopped. Light and Dark remained readable. No serial listing/open,
  connection, Arm, TX or hardware command was performed.
- Reference Node 24.21.0 / npm 11.19.0 `npm ci`, frontend build and complete
  `test:frontend` passed; docs checked 339 Markdown files and diff checks passed.
  The reset bundle retains a nonfatal size warning (820.85 kB, 210.07 kB gzip).
  No Rust owner changed, so the preceding native/core behavioral evidence was
  reused rather than claiming a new HIL or performance result.

Ignored screenshots are `refined-run-light.png`, `refined-run-dark.png`,
`project-python-dark.png` and `interfaces-fit-dark.png` under
`target/workbench-reset-evidence/`. The rendering fixture is retained there in
`interface-fixture/`. Source viewing is export-only; Python reimport, arbitrary
ECUs/networks/diagnostic behavior and mixed physical/simulated execution remain
open under M4/W5/L3a. The trial remains local and unmerged.

## Python round-trip evidence — 2026-11-01

The explicit v2 import is implemented. Tests first failed on the missing shared
composition and preview/apply methods, then passed with the implementation.
The shared parser tests cover preserved gateway/network/participants/positions,
changed setup, cleared cycle, canonical save round-trip, duplicate/unknown
fields, target range, oversized input and v1/v3 rejection. MCP uses that same
composition and leaves an empty owner's revision at zero. Native integration
runs the real Python generator with a custom action ID, panel title and 50 ms
status period, then loads the prepared bench into the real owner: target 550,
position 5 at 50 ms. Preparing the import creates no run; a running owner still
refuses replacement.

Frontend checks cover preview versus apply, saved baseline preservation, stale
draft refusal, invalid files replacing earlier previews, size and strict UTF-8
checks, active-operation disabling and closing during file read/validation.
One targeted independent read-only review of inert import and stale identity
returned PASS with no actionable P1/P2 findings. A final visual cleanup reduces
repeated text, uses one primary Apply button and retains the selected filename.

Native macOS verification used only generated fixture files. Invalid JSON was
rejected; valid Python labels and 400/550 presets appeared in the preview and
panel editor after Apply. Save created a separate project version. Virtual
Start → High from Python → Step reported target 550 and model position 10 at
100 ms, with original status frame #8 `0A 00 26 02 03 00 64 00`. Stop/Save
completed. Light/Dark import previews fit; Cancel retained the saved draft and
stopped run. Reopening the imported project retained its definition without
restarting the measurement. The app is left on the saved, stopped virtual
result in Dark. A native path-entry sheet stopped accepting automation input;
restarting the idle app and selecting the file in the remembered directory
completed the walkthrough. This was not a workspace/import validation failure.

Final gates passed: `cargo xtask check`, all 132 native desktop tests, strict
desktop Clippy, reference Node 24.21.0/npm 11.19.0 clean install/build and full
frontend aggregate. After the UTF-8 and visual refinements, the frontend build
and reset regressions passed again. Docs validate 339 Markdown files. The reset
chunk retains a nonfatal size warning (824.64 kB / 211.17 kB gzip); no performance
claim. Logs are ignored `target/python-import-*.log`; native screenshots are
`python-import-preview-dark.png`, `python-import-preview-light.png` and
`python-import-run-dark.png` under `target/workbench-reset-evidence/`.

No serial enumeration/open, hardware control, firmware or HIL changes. No
push/merge. Full user workflow review remains pending. Rich widgets, configurable
chart axes/colors, arbitrary participants and a persistent source-folder link
remain later slices; this checkpoint does not implement them.
