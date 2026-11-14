# Engineering workbench usability — 2026-11-02

Related continuation of the local `codex/workbench-reset` trial at `a439bcd`.
No push/merge permission; preserve the primary, HIL and earlier UI worktrees.

## Outcome

Make the existing Bench → Run workflow useful for engineering without adding
another permanent navigation area. Keep a populated Run view readable, retain
original observations, and make Python authoring and saved results discoverable.

## Bounded checkpoints

1. Chart options in one contextual dialog: signal colors, overlay/stacked layout,
   automatic/manual ranges, retained selectable colored legend and original
   sample markers. Dashed joins remain display assumptions, including gaps.
2. Python-defined input control (numeric field and slider, explicit Send) and
   read-only gauge. Bounds and bindings are shared validation, not UI authority;
   staging never sends. Existing presets and documents remain usable.
3. Project source access: locate the external Python folder, make generated
   draft export distinct from original files and the frozen run definition.
4. Saved recordings: catalog and read-only review, with source identity and raw
   evidence, separate from the live run and its controls.

No general vehicle designer, mixed-unit inference, arbitrary participants,
physical cyclic sender, Python execution inside the app, hardware access or HIL.

## Verification and API impact

Deep lane for new configuration/control and recording boundaries. Start with
focused failing tests and meaningful near misses; use real generated Python and
native virtual fixtures. Presentation preferences do not mutate measurement
facts. New input semantics must be shared by application, native and virtual
API; physical automation remains unavailable to MCP. Read-only recording
review uses existing storage owners, never replaces or controls a live run.
One targeted independent review of input validation/frozen ownership and saved
review isolation precedes the final relevant core/native/frontend gates.
Native light/dark rendering and a virtual end-to-end walkthrough verify actual
interaction. User usability review and physical servo evidence remain pending.

## Implementation and boundary evidence

| Boundary / acceptance | Evidence and near miss | Remaining limit |
| --- | --- | --- |
| Chart preferences → real sample geometry | `reset-chart-options.cjs`: persisted options, unit grouping, manual/auto bounds, original points and invalid preferences; real chart component regression retains frame selection | Native final layout/theme walkthrough pending; no representative high-rate claim |
| Python → validated panel → native/API input | `reset-rich-panel.cjs` executes the real generator; `rich_panel_contract` validates frozen bounds, step and real virtual status; MCP contract sends 550, then receives position10/target550 after100 ms | Fixed motor target binding in ticks, not arbitrary signal input or measured shaft position |
| UI staging → exact run command | Rich-control test verifies slider/number do not send, blank/off-step/disabled controls cannot send; native DTO regression checks invalid/stale admission and received gauge value | Final native input gesture walkthrough pending |
| Declared input → guarded owner | Existing frozen action map, exact attempt, neutral-first and powered400–600 checks; native test rejects widened valid virtual input and canonical-neutral alias | Software checks only; no physical send, servo motion or HIL proof |
| Source navigation → local version metadata | Native folder test rejects incomplete/relative/nonregular source files without execution; frontend test retains separate version links and unchanged portable JSON | No watcher, execution or portable source copy; developer example path needs this checkout |
| Saved artifact → immutable reader → separate UI | Actual native page fixture consumed by `checkedPage`; pending/lost/foreign/malformed replies retain job/handle; native repeated open/release beyond4 checks unchanged files/live state | Virtual recordings only, loaded-page chart, no replay or physical recording browser |

## AI/API coverage

- **Covered:** `cansim_virtual_input` exposes the declared ID, integer value,
  exact session and revision. Input metadata is discoverable in the snapshot.
  UI and MCP share the validated application operation, including virtual
  recording jobs and v3 staging semantics. Read-only clients cannot send.
- **Covered:** existing recording discover/open/page tools plus
  `cansim_recording_close` provide the review lifecycle without filesystem path
  access, live-run mutation or file deletion. Native and MCP release the same
  owned reader handle. Close refuses while any job is active; an already issued
  same-owner handle can be closed again after an uncertain reply.
- **Presentation-only:** chart colors/scales and folder links are local view and
  file-manager preferences. Source definitions remain available through the
  existing JSON preparation/import interface and explicit Python generator.
- Physical automation remains unavailable to MCP; this batch adds no physical
  permission. Old widget definitions stay compatible; older binaries reject
  newly introduced widget kinds. The legacy panel entry does not render the
  target input; the fresh entry and virtual API are the supported trial paths.

## Review and checkpoint

One targeted read-only review (GPT-6.1 Terra, medium) covered frozen input
validation/authority and historical-reader ownership. Its P2 finding was a
reader-handle leak after timeout, lost poll or invalid page. The repair retains
admitted jobs through uncertainty and acquired handles before page validation;
Done/change-selection releases the exact handle. Focused regressions and the
same review's closure passed. The reusable rule is recorded in
[harness lessons learned](../engineering/harness-lessons-learned.md).

All four implementation checkpoints are complete as a local software checkpoint.
Final gates pass:

- `cargo xtask check`: core format, strict lint, deterministic tests and340
  Markdown checks (`target/usability-core-gate.log`).
- Reference Node24.21.0/npm11.19.0 clean install, TypeScript/production build
  and the complete frontend aggregate (`target/usability-frontend-gate.log`).
- Native desktop135 tests pass (`target/usability-native-gate-final.log`),
  strict all-target Clippy (`target/usability-native-clippy.log`) and the reset
  native build (`target/usability-native-build.log`). An initial new test assumed
  refused inputs could not advance the operation revision. The existing owner
  correctly retains a refusal receipt; the test now checks unchanged engine
  time/commands and stale-revision refusal, without changing owner behavior.
- The actual read-only socket close/reopen regression passes separately
  (`target/usability-recording-api-close.log`): foreign handles refuse, repeated
  close is safe, later page access refuses and reopening retains identical facts.
- Final docs and whitespace checks pass. Primary user edits and the separate
  HIL worktree were inspected read-only and remain untouched.

## Remaining acceptance and exact resume action

The Mac locked before the final native walkthrough; automatic unlock failed and
manual unlock was requested. **Final rendering and folder-reveal checks remain
pending**, so this is not full native usability acceptance. The earlier native
virtual run verified the existing Python import with550 target and position10;
that is not final rich-input/recording-review proof. No physical hardware,
serial enumeration/open, Arm, flash, reset or servo motion was performed.

After unlock, quit the idle fresh-workbench app through its UI, refresh only its
owned trial bundle from the built reset binary, then relaunch. The bundle is
`target/debug/bundle/macos/Cansim Fresh Workbench.app`; Vite uses port1424.
Create a new rich-example project, link/open the example source folder, save and
reopen its version. In Virtual Run stage550 (verify no command), Send, Step100ms
and verify target550/modelposition10. Check stacked/manual/color options and
raw selection in both themes, Stop/Save, then review its saved facts and close
back to the unchanged run. Retain screenshots under
`target/workbench-reset-evidence/`. Restart is required to load the new native
commands; the existing process still uses the previous binary.

User usability review and physical servo evidence remain separate. This related
local trial has no push/merge authorization. Do not broaden into new protocols,
participants or physical operation from this checkpoint.
