# Virtual servo status history

## Outcome

The native servo walkthrough revealed that the manually stepped one-shot
example displays only its latest status point, despite the application already
providing the bounded raw-linked status history for all motor workspaces. Show
that existing history in the live virtual chart and inspector, including the
non-cyclic servo example, without changing the model, clock or emission rules.
Branch `codex/virtual-servo-status-history` starts from synchronized main
`dfca9ef` after PR118's native evidence checkpoint.

## Acceptance and boundaries

- Actual one-shot native owner → desktop snapshot → chart displays at least two
  successive observed status points with their original virtual times, values
  and raw sequences. Selecting an older point identifies its own raw status,
  not the latest status. A command frame is not a status.
- The chart uses only status samples within the application's last64 raw
  observation window; eviction is display omission, not bus loss. If an older
  latest status is outside that window, the separate panel still retains its
  historical latest value and raw reference. New run clears the chart.
- Existing cyclic workspace output and chart behavior continue to work. No
  timer, model action, authority, transport or physical control is added.
- Native snapshots expose `statusSamples` independently of cyclic configuration,
  consuming the existing application-owned projection. Preserve the previously
  published cyclic field for compatibility. The attached/standalone MCP
  snapshot already exposes `status_samples` for both forms; actual shared-owner
  composition must check the same samples and stale/permission guards remain.
- Component checks use an actual native-produced multi-status DTO and a closest
  invalid/evicted/command near miss. Validate the native window where available.
  Python subprocesses use the virtual environment.

## AI/API impact

Covered: the underlying application and existing MCP `status_samples` are
unchanged, and the desktop now projects the same bounded observed values. There
is no additional permission or API mutation. The raw-linked status list is
not a recording, measured shaft position, full history or real-time evidence.

## Evidence and review

Deep lane for a decoded-data presentation boundary: red-first native projection
and real component tests, producer→consumer composition and one reviewer for
raw identity, eviction and AI parity. Finish with appropriate native/frontend
and core gates. Preserve historical observations and the paused HIL worktree.

## Verification checkpoint

- Native and frontend checks were red before the new common status projection.
  The real servo owner now produces two raw-linked observations at100/200 ms;
  that exact native DTO feeds the component test. A real read-only attached
  MCP client sees matching times, identities, values and moving state. Existing
  cyclic nested DTO remains present for compatibility.
- Review found that a legacy snapshot without the new field could reintroduce
  an evicted latest status. A red-first regression now covers the missing field;
  both chart and inspector require a matching raw sequence, time and status ID.
  The reviewer also required proving that choosing an older chart point changes
  an already selected newer status. Both findings are closed and reviewed.
- Native suite111/111, strict native Clippy, focused application/MCP contracts,
  and reference Node24.21.0/npm11.19.0 frontend build/full aggregate pass.
  Python subprocesses used the dedicated virtual environment. Full core
  `cargo xtask check` passed on the parent software slice; application, core and
  MCP source are unchanged here, so that core evidence remains applicable.
- The Mac locked again before visual review of this follow-up, and automatic
  unlock failed. The earlier native walkthrough covers the previous one-point
  display; the new two-point native visual check is pending. No HIL or physical
  motion is claimed.

## Native follow-up — 2026-10-29

On synchronized main `3b4450c`, an isolated macOS debug app opened the bundled
virtual servo, selected the high target and advanced twice. The live chart showed
samples at 100 and 200 ms; the latest was model position 20 ticks, target 600,
raw #12. Selecting the earlier marker showed 100 ms, position 10, target 600 and
its original raw #8 (`0x101`, `0a 00 58 02 03 00 64 00`) in the inspector.
Stop and Save completed, and Analysis reopened the saved recording with 13
facts and both chart markers. This was manually stepped software
only, not measured physical position or a timing/load guarantee.

The saved chart's time axis is relative to the first status on the page; its
legend shows the latest point as 100 ms whereas the live chart shows 200 ms.
The axis label specifies the origin, but the difference deserves a usability
check. The computer-use accessibility tree still omitted virtual content after
navigation. This does not establish the cause or actual VoiceOver behavior;
native keyboard and screen-reader verification remain open.
