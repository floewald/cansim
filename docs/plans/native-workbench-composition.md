# Native workbench composition — first usable layout

Base `0ab842c` (integrated proposal PR #69); branch
`codex/native-workbench-composition`. User approves bringing the design into
Tauri and refining there, 2026-10-17. Fast presentation lane: reuse existing
application reports and owner lifetimes, not a new simulation or transport.

## Acceptance

1. Normal Tauri entry uses dark header/activity/command surfaces and lighter
   working panes; Appearance stays in Settings. No import of proposal data into
   production. Hardware/recording views and their existing guards stay reachable.
2. Virtual Analysis composes chart, latest messages, selected-frame inspector
   and example summary together, using existing Rust report/DBC data. Presets,
   raw paging, source-change cancellation and immutable raw selection remain.
   An unloaded latest reference is labelled; selection never fetches a page or
   silently shows a different record. No motor-target controls on motor-v1 FD.
3. Shared chart has a left searchable signal table, checkbox/name/value and
   coloured names, compact magnifier +/- buttons and bottom-right contextual
   help. Source, time-window state and invalid-observation warnings remain
   visible; explanations move behind help, not safety or recording faults.
4. Thirty-series regression preserves minimum-height scrollable lanes and all
   samples; filtering the signal list cannot hide plotted series or clear raw
   selection. Group labels collapse the list only; visibility remains explicit.
   No overlap, axis stacking editor, minimap, renderer virtualization or load
   performance claim in this first native slice.
5. Tests first at changed UI boundaries, frontend build/aggregate, generated
   real Rust report → actual App composition, browser screenshots and docs/diff.
   Native visual inspection only if available, without connecting hardware.

## Boundary and review

| Boundary | Rule / evidence | Near miss / non-claim |
| --- | --- | --- |
| Existing report → actual App panes | Exact loaded/latest raw identity and decimal-string time; real Rust export consumed by the actual presentation | Unloaded raw selection cannot display an unrelated frame; no live or target-fixture substitution |
| Local navigation/settings → existing owners | Keep visited tools mounted and source/selection state retained; shell/H1/H2 regressions | No view action connects, arms or controls; native v1 stays incompatible with deployed guarded-v2 |
| Chart list/toolbar → viewport and samples | Thirty-series/filter/group/keyboard/icon contracts plus existing viewport/gesture tests | Filter only the list, not observations; all-hidden state honest; not a high-load benchmark |

Focused presentation self-review: no mock import, no physical method changed,
no authority hidden by observation toggles, no inferred node identity. Stop
when these checks and rendered layout pass; no extra architectural rewrite.

## Following work, not part of this slice

Guarded-v2 native setup/monitor/control/required audit and recording attachment
remain the next technical binding. Configured node hierarchy, trace overview
navigator, layered charts and docking/floating/OS detachment stay explicit
follow-ups. Servo supply/wiring/voltage and reduced-range motor operation need
their own fresh preflight and permission; a working 12-V solder kit is not
servo voltage evidence. No serial/analyser open, flash or CAN action here.

## Evidence and handoff

- Red-first catalog and actual-App tests failed at missing search/composition,
  then passed. Thirty series retain 150 original markers and a 4175-unit SVG;
  search/collapse changes only the catalog, not checkbox intent or observations.
  Existing viewport/gesture contracts still pass; magnifier icons keep accessible
  names and keyboard transforms. Extra native-chrome contrast pairs pass.
- Reference Node 24.21.0/npm 11.19.0: lockfile-only `npm ci`, production build
  and complete frontend aggregate pass. Final presentation/test strengthening
  has focused chart/shell/latest, build and reference-runtime full aggregate
  evidence; unchanged Rust/firmware
  workspace gates are not repeated for this UI-only outcome.
- Three focused Rust browser-report producer tests pass. Fresh actual
  `--export-browser-preview` output feeds the real App at `/?preview=1`, not
  `workbench-preview.html` or authored prototype samples. Browser verifies
  exact latest #43 before its page loads, then 4 → 8 → 11 loaded rows while
  whole-journal totals stay 11, and the same selected raw snapshot after paging.
  Search leaves all 4 currently plotted observations and selection #43 intact;
  desktop page has no horizontal overflow. Settings/Light and contextual help
  render. Screenshot: `output/playwright/native-workbench-light.png` (local).
- Normal `npm run tauri -- dev` launches successfully in default virtual mode.
  Native window is unavailable to the current computer-use adapter, so native
  interaction/visual quality remains an operator check, not browser proof.
  Read-only ownership check before edits found no ESP serial owner; none was
  killed. No physical component was deliberately connected or exercised.
- One duplicate-`createRoot` warning was observed during a main-module hot
  update; fresh browser reload runs without that application warning. Its
  development root/lifetime behavior needs separate reproduction before claiming
  hot reload preserves live sessions. No speculative mount/owner repair here.
  Browser favicon 404 is unrelated to data/control. Restart/reload only after
  explicitly closing any physical session; no live HIL acceptance inferred.
- Focused self-review: production imports no prototype; raw selection/paging,
  source-cancellation and visited-owner identity remain tested; legacy controls
  and new guarded-v2 compatibility are not conflated. No new protocol, physical
  authority, saved layout or recorder contract. Markdown/diff gate passes
  (215 Markdown files).

Next: integrate/synchronize this slice, operator visual feedback in the actual
app, then the separately planned guarded-v2 native setup/owner/DTO binding.
Do not recreate the CLI/owner or repeat the earlier physical command cycle.
