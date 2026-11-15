# Current work

Updated 2026-11-15. Inspect Git/worktree state before resuming; this file is not
hardware permission and does not override another session's uncommitted work.

## Software batch checkpoint

- [PR170](https://github.com/floewald/cansim/pull/170) made the reworked UI default;
  [PR171](https://github.com/floewald/cansim/pull/171) added optional Tickets and
  bundled AI workflows. Navigation remains Bench → Tickets (optional) → Run.
- [PR172](https://github.com/floewald/cansim/pull/172) consolidated current docs;
  397 Markdown sources remain, including intentionally preserved history.
- [PR173](https://github.com/floewald/cansim/pull/173),
  [PR174](https://github.com/floewald/cansim/pull/174) and
  [PR175](https://github.com/floewald/cansim/pull/175) merged the shared configured
  owner, explicit stopped-run archives and authored regression scenarios.
- Final branch `codex/configured-history-queries` is based on main `82c0a99`.
  Code `994b369` implements saved-history filters/paging through UI/MCP.
  Full core gate (1,064 tests), native 157 tests/strict lint and reference frontend
  clean install/build/full suite passed. Targeted review closed. Exact evidence
  and boundaries are in the [configured plan](configured-measurement-preparation.md).

The agreed four-slice implementation batch is complete. Inspect the final
branch's PR and actual Git state: if not integrated, merge only its verified head
under the standing workflow, then synchronize main. Do not repeat completed
implementation or gates for a docs-only receipt. Worktree is
`cansim-workbench-reset`; preserve unrelated worktrees.

Next acceptance is the native walkthrough of configured run → Stop/Save → reopen/
filter and Tickets scenario edit/save/run. This needs an available unlocked Mac;
automated UI tests do not prove native rendering. No UI direction decision is
being guessed. C5 physical acceptance, sustained recording performance, broader
assertions/interchange, installer distribution and live Jira are separate scopes,
not implicitly authorized by this completed batch.

## Preserve these limits

- Live Jira needs site/auth decisions (JIRA2); installer/client registration and
  real-user acceptance remain open. `UI-A11Y-TICKETS` tracks native snapshot gaps.
- C5 native/MCP capture has software acceptance; its physical acceptance and
  continuous capture remain separate. Historical HIL authorization is not fresh.
- Classic incident #86 remains unresolved. No reset, flash, serial open, actuator
  action or diagnostic campaign follows from this handoff.
- Preserve the primary worktree's user HIL/PulseView changes and all unrelated
  session work. Verify current state instead of relying on an old dirty-file list.

Earlier checkpoint narratives, installed-image/probe histories and paused tracks
are preserved in [the dated handoff archive](current-work-history-2026-11-15.md).
Load only the relevant investigation/plan when returning to those tracks.
