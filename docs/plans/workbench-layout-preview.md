# Combined workbench layout proposal

Base `36b04d4`; branch `codex/workbench-layout-preview`. Fast-lane visual
proposal, approved 2026-10-17. Integrated as PR #69 at `0ab842c` after user
feedback and request to bring the layout into Tauri. The separate prototype
itself is not the running hardware UI; continue in the
[native-entry composition plan](native-workbench-composition.md).

## Outcome and checks

1. Separate preview entrypoint, explicitly synthetic/offline, with no desktop
   bridge, device opener, recorder or authority action. Production entry stays
   unchanged; unavailable controls remain disabled.
2. Dark header/activity strip and lighter neutral document; restrained sage
   brand accent. Light/dark working surfaces, compact tool panes, not cards.
3. Existing EngineeringChart beside an example motor panel, latest-message
   monitor below; bounded synthetic observations, right legend and linked
   marker/row inspector. No live/hardware or ECU identity inferred from CAN ID.
4. View menu toggles panes; chart-focused layout, message filtering, draft
   target and appearance work locally. Detachment is visibly unavailable,
   not a fake popup or a new session. Display actions never change samples.
5. Focused browserless contracts and rendered browser checks/screenshots,
   frontend build/aggregate and Markdown/diff validation. No unchanged Rust or
   firmware suite, physical action, performance or native-window claim.

## Evidence matrix

| Claim | Evidence / near miss | Unproven |
| --- | --- | --- |
| Preview is offline | Import/entry isolation and disabled recording/control contracts; no bridge reachable | Production native integration |
| Shared selection and bounded monitor | Real chart markers/preview row selection → inspector; filter no-match; presentation switches retain sample input | Live backend aggregation or load |
| Visual hierarchy and accessible controls | Browser screenshot, light/dark, View/theme/layout/filter/keyboard checks | Full accessibility audit and native OS windows |

The synthetic example uses the documented motor-target-v1 layout, not the
new physical recording as a fixture. Readings, counts, ages and timing are
illustrative. No import of ignored HIL bytes or new corpus promotion. Chart
library/renderer is unchanged. Full docking, panel editor, CAPL/rest-bus and
long-running storage remain separate milestones.

## Resume

Preview implemented on this branch, not the current native app. From the repo:

```sh
npm --prefix apps/cansim-desktop ci
npm --prefix apps/cansim-desktop run dev -- --port 1421
```

Open `http://127.0.0.1:1421/workbench-preview.html`. Separate entry is included
in the frontend build. Existing `index.html` stays unchanged. View toggles
panes; Pane order changes their order, not docking. Settings → Appearance switches the
working surfaces while keeping dark chrome. Marker/ID selection updates the
inspector. Example panel shows the last snapshot, independently of that cursor.
Hardware/Bench are boundary explanations, not implemented editors. Settings
contains preview-only Appearance; it is local and not persisted across reloads.

Verification: red-first focused preview contract, `npm ci`, `npm run build`
and complete `npm run test:frontend` pass on reference Node 24.21.0/npm 11.19.0.
Browser checks at 1600×1000: filter empty state, marker → inspector (5.000 s,
450/725 ticks and matching bytes), light/dark rendering, hide/restore motor
pane, Escape dismissal and reordered message pane. Actual screenshots stay
ignored in `output/playwright/workbench-layout-{light,dark}.png`. Initial
favicon-only 404 was removed with the isolated preview icon declaration; no
application error observed on reload. Focused self-review checks entry/bridge
isolation, explicit synthetic labels and unavailable control actions. No new
hardware, recording, native-window/docking, load or accessibility-audit claim.
`cargo xtask docs` passes for 214 Markdown files; `git diff --check` passes.
The final entry-isolation/pane-order test strengthening also passes its focused
script; it changes no production code or prior build result.

Review gate: ask the user about proportions and grouping before integration.
Do not migrate native controls, merge the visual direction or repeat the
guarded physical cycle here. Unchanged Rust/firmware suites were not repeated.

### Follow-up feedback — Appearance in Settings

The operator accepts the overall layout provisionally and requests Appearance
under Settings, not at the top right. Keep the proposal available for later
hands-on refinement; this is not final native/docking acceptance. Move only
that control. Red-first regression checks no header Appearance, Settings-only
access, theme change and retained selection/pane visibility on return. No new
settings persistence, native binding or physical action.

Follow-up verification PASS: reference-runtime `npm ci`, build and complete
frontend aggregate; 214-file Markdown/diff gate. Browser Settings → Dark/Light
→ Back retains selected frame #21; header has no Appearance control. Updated
local workbench screenshots plus `output/playwright/workbench-settings.png`.
Existing draft PR #69 stays unmerged for later hands-on feedback.

Later feedback accepts the direction and asks to move to the actual app.
PR #69 is now integrated; its earlier draft/review-gate notes above describe
historical checkpoints, not a request to recreate the prototype or keep it
unmerged. Signal-list/toolbar and actual-entry changes belong to the linked
native composition slice, not another disconnected mock.
