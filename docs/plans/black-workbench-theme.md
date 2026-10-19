# Black workbench appearance

## Neutral interface follow-up — 2026-10-19

The user chose an 80/20 functional UI: defer accent design and use neutral grey
branding/primary actions in both Dark and Light. This supersedes the sage
choice in the historical receipt below, not its black workspace or functional
buttons. Branch `codex/neutral-interface-accent` from synchronized main
`ecc14b8da38ad471d299a807a0c97f13e10fe439` (merged PR #89).

Acceptance: brand/default/hover/pressed action colours are neutral, their text
pairs retain 4.5:1 contrast, semantic signal/error colours and all handlers are
unchanged, and the isolated proposal no longer shows sage branding/Start.
Focused shell/layout checks, final reference frontend gate and docs/whitespace
are required; no new hardware or native-window claim. No general refactor,
theme chooser or additional palette variants in this rollback.

Verification PASS: red-first neutral-accent assertion, focused shell/proposal,
reference Node24.21.0/npm11.19.0 clean install/build/full frontend gate,
242-file Markdown and whitespace. Diff self-review confirms only presentation
tokens/tests/docs changed; handlers, data and semantic colours are unchanged.
Logs: `/tmp/cansim-neutral-accent-{ci,build,frontend,docs}.log`.

## Outcome — 2026-10-19

User-approved visual-language follow-up, branch `codex/black-workbench-theme`
from synchronized main `67dbf08b1d75acc672856fb8a81cf0e582652bda`.
Fast-lane presentation only: black dark-mode working background, separate
neutral menu/sidebar/toolbar surfaces, restrained sage primary capture action,
and explicit record symbol. Light workspace remains available in Settings.

The global Start/Record toolbar remains an approved target, not a newly wired
session interface. Existing Connect capture and Start fake recording retain
their labels, handlers, disabled states and scope. The isolated browser layout
proposal keeps Start/Record unavailable; no pretend success is added.

## Acceptance

- Dark workspace is pure black; panels/controls are neutral charcoal rather
  than green-grey. Menu and sidebar use different visible surfaces.
- Light/System selection remains available; named text/surface pairs meet
  4.5:1 contrast. Sage marks a primary action, never readiness or authority.
- Capture/record treatment retains visible labels and disabled/hover states;
  no new native command, transport open, recording or authority transition.
- Shell lifetime/no-side-effect, guarded-v2 and finite recording regressions,
  frontend build/aggregate, browser inspection, Markdown and whitespace pass.

## Non-goals and verification limits

No docking, global capture lifecycle, recording finalization redesign, panel
editor, firmware change or hardware run. Browser inspection is not native
WebView, Windows/Linux, high-rate/load or physical-bus proof. The unresolved
[handshake incident](https://github.com/floewald/cansim/issues/86) stays open.

## Evidence

- Red-first shell/proposal palette assertions failed on the former grey
  background; focused shell, layout, guarded-v2 and finite recording tests PASS
  after implementation. Named text/primary hover/pressed pairs meet 4.5:1.
- Reference Node24.21.0/npm11.19.0 `npm ci`, build and full `test:frontend` PASS.
  Lockfile unchanged. Logs: `/tmp/cansim-black-theme-{ci,build,frontend}.log`.
- Playwright inspection of the real read-only browser app PASS: Dark workspace
  rgb(0,0,0), menu rgb(16,16,16), sidebar rgb(40,40,40). Light stays rgb(237,237,237);
  System follows both emulated appearances. The isolated proposal also restores
  dark appearance and retains disabled Start/Record, without horizontal overflow
  at1440px. Screenshots in ignored `output/playwright/black-workbench-*.png`.
- Browser Operate deliberately omits native controls; an initial attempt to
  inspect Connect there timed out. Its admission/class checks are component
  evidence, not a claim of browser/native hardware control inspection.
- Completed diff self-review: only presentation classes/accessible names changed
  in the two recording components; handlers, disabled rules, ownership and
  commands unchanged. No new dependency or authority colour/state.
- `cargo xtask docs` and `git diff --check` PASS. Integration follows the
  standing approval for verified agreed-scope slices, not fault closure.

Browser console has the existing missing-favicon404, not a UI runtime exception.
No native-window, Windows/Linux, physical-bus, load or fault-repair proof.

## Separate follow-up

The clean install/audit reports one high-severity advisory in the existing
locked transitive `source-map-js` dependency (GHSA-68fv-2mgg-jv7q). No dependency
upgrade or `npm audit fix` ran; this is not a security-clean claim. A separately
reviewed lockfile update and its frontend gate are needed.

Next useful UI slice: simplify capture Stop/Close/storage finishing, preserving
their distinct results. Do not wire a second global Start/Record path before
that lifecycle is agreed. Layout/docking remains a separate implementation.

## Delivery

Verified product/test commit `16a32170778e88879a327f67adc95b65a9f9501a`, base
`67dbf08b1d75acc672856fb8a81cf0e582652bda`.
[PR #88](https://github.com/floewald/cansim/pull/88) carries this bounded
outcome. Subsequent receipt edits are documentation only. Verify its live
merge state, then synchronize main before starting another slice.
