# Linked workbench implementation — virtual command area

User accepted the left activity bar, top command area and light/dark direction
from the [concept](workbench-design-concept.md), and requested implementation.
Continue `codex/linked-workbench-focus` from checkpoint `97988be`, independently
of the paused HIL branch. This is the first production virtual slice, not a
rewrite of the guarded measurement UI.

## Outcome and checks

1. Existing virtual Start/Advance/Stop/Save/New/Refresh controls appear once in
   a clearly labeled, persistent top command area, including across workspace
   and Settings navigation. They retain the existing owner, revision checks,
   disabled states, and uncertain-Stop behavior. Empty workspace presents no
   misleading live state. Active storage, uncertainty and run fault remain
   visible even away from Bench. No action occurs on navigation or layout.
2. Bench has a show/hide workspace browser holding existing workspace setup;
   the movable panel, graphics and trace retain identity and layout. Selecting
   an existing raw trace row and a chart marker links the same raw sequence.
   Opening, hiding or changing views does not control the run or AI grant. Setup remains
   discoverable before load.
3. Both light and One Dark–inspired themes have differentiated shell, working
   surfaces, readable signals, controls and errors; labels convey states. Left
   workspace icons stay in place. Actual virtual data, not placeholder concept
   content, occupies panes. Guarded controls remain owned and guarded as before.
4. Regression exercise uses actual React and native-produced virtual fixtures,
   including in-flight/failure/uncertain Stop, navigation and browser toggles;
   focused shell/guarded suites, reference frontend gate, docs/diff and actual
   rendered virtual flow in both themes are recorded. No hardware or serial.

| Boundary / risk | Evidence and near miss | Not proved |
| --- | --- | --- |
| Toolbar target and virtual owner | Real React portal with native-produced fixture; duplicate admission blocked, uncertain Stop checks exact identity, target survives navigation | Physical work or multi-window hardware |
| Setup browser and pane identity | Real component toggle, no native calls; preserved selection, recorder and panel across switches | Usability study / full workspace browser |
| Presentation and theme | Shell/guarded component regressions, contrast checks, populated virtual render | Cross-platform accessibility or HIL |

AI/API impact: **presentation-only**. Same structured shared desktop/MCP
services, owner, revisions, recording result and permissions; no new operations
or physical authority. Remaining authoring and physical API gaps are unchanged.

Non-goals: new backend/service/schema, hardware preflight or access, global
physical lifecycle, fake controls, generic docking framework, new recording or
signal semantics, or a complete implementation of every concept detail. The prototype's richer
inspector and contextual graphics toolbar remain later work.

## Software checkpoint — 2026-10-28

- Virtual toolbar and trace-selection checks failed before implementation and
  pass afterward. Actual React reconciler checks keep the toolbar outside the
  hidden Bench document, preserve the raw selection through navigation/browser
  toggles, and issue no native action for these gestures. Lost admission still
  blocks Advance; Stop retains the existing revalidation and identity guard.
  Faulted-without-detail and failed-recording-without-detail remain visible in
  the toolbar. The real React consumer uses the relocated Start and recording-inspection
  controls with native-produced managed-recording snapshots, including saved
  evidence. The broader focused suite exercises Stop and Save admissions.
- Shell theme/navigation, guarded-v2/300-poll reconciliation and H2 fault
  regressions pass. One bounded diff review inspected virtual owner identity,
  guarded handler/disabled expressions and lifetime; the portal relocates only
  UI, and physical components remain mounted/guarded. No extra review round.
- Reference Node24.21.0/npm11.19.0 frontend clean install/build/full aggregate
  passed with unchanged sampled Git state; final row is `passed` in
  `target/cansim/validation/1793186701253652000-19482-0/receipt.tsv`. After the
  gate, only the focused test was strengthened to exercise the producer fixture
  through the portal; that focused test passed. Documentation checks pass.
- Browser render used the actual shell and virtual components with an isolated
  bridge stub returning the cyclic fixture and refusing mutations. At1180×820
  both themes show the top controls and full time axis beside Panel; Raw trace
  still needs vertical scrolling. Settings/theme, browser toggle and retained
  toolbar were inspected. Screenshots are ignored
  `output/playwright/implemented-virtual-{dark,light}.png`. This is browser
  fixture evidence, not a real native run, recording, or an accessibility audit.
  The settings read in this fixture was deliberately refused. Temporary fixture,
  browser, app and dev server were closed.
