# Current work

Updated 2026-11-16. Inspect Git/worktree state before resuming; this file is not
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
- [PR176](https://github.com/floewald/cansim/pull/176) merged saved-history
  filters/paging through UI/MCP at main `195e891`. Full core gate (1,064 tests),
  native 157 tests/strict lint and reference frontend clean install/build/full
  suite passed. Targeted review closed.
- Native acceptance on main `195e891` passed on 2026-11-15: configured Start →
  send → Stop/Save → reopen/filter, and Tickets scenario fail/edit/pass/save/
  reopen. Exact observations and limits are in the
  [configured plan](configured-measurement-preparation.md).

The agreed four-slice implementation batch and its native walkthrough are
complete, including receipt PR177. PR178 records configurable Jira setup.

The next bounded slice is `codex/c5-workbench-route` in
`cansim-workbench-reset`, based on main `779a272`: existing finite C5 capture is
exposed under default Run → CAN FD capture, sharing the existing UI/MCP owner.
Read-only native navigation, draft retention, disabled access and light/dark
presentation passed. Focused review closed unrelated-project-error and hidden
pending-request findings with regressions. The integration receipt is in the
[capture plan](capture-workspace-integration.md#default-workbench-route--2026-11-16).
Inspect Git for final integration state before resuming. Preserve unrelated trees.

Next is physical acceptance of that finite route, requiring ECU power and fresh
bench/ownership preflight. The user has connected gateway and analyser only;
this is not capture authorization. No hardware action occurred in this slice.
LIN active operation and second-channel support are later separate outcomes.

The user narrowed live Jira to server setup and read-only lookup by ticket key,
showing brief ticket text and signal references. The user chose configurable
setup because the deployment type is not yet known. Proceed with connection
profiles without assuming Cloud; actual live server/authentication acceptance
remains pending. See the [Jira plan](jira-cloud-ticket-foundation.md).
C5 physical native/MCP acceptance, sustained recording performance, broader
assertions/interchange and installer distribution remain separate scopes.

## Preserve these limits

- Jira setup must remain configurable (JIRA2); live site/auth acceptance,
  installer/client registration and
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
