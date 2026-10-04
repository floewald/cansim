# Virtual workbench foundation

## Outcome

Turn the existing virtual motor tracer into the first Cansim **project
workbench**. It must make a simple virtual setup understandable before it
attempts generic physical transmission, general rest-bus simulation, or a
panel/scripting system.

The initial project is intentionally fixed and local: one virtual logical CAN
bus, a controller, the simulated `motor-v1` ECU, the included command-only DBC
definition, and the existing deterministic scenario. Commands are Classic CAN;
status is CAN FD. This is not the Classic-only `motor-target-v1` ESP fixture,
and the logical simulation has no configured or measured physical bitrate. It is a
real application projection of the current engine, not a second simulation or
a UI-only mock.

## Decisions to make before implementation

1. **Project model and persistence:** decide the smallest Cansim-owned project
   manifest, its version/migration rules, and how it references imported DBC
   material without copying Vector project semantics. This closes the first
   useful part of F4.
2. **Information architecture:** the discussion now selects `Hardware`,
   `Bench`, `Operate`, and `Analysis` workspaces. Trace, graphics, signals and
   recordings are related analysis views, not competing top-level tasks.
   See the [window shell checkpoint](workbench-window-shell.md). Tests is
   later; physical selection and authority remain explicit in Operate.
3. **Topology meaning:** decide which node facts are canonical in v0: name,
   type (`simulated`, `physical`, `passive`), attached bus, run state, and
   source/provenance. A topology view must project this model; it must not
   invent connectivity based on observed frames.
4. **Trace interaction:** one selected raw event must link trace row, decoded
   signals, graphics cursor, and inspector. Signal views remain projections;
   raw evidence and health/loss facts stay visible.

## W1 checkpoint — fixed application read model

The first implementation deliberately closes only the read-side portion of
the project decision. There is no user project manifest, serialization,
migration or path-taking import yet; these remain F4 decisions.

- [x] W1.1 Application exposes a bounded fixed `motor-v1` project snapshot
  through the existing completed `MotorDemoSession`, including stable typed
  bus/node/definition identities and the selected preset/session state.
- [x] W1.2 Bus and actor identities use the fixture's composition constants;
  topology is not inferred from received IDs or duplicated in the UI.
- [x] W1.3 Definition revision and selectable signals derive from the actual
  embedded DBC projection. State explicitly that this DBC does not decode FD
  status; do not invent a position signal in its catalog.
- [x] W1.4 Passive repeated reads preserve trace, virtual time and plant state;
  unknown object identities return no selection, not a fallback object.
- [x] W1.5 Focused independent review, application tests and final relevant
  local gate; record evidence before commit.

All sources/nodes are virtual/simulated. Session state means the named preset
has completed, not that a continuously running simulation or physical device
is connected. The bus describes the exercised Classic-data/FD-data forms;
bitrate/wire timing is not modeled. Reading a project grants no action and
cannot select, open or arm a physical adapter.

Non-goals for this checkpoint: desktop layout/DTOs, editable topology, generic
transmit, recording controls, automation transport, and LIN implementation.
W2's information architecture still needs discussion before UI implementation.

Focused verification: `cargo test -p cansim-application --test
virtual_workbench_project_contract`, then one review and `cargo xtask check`
at this completed foundation checkpoint. No hardware commands.

### W1 acceptance evidence — 2026-10-03

`MotorDemoSession::project_snapshot()` is implemented in the application layer.
Four new contract tests first failed on the absent API, then passed; three
existing DBC projection tests also passed after sharing their import/catalog
helper. A focused independent review found no actionable issues, and the final
`cargo xtask check` passed formatting, Clippy, deterministic tests and all 93
Markdown files. No firmware, serial port or physical bus was accessed.

| W1 claim | Exercised evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Topology/provenance matches the real virtual composition. | `fixed_topology_uses_fixture_composition_and_matches_raw_observation_scope`; both actors/frame forms must actually appear. | Empty or controller-only traffic cannot vacuously corroborate both actors. | Editable topology, physical connectivity and wire timing. |
| DBC catalog is shared, not UI-invented. | `embedded_definition_catalog_matches_existing_projection_and_cannot_claim_fd_position` plus existing DBC tests. | FD status has no DBC match or invented position signal. | Additional definition profiles or ARXML. |
| Unknown typed selections do not select another object. | `unknown_typed_selections_return_none_without_substituting_fixed_objects`. | An ESP fixture name is not an alias for this virtual profile. | Saved project identity/migration. |
| Inspection is passive and deterministic. | `repeated_reads_preserve_completed_time_plant_journal_head_and_paging_for_both_presets`. | Repeat reads cannot consume the next trace page or move the plant. | Live runtime, desktop mapping or HIL behaviour. |

Checkpoint branch: `codex/virtual-project-read-model`. Resume verification with
`cargo test -p cansim-application --test virtual_workbench_project_contract`;
do not rebuild a second project model in the frontend. Next is the W2 layout
discussion, then a thin backend DTO and virtual workbench shell. H2 native-window
and fault/recovery checks remain separate, and servo HIL waits for a verified
supply. LIN/other protocol adapters need their own selected profile, software
contracts and hardware evidence; this snapshot does not validate them.

## First layout

### Window shell checkpoint

