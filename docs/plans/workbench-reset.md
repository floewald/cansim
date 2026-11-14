# Fresh workbench tracer

2026-11-01. Independent user-authorized UI experiment on
`codex/workbench-reset`, based on synchronized main `b077bdb`.
The existing docking experiment remains untouched. No merge or hardware work
is part of this trial.

## Outcome and choice

Replace the screen structure, not the Rust simulation/application boundary.
Use Tauri/React with Fluent UI v9 controls and Dockview for one consistent
pane system. Qt Widgets is the native-widget alternative, but would require
a separate bridge and frontend rewrite; first test whether a coherent shell
using the existing backend meets the user's needs.

One command toolbar, Controls/Signals/Nodes panes, optional evidence inspector,
clear light and dark surfaces. No activity rail, legacy tools, repeated pane
headings or permanent explanatory paragraphs. A Settings dialog contains only
implemented appearance and layout controls. The ordinary app entry stays available.

The tracer uses the real virtual workspace owner and explicit 100-ms steps.
Passive refresh displays new owner snapshots, including changes by existing
API clients; it never advances virtual time. “Live” means current owner
observations, not physical sampling or wall-clock simulation. The configured
host controller and motor ECU are the first two stable node rows, not a claim
of discovered physical nodes or a general multi-ECU live backend.

## Acceptance and evidence

| Claim | Evidence planned | Near miss / limit |
| --- | --- | --- |
| Native Start, target, Step, Stop and Save use the existing owner | focused controller tests and native walkthrough | uncertain reply, Busy job, wrong/stale run; no physical commands |
| Node values replace stable rows and chart points retain raw references | producer-generated fixture projection tests | evicted raw reference and run replacement; bounded window, no whole-run history |
| Colored selectable legend, dashed connectors, actual sample dots | component tests and native rendering | hidden dataset, no samples; connectors are display assumptions |
| One docking mechanism, useful initial split, restore and persistence | actual-library browser/native checks | corrupt/foreign layouts refused; no native popouts in this tracer |
| Readable light/dark layout without page scrolling at desktop size | native screenshots at representative size | narrow panes may scroll internally; user acceptance remains pending |

AI/API impact: existing load/control/snapshot services and MCP semantics remain
the source of truth. No new domain capability or duplicate engine. Layout,
theme and selection are presentation-only. This independent app process owns
its own virtual session; it does not attach to another running Cansim process.
The tracer does not add an AI-grant UI; existing application/API contracts are
unchanged. Source identity and original observations remain inspectable.

## Verification scope

Non-trivial owner/controller behavior uses red-first regressions and one
targeted read-only review of uncertainty, job and run-identity handling.
Run the reference frontend clean install/build/aggregate and docs/diff checks.
Use virtual fixtures and a separately identified native window. No serial,
flashing, reset or physical transmission. A visual review does not establish
hardware behavior, throughput, broad accessibility or user acceptance.

## Progress

Implemented as the separate `workbench-reset.html` / `tauri.reset.conf.json`
entry, with Fluent UI 9.75.0 and Dockview 8.8.3 pinned. The legacy main entry is
unchanged. [Launch and workflow](../user-guide/workbench-reset.md).

Native walkthrough on macOS, 2026-11-01, 1280 × 820 logical window:

- Start loaded a real virtual owner, Apply requested 400 ticks, nine explicit
  Steps produced 100–900 ms observations, with a later target change to 600.
  Two node rows remained stable; motor position reached 90 ticks. Changing the
  requested target did not immediately rewrite the received target.
- Target legend hide/show removed/restored its marks without changing evidence.
  Selecting the 900-ms position dot exposed frame #48, CAN 0x101,
  `5A 00 58 02 03 08 64 00`. Sample buttons are exposed in the native AX tree.
- Stop and Save completed; the footer reported recording saved. No hardware
  command or serial access was used.
- Dragging tabs changed the real Dockview arrangement. A full Vite page reload
  restored that layout and the same stopped, saved native run. Closing Nodes
  and reopening it through View preserved values; Restore layout recovered
  the initial split. No detached window behavior is claimed.
- Settings switched between Light and Dark. Both rendered without outer page
  scrolling; narrow/smaller panes may scroll internally. Real native captures
  are local ignored artifacts under `target/workbench-reset-evidence/`:
  `native-light.png` and `native-dark.png`.

The walkthrough found and corrected Fluent portal roots covering the page and
SVG labels/points stretching after docking. A targeted owner-state review found
two failed-job/recovery cases; red-first regressions were added and the fixes
were verified by the reviewer. Focused tests also cover uncertain replies,
duplicate admission, stale/wrong-run replies, raw-linked projection, stable
rows, malformed layouts and legend/sample behavior.

Final checkpoint gates passed on Node 24.21.0 / npm 11.19.0: `npm ci`,
`npm run build`, and the complete `npm run test:frontend` aggregate (including
`test:reset`). `cargo xtask docs` checked 338 Markdown files; `git diff --check`
passed. Native Rust/Tauri compilation passed; no Rust source changed. Build
still reports a 740.81-kB reset JS chunk (190.42 kB gzip), above Vite's default
size warning. This trial has not established startup/load performance.

User acceptance, sustained throughput, broad accessibility, native popouts,
continuous acquisition and hardware remain unverified/out of scope. The
primary worktree's two modified HIL documents and untracked PulseView config
were preserved; no HIL worktree was changed.

## Framework rationale

Tauri already keeps the Rust core outside the webview; replacing that boundary
does not by itself resolve screen hierarchy or interaction design. Fluent
supplies a consistent control vocabulary and Dockview supplies the pane system.
This trial tests those choices with the actual native bridge before committing
the full app to another rewrite. Qt Widgets remains an alternative if native
docking/window behavior becomes a requirement this stack cannot satisfy.

Primary references: [Tauri process model](https://v2.tauri.app/concept/process-model/),
[Fluent React components](https://fluent2.microsoft.design/components/web/react/),
[Dockview overview](https://dockview.dev/docs/core/overview/),
[Qt QDockWidget](https://doc.qt.io/qt-6/qdockwidget.html).
