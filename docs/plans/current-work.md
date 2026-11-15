# Current work

Updated 2026-11-15. Inspect Git/worktree state before resuming; this file is not
hardware permission and does not override another session's uncommitted work.

## Integrated checkpoint

- Main `99ae425`: [PR171](https://github.com/floewald/cansim/pull/171) adds optional
  Tickets and bundled MCP workflow guidance after
  [PR170](https://github.com/floewald/cansim/pull/170) made the reworked UI default.
- Normal navigation is Bench → Tickets (optional) → Run. Jira import/drafts are
  offline; no account, publication or arbitrary ticket execution is installed.
- Tested code `499c7c4`: full core check, 156 native tests, native strict lint/build,
  reference frontend checks and native Jira draft/navigation walkthrough passed.
  Subsequent feature receipts change docs only. Evidence lives in the
  [Jira plan](jira-cloud-ticket-foundation.md), not duplicated here.
- Main is checked out in `cansim-workbench-reset`. The merged Jira branch remains
  in `cansim-c5-fd-reference`. Do not delete or reset worktrees automatically.

## Documentation receipt and next candidate

[PR172](https://github.com/floewald/cansim/pull/172) consolidates current docs
from base `99ae425`; see [its acceptance and evidence](documentation-consolidation.md).
Documentation checks passed for 397 files; four historical snapshots retain
their original payloads. No runtime or HIL changes. Inspect Git for merge status.

Authorized batch: shared configured run → recording/reopen → authored regression
scenarios → bounded historical queries. PR173 merged at `543e113`, with shared
owner, full software gates and targeted review complete. Active second slice:
`codex/configured-run-recordings` from that main. Acceptance/checkpoint in the
[existing configured plan](configured-measurement-preparation.md#configured-recording-slice--2026-11-15).
Code `417d1eb` completes background stopped-run Save, discovery/reopen and shared
native/MCP access; full software gates and bounded review findings are closed.
Integrate this slice, synchronize main, then implement authored regression
scenarios and historical query filters. Continuous capture is separate. Native visual checks await the user;
no hardware operation is needed.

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