- Native virtual walkthrough is **pending**: Mac was locked and automatic
  unlock failed. User was asked to unlock; no native interaction was performed.
  Once available, run the generated Python panel through Open → Start → target
  → Advance → chart/raw selection → Stop → Save, in both appearances, including
  navigation while running. Do not substitute browser evidence for that check.
  No hardware, serial, physical mutation or AI grant. Rust/native code unchanged.

## Signal legend feedback — 2026-10-28

User asks for a directly selectable legend, signal names colored like their
lines, and clearer, squarer checkboxes. For the two-signal virtual chart, show
both signal selectors beside the chart controls without a disclosure. Checkboxes
change plotted visibility only; they do not select a raw frame or affect the
run, capture or API. Names keep their series colors in both themes and remain
readable with checkbox state and labels, not color alone. Retain the searchable
catalog on other charts. Update the offline concept to demonstrate the same
interaction. Test visibility/independent series/raw selection, light/dark
rendering and keyboard/checkbox state; native visual acceptance remains pending.

Legend checkpoint evidence: `test:chart` was RED for the missing visible
selectors and passes with two independently controlled series. It checks that
names use their corresponding series color, visibility leaves the other series,
raw selection and input samples unchanged, and the full searchable catalog
uses a clickable signal label. Virtual workspace and chart viewport regressions
pass. Reference Node24.21.0/npm11.19.0 frontend install/build/full aggregate
passed with unchanged sampled Git state, final `passed` in
`target/cansim/validation/1793188621912988000-23197-0/receipt.tsv`. A later
focused test strengthened the unchanged catalog label assertion and passed.

Browser inspection used actual virtual components and an isolated bridge stub
with the cyclic fixture. At1180×820, both themes show the square checkboxes and
colored names; mouse unchecking removes only the matching lane and Space restores
it. The offline concept was also checked with one signal hidden and restored.
Screenshots are ignored under `output/playwright/virtual-selectable-legend-*`
and `output/playwright/concept-selectable-legend-*`. The fixture refuses native
mutations. Browser, temporary fixture and servers were closed. This is not a
native UI, full accessibility or user study pass; the native walkthrough and
remaining concept-to-production work are still pending. AI/API impact remains
presentation-only; hiding a plotted signal is not data deletion or execution.

## Side legend feedback

Place the virtual chart's selectable legend to the right of the graph, following
existing workbench precedent. Keep each colored signal name and square checkbox;
show its last loaded value, unit, sample time and raw reference, or an explicit
empty state. These describe retained observations, not a live freshness claim.
Visibility remains a presentation action. At constrained widths keep controls
reachable and let the plot scroll instead of shrinking labels into illegibility.
Update the concept and guide, exercise independent toggles and missing samples,
and inspect light/dark browser rendering. The native virtual check and broader
concept-to-production work remain pending.

Side-legend checkpoint evidence: `test:chart` first failed on the missing side
legend, then passed for independent visibility, colored names, last value/time/
raw reference, empty series and an invalid latest sample. Chart gesture and
virtual workspace tests pass. Reference Node24.21.0/npm11.19.0 frontend clean
install/build/full aggregate passed with unchanged sampled Git state; final
`passed` is in `target/cansim/validation/1793194530279530000-27061-0/receipt.tsv`.
Documentation/diff checks pass.

Browser rendering of the actual virtual components with the controlled cyclic
fixture at1180×820 shows the side legend and full time axis in light and dark;
checkbox mouse and Space interaction preserve independent signal visibility.
The mock bridge refuses mutations. The offline proposal was also rendered at
1440×900. Screenshots are in ignored `output/playwright/virtual-side-legend-*`
and `output/playwright/concept-side-legend-dark.png`. The layout may still need
horizontal scrolling in narrower panes. This remains browser fixture evidence;
native virtual walkthrough and broader proposal implementation remain pending.
No serial, hardware, native operation or AI grant was used. The side legend is
presentation-only and does not change source evidence or application APIs.

## Selected frame inspector

Add a compact inspector alongside the virtual work area. A chart marker or raw
row selects the same observation; the inspector shows the original bytes and
time, with model status only when a retained status has that exact raw sequence.
Explain empty and evicted selections without substituting a newer status. Keep
the existing dock, controls and guards; stack the inspector on narrow screens.
Exercise real native-produced virtual fixtures, selection/eviction and run
replacement. AI/API impact: presentation-only, no new service or authority.
Native visual review and remaining toolbar/browser polish stay pending.

