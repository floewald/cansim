# Current work

Updated 2026-12-14. Inspect Git/worktree state before resuming; this file is not
hardware permission and does not override another session's uncommitted work.

## Wide CAN FD matrix

The [recovered ARXML importer](wide-fd-matrix.md) accepts explicitly tagged
CAN FD data through 64 bytes. The legacy desktop explorer and the read-only
MCP inspector share frame offsets through bit 511. The bundled FD tracer
still uses the 16-byte example. Physical capture and driver scope are unchanged.

## Windows workbench

[PR187](https://github.com/floewald/cansim/pull/187) merged at `13a90b8` as
a software foundation. Recorded C5 payloads and sustained HIL remain open.
[PR188](https://github.com/floewald/cansim/pull/188) merged the
[Windows x64 cross-build](windows-workbench.md) at `b28baec`. No Windows
hardware was available for native testing. When a machine is available,
follow the [native Windows checks](../development/getting-started.md#windows-x64-development-and-virtual-smoke-test).
The earlier HIL handoff below remains historical evidence.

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

[PR186](https://github.com/floewald/cansim/pull/186) merged the canonical
journal retention prerequisite at `a80fadb`; 1086 core tests and bounded review
passed. This does not enable continuous configured capture.

## Physical CAN FD handoff

The user clarified that getting the hardware workflow running is the priority,
not further virtual product features. Defer the unanswered virtual recording
failure-policy choice; it is not a blocker for physical work. Existing physical
policy already separates optional recording failure from source/control health.

PR187 started from synchronized `a80fadb`. The software slice implements incremental physical
recording, a bounded live window and saved-history browsing through native UI
and MCP. Source health and recording status remain independent. A fresh authorized HIL attempt stopped at Discover with no received bytes; no
ECU burst was sent. The failed source recording is finalized and preserved.
Both ports are free, native access remains faulted and AI sharing is off.
Software checks passed (1,105 core tests, 158 native tests, strict lint and
reference frontend gate); physical happy-path acceptance remains blocked.
Software integration left that hardware check pending.

On Nov 19 a standalone Discover matched the analyser byte-for-byte at the gateway
pins in both directions. Wire3 now names the timed-out exchange in new receipts.
One native recorded session subsequently reached Capturing and confirmed Stop.
Discover and Start matched at the pins in both directions. The analyser ended
early, before Stop. Recorded-mode acceptance with FD traffic remains open. See the [UART comparison](c5-background-receive.md#gateway-uart-comparison-on-2026-11-19).

Integration inspection found the production receive firmware has a hard-coded
30-second capture deadline. C5 admission and UI/API status now enforce that
limit before file creation or port opening. The generic worker’s longer-duration
fixture tests do not prove continuous C5 support. This is an incremental-recording
software foundation, not sustained hardware acceptance. The plan and current
verification receipt are in [C5 background receive](c5-background-receive.md#incremental-physical-recording--2026-11-16).

Next physical outcome: explicitly negotiate a bounded capture duration with new
firmware, refuse unsupported older images, then verify a named sustained run.
Do not just increase a firmware constant or host timer. Follow with scoped
physical transmission. Neither step is a new virtual product feature. Existing
physical policy separates optional recording failure from source/control health.

Following priorities: scoped physical transmission/control with audit; a third
physical node requires additional hardware. LIN waits for resoldering; Vector
waits for Windows/exact interface access. Hardware enclosure design stays in the
separate HW-KIT1 session. Virtual tests remain verification tools for physical
software, not the next user-facing product priority.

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
