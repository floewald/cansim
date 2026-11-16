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

[PR179](https://github.com/floewald/cansim/pull/179) merged the default
Run → CAN FD capture route at `531631e`. On 2026-11-16, a fresh operator-confirmed
bench run passed through the shared native/MCP owner: twenty FD64 frames,
confirmed Stop, archive export and strict reopen, all 1280 payload bytes exact.
The UI showed the same receipt. No flash/reset/analyser run or repeated burst.
The original checker enum mismatch was corrected offline; its failure remains
preserved. Exact identities, evidence and limits are in the
[capture receipt](capture-workspace-integration.md#shared-desktopmcp-physical-acceptance--2026-11-16).
Receipt merged in [PR180](https://github.com/floewald/cansim/pull/180).
PR181 added HW-KIT1; neither changed product code. Capture access was revoked,
AI sharing off, source closed and ports free; this is not fresh HIL permission.

## Active software batch

The user authorized continuing priorities 1–4 on 2026-11-16 while hardware
design runs in another session. Compact controls integrated as
[PR182](https://github.com/floewald/cansim/pull/182), merge `aab1027`, with frontend
gate, focused review and native read-only light/dark walkthrough passing.

Configured FD nodes integrated as [PR183](https://github.com/floewald/cansim/pull/183),
merge `4d10032`, with 1074 core tests, 158 native tests/strict lint, reference
frontend gate, bounded review and native FD64 edit/run/save/reopen acceptance.
Recording preparation integrated as [PR184](https://github.com/floewald/cansim/pull/184),
merge `13690f7`: all six Classic8/FD64 snapshot measurements preserve exact rows,
including both explicit 1024-frame limits. Full FD archive 400909 bytes; measured
save/open 18.902/9.533 ms on this Mac, not continuous throughput.
Pilot readiness integrated as [PR185](https://github.com/floewald/cansim/pull/185),
merge `0f94060`. The prior four-part preparation batch is complete.

User authorized the next software work without HIL changes. Current branch
`codex/bounded-virtual-journal` from synchronized `0f94060` in
`cansim-workbench-reset`: implement the
[canonical retention prerequisite](long-running-recording-foundation.md#configured-recording-prerequisite--bounded-canonical-retention-2026-11-16)
for continuous recording. Core coordinator plus actual synced local writer and
reader; keep default finite UI/MCP behavior. Implementation complete: 1086-test core gate plus format/lint/docs and bounded
review passed. Integrate the verified branch, then synchronize main. On resume,
check actual GitHub state before repeating this work. No hardware access or
claimed continuous capture yet. Continuous configured recording awaits the
user's storage-failure/budget policy: pause the virtual run or continue simulation
with recording marked incomplete. Both are software-only.
Remaining gates after this preparation: continuous recording policy, distribution
platform/signing/clean-machine acceptance, company artifacts/accounts and
physical multi-node tests. Do not silently choose those larger scopes.

Next priorities after this batch, weighted by product value and dependencies:

1. Continuous configured recording: high value, software preparation possible;
   define incremental queue/loss/durability/rotation behavior before implementation.
   The measured 1024-frame snapshot is not a continuous recorder.
2. Colleague distribution: high value; choose supported platforms and signing,
   then build a reproducible app kit and perform clean-machine/client acceptance.
   The readiness checker is preparation, not an installer.
3. Physical multi-node CAN FD: medium/high value, requires another wired node and
   fresh HIL preflight; virtual multi-node behavior is already implemented.
4. LIN physical acceptance and Vector integration: pending resoldered Click and
   Windows/exact interface/SDK access respectively. Continue independent software
   contracts only within a selected bounded slice.

Keep Run controls compact with short labels, contextual help and centralized tooling.
Classic/FD belongs in channel configuration; do not imply the current finite C5
owner already supports continuous Monitor or active node simulation. LIN is
explicitly out of scope until the user resolders the Click. Colleague pilots
should use virtual workspaces or preassembled enclosed hardware, not loose
jumpers; no adapter/backend purchase has been selected. The modular enclosed
C5/Click carrier concept is tracked as [HW-KIT1](../backlog.md#hw-kit1--modular-enclosed-interface-for-colleague-pilots)
for a separate hardware-design session. FreeCAD is available; KiCad installation
is possible. Do not start PCB/enclosure design or alter the HIL in this UI track.

The user narrowed live Jira to server setup and read-only lookup by ticket key,
showing brief ticket text and signal references. The user chose configurable
setup because the deployment type is not yet known. Proceed with connection
profiles without assuming Cloud; actual live server/authentication acceptance
remains pending. See the [Jira plan](jira-cloud-ticket-foundation.md).
Broader C5 physical acceptance, sustained recording performance, broader
assertions/interchange and installer distribution remain separate scopes.

## Preserve these limits

- Jira setup must remain configurable (JIRA2); live site/auth acceptance,
  installer/client registration and
  real-user acceptance remain open. `UI-A11Y-TICKETS` tracks native snapshot gaps.
- C5 native/MCP finite capture has one bounded physical receipt; continuous
  capture and broader reliability remain unproven. Historical HIL authorization
  is not fresh.
- Classic incident #86 remains unresolved. No reset, flash, serial open, actuator
  action or diagnostic campaign follows from this handoff.
- Preserve the primary worktree's user HIL/PulseView changes and all unrelated
  session work. Verify current state instead of relying on an old dirty-file list.

Earlier checkpoint narratives, installed-image/probe histories and paused tracks
are preserved in [the dated handoff archive](current-work-history-2026-11-15.md).
Load only the relevant investigation/plan when returning to those tracks.