## View focus controls

The top command area exposes All, Panel, Graphics and Raw trace views. Choosing
a view changes presentation only, preserves dock order, selection and running
state, and never calls the native owner. Controls remain available when the
setup browser is hidden. Verify single-view and return-to-All with real virtual
fixtures, including a running owner and unchanged selection; keep fault and
recording notices visible. AI/API impact: presentation-only; no new operation
or authority. Native review remains pending.

## Workspace browser polish

Show the loaded workspace name and real Panel/Graphics/Raw trace destinations
in the left browser. These use the same focus state as the top view controls;
setup, recovery and AI access remain reachable. Style disclosure controls as
clearly bounded buttons instead of relying on a subtle triangle. Selection and
navigation are presentation-only and issue no application commands.

Fixture checkpoint: component regressions exercise shared selection, a status
frame, a command near miss, an evicted raw frame, view changes and unchanged
native call counts. The real React virtual components were also rendered with
the native-produced cyclic DTO and a bridge stub that refuses mutations. A
chart marker populated the matching inspector; view switching, Settings and
light/dark appearance were inspected. Screenshots are under
`output/playwright/workbench-focus-{dark,light,narrow}.png`. Narrow panes may
still need horizontal/vertical scrolling; hiding the browser gives more room.
This is virtual browser evidence, not native rendering or hardware evidence.
The native walkthrough, design review and additional visual convergence with
the concept remained open at this checkpoint.

The initial frontend gate exposed improper reuse of the brand accent for view
and focus controls; the shell regression passed after using the focus token.
Reference Node24.21.0/npm11.19.0 clean install, build and full frontend suite
then passed in `target/cansim/validation/1793195441170326000-30631-0`.

## Shared-scale virtual plot

The approved concept overlays virtual position and target on a single time and
value axis. Opt in only for the virtual chart, and only when every series has
the same unit and finite, equal bounds. Otherwise retain independent lanes.
Each series keeps its own observed markers, connectors, visibility and raw
selection; loss/time-reset breaks and viewport gestures remain unchanged.
Check same-scale geometry, mismatched units/bounds, toggles, invalid points and
selected raw identity, plus the producer fixture and chart gesture regressions.
AI/API impact: presentation-only; no source, decoding or control change.
The browser fixture is not native rendering or hardware evidence. Review risk:
an incompatible scale could misrepresent values; stop after verifying fallback
and separate existing charts remain unchanged.

Native check after manual Mac unlock: a fresh development executable and source
were packaged in a temporary test app. The generated Python servo workspace
opened once (initially pending, eventually ready); Start, High preset and
Advance100ms produced target600/model10 at raw#8. The shared chart, color-matched
legend and linked inspector rendered in dark; a legend toggle hid/restored the
target marker. Raw trace selected command#4 and its inspector did not borrow
status values. While running, Settings retained Stop and showed the same run;
light appearance rendered the trace/inspector, and the selected frame survived
navigation. Stop and Save completed with nine finalized facts in the default
app-managed recording folder. Original dark appearance was restored, and the
owned app/server closed. The saved-recording reader was not reopened in this
walkthrough. The open delay is not a diagnosed defect; no retry was performed.
This confirms a native virtual flow, not automatic unlock, physical behavior,
a comprehensive accessibility check or final user acceptance of the layout.

Shared-scale test was red before implementation and passes for both markers,
one grid, raw selection, incompatible unit/bounds (including hidden and restored
series), and invalid observations. Chart gestures and virtual producer-fixture
consumer checks pass. The named scale-compatibility review found no unresolved
misleading-axis issue: compatibility is checked against all source series and
the other charts do not opt in. Reference Node24.21.0/npm11.19.0 frontend clean
install/build/full aggregate passed with unchanged sampled Git state; final
`passed` in `target/cansim/validation/1793204114986969000-39386-0/receipt.tsv`.

## Review correction — workspace responsibilities

The user's native review identifies a foundational mismatch: Bench should be
for creating and inspecting the test setup, not for placing Graphics and Raw
trace alongside configuration. The left workspace pane also duplicates the
top view controls. Treat the current arrangement as an implementation checkpoint
to revise, not approval of the information architecture.

