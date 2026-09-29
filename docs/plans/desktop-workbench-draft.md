# Desktop workbench draft

## Outcome

Turn the existing low-rate, virtual-only `motor-v1` Tauri tracer into a first
CANoe-inspired workbench layout: signal browser, linked graphics view,
simulation summary, raw trace, and selected-frame inspector.

## Non-goals

- Docking, persistent layouts, a general panel system, ARXML/DBC import,
  physical adapters, recording inspection, or live/high-rate traffic.
- Claiming that the fixture's local interpretations are ARXML-derived.

## Acceptance checks and evidence

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| The desktop displays a recognisable engineering-workbench layout over the existing virtual session. | Frontend production build. | Loading/error state remains visible rather than showing stale workspace contents. | Native-window interaction on every supported OS. |
| Selecting a trace point or row synchronizes the visible virtual-time cursor and raw inspector. | Focused frontend code inspection plus the existing bounded session/page backend tests. | A future/unloaded row cannot be selected. | General signal-to-frame linkage from imported artifacts. |
| The signal browser labels its source as a fixture interpretation, not ARXML. | Frontend production build and source inspection. | No imported-definition terminology is shown. | ARXML parsing, scaling, units, and signal databases. |
| No physical action becomes available. | Existing Tauri command-surface tests plus source inspection. | Non-virtual preset tokens remain rejected. | Formal hardware adapter support. |

## Final gate

Run `npm run build` in `apps/cansim-desktop`, `cargo test -p cansim-desktop`,
`cargo xtask check`, and `git diff --check`.