The first [window shell](workbench-window-shell.md) adds workspace navigation,
contextual toolbar and theme tokens around existing fixture views. It is not
the complete W2 application-project DTO/layout: Hardware/Bench are explicit
placeholders, Analysis retains its older inner composition, and Operate keeps
the separate guarded tools. Visited physical components are hidden rather
than unmounted on navigation, preventing a view switch from stopping H1.

The desktop design now requires selected independently detachable views across
monitors, with live/recording source identity and shared inward session
ownership. That requirement supersedes the earlier single-window-first
assumption below; detachment itself is still a later implementation slice.
Green is restricted to the top brand over neutral grey surfaces. A narrow
left activity bar now switches the existing workspaces, with neutral selection
and on-demand Settings at its bottom. Settings contains System / Dark / Light
appearance in a separate full-width view, not a permanently opened sidebar;
it does not replace Hardware configuration. The header's View disclosure
toggles existing charts and raw traces without unmounting session owners.
Live node monitoring is pending W3. User-adjustable signal colours, scaling
and display precision follow the chart tracer bullet.

### UI design entry point — application foundations now available

The [pre-UI checkpoints](pre-ui-diagnostics-and-bindings.md) bring the earlier
UI-first proposal to a concrete discussion point. The first shell's workspace
grouping is now selected; the inner engineering views still need design and
application integration. Do not build another frontend-owned
project, recorder, readiness engine or simulator.

| Candidate view | Existing application service | Keep explicit / decide before UI coding |
| --- | --- | --- |
| Setup / Network | W1 fixed virtual topology; pure physical receive intent/assessment | Virtual and physical fixtures differ. No editable manifest, device discovery or applied configuration yet. |
| Trace + inspector | Bounded virtual/physical raw pages and scoped cursors | Use canonical fact identity; loss/health is not a CAN payload or decoded signal. |
| Graphics | Fixture projections with raw links and physical continuity segments | Physical position is fixture-decoded, not ARXML or measured shaft angle; the embedded virtual DBC has no FD position signal. |
| Recordings + diagnostics | Private virtual/physical reopen; finite incremental CLI capture; bounded typed physical diagnostics | Decide native capture controls separately. Artifact completion, unknown retention and historical evidence stay distinct. |
| Panels | Existing separate guarded H2 motor application session | First decide how a small fixture-specific panel sits on the base shell. No generic panel authoring or automatic physical selection/arming. |

Next discussion: validate the shell, then prototype the engineering chart and
linked inner views before adding native capture controls. Start with fixed/
resizable regions while preserving the explicit multi-monitor requirement;
saved docking layouts follow actual usage. Hardware settings display desired
versus observed state and explain
blocked actions; never turn a historical profile match into a live Arm enable.
The application diagnostic summary is available for future DTO/API adaptation;
no external automation transport is implied. High-rate recording, generic TX,
project persistence and broad protocol support remain subsequent slices.

The current shell names are Hardware / Bench / Operate / Analysis. Analysis
will combine signal browser, graphics, raw trace and context inspector; a
detached view must keep its own source label. The compact shell status strip
currently describes navigation only, not canonical recording/session health.

The first release need not implement docking or saved user layouts. Fixed,
resizable regions are sufficient if the selected object and its source are
always obvious.

## Deliberate non-goals

- No arbitrary CAN sender, cyclic hardware TX, or hardware auto-discovery.
- No ARXML import, Vector `.cfg` compatibility, replay-as-simulation, or a
  general scripting runtime.
- No general panel designer yet. The guarded motor control remains a
  fixture-specific HIL panel that later lives inside the workbench.
- No claim that a topology diagram proves ECU behaviour, electrical wiring, or
  physical source completeness.

## Incremental delivery order

1. **W1 — project read model:** an application-owned fixed virtual project
   projection, including bus/nodes/definition/scenario metadata and source
   labels. No persistence or UI layout yet.
2. **W2 — workbench shell:** render navigation, topology, trace, inspector,
   and bottom health strip from W1. Reuse the deterministic motor fixture.
3. **W3 — linked trace views:** synchronize selected raw fact, decoded signal,
   graphic cursor, and health/loss explanation through stable journal identity.
4. **W4 — controlled virtual actions:** introduce named-message/signal intent
   and one-off/cyclic virtual send through application policy. This is the
   precursor to, not an implementation of, generic physical TX.
5. **W5 — declarative rest-bus nodes:** periodic publications and
   receive-triggered rules run on virtual time and are recorded as ordinary
   evidence. Complex scripting and general panels remain later lanes.

## Evidence matrix

| Acceptance claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Workbench data comes from application/domain state, not duplicated UI simulation. | W1 application test plus W2 backend DTO test. | Unknown node/definition identity is rejected, not silently substituted. | Persistent user projects and imported artifact migration. |
| The selected raw trace fact remains the anchor for signal/graph/inspector projections. | W3 deterministic fixture test and focused desktop test. | Loss/health facts never pretend to be frame/signal values. | Representative live/high-rate rendering. |
| Virtual actions do not grant physical transmit capability. | W4 policy test and command-surface inspection. | A physical adapter/source token is rejected by virtual actions. | Generic physical TX and adapter capability negotiation. |
| Simulation remains deterministic. | W5 repeat-run virtual-time test. | Same-time node work has stable explicit ordering. | CAN arbitration/wire timing or physical ECU fidelity. |

## HIL relationship

The H2 motor tracer remains a separate, opt-in hardware proof. Its successful
Arm → target → status → Disarm evidence will populate a future guarded HIL
panel; it must not determine the workbench's ordinary navigation, simulation,
or project model.