The user's desired Bench direction is a network topology showing the host,
gateway/connection, CAN networks and participating nodes. Later, participants
should be addable through a drag-and-drop editor, analogous to planned panel
authoring. Physical interfaces and their connection/capabilities belong in
Hardware; a physical ECU can be represented as a participant in the Bench
and linked to its physical context. A diagram must distinguish configured from
observed connections and must not infer that a physical ECU is online merely
because it is configured. Virtual nodes and buses remain first-class.

Proposed next design: Bench configures the network; Operate presents controls
and live measurement; Analysis inspects recorded evidence. Keep Start/Stop,
connection state and faults reachable where needed. Remove duplicate navigation
when moving existing functions, but retain access to virtual simulation, saved
evidence, and AI/API controls. Do not depict editing, discovery or hardware
capability as implemented before it exists. GUI authoring needs the same shared
structured application operations for AI/API users, or an explicitly bounded
deferral with acceptance criteria. No new hardware authority follows.

Next: agree the revised layout and smallest useful topology slice before moving
or replacing the current virtual run UI. Native review is in progress; the
temporary review app/server may be open. Do not disturb the user's session.

## Bench setup and virtual operation separation

User approved the corrected direction and asks to consider other protocols.
Keep this first implementation deliberately scoped to the existing fixed
motor-target-v1 virtual workspace. Bench offers workspace loading and a
read-only diagram of the known virtual host, CAN network and simulated motor
node, labelled as configuration rather than discovered/live hardware. Operate
contains the existing virtual Panel, Graphics and Raw trace; Analysis contains
the virtual saved-recording inspector. Remove the duplicated left view browser.
Navigation never starts, stops,
connects or replaces a run. Keep the owner mounted, Stop and faults accessible
across workspaces, AI setup reachable from Bench and guarded physical tools
unchanged. Other protocols, topology editing, drag-and-drop and physical ECU
discovery remain future work; diagram terminology must not bake in CAN as the
only possible network type.

| Claim | Evidence and near miss | Not established |
| --- | --- | --- |
| Setup/operation separation | Actual React shell and workspace navigation; no chart/trace visible in Bench; same owner/selection on return | Full editor, native hardware topology |
| Existing run/authority guards | Producer fixture, running/fault/uncertain/recording regressions across navigation | Physical access, fault resolution |
| Honest virtual topology | Fixed fixture only, empty state before load, no detected/online inference | Other protocols or dynamic topology support |
| AI/API impact | Presentation-only; existing workspace/MCP session and grants unchanged | Topology authoring API (backlog WT5 and W2; requires shared authoring contracts) |

Named review risk: view movement must not unmount the session owner, hide Stop
or activate physical/AI authority. Stop when navigation and uncertainty tests
plus the existing guarded/recording regressions pass.

Checkpoint: focused real React tests pass for Bench→Analysis→Operate navigation
with the same running owner, selected evidence and persistent Stop; moving an
open saved reader across views neither reopens nor replays it. Empty setup does
not invent a network. The guarded-v2 suite and shell regression pass; the
navigation handlers issue no control, physical-open or AI-grant action. A
targeted diff review found no remaining owner-lifetime or guard change. Browser
fixture inspection used native-produced cyclic DTOs and a bridge stub that
refuses mutations; light/dark Bench and Operate screenshots are under
`output/playwright/bench-network-{dark,light}.png` and `bench-operate-dark.png`.
The fixture omits the actual physical-controls section; native rendering of the
new layout and narrow-screen usability remain unverified. Reference Node24.21.0/
npm11.19.0 clean install/build/full aggregate passed with unchanged sampled Git
state in `target/cansim/validation/1793208732668294000-48826-0/receipt.tsv`.
An earlier gate's tests passed but its receipt was rejected because a focused
test was edited during the run; it is not the final receipt.

## Integration handoff

The user accepted this bounded UI direction and requested the PR and merge.
The software gate above exercised code commit `88b8c28` against base `96e1ac5`;
later changes in this handoff are documentation only. The design skill passes
Skill Creator structural validation. Native rendering of the revised workspace
split remains a follow-up; the earlier virtual native run predates this split
and is not presented as acceptance for it. Other protocols, topology editing,
physical work, HIL investigation and native recording-reader review remain
separate. No physical access or new authority follows from UI integration.
