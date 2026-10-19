# Current work — resumption pointer

Updated: 2026-10-19. Inspect Git before acting. This is not hardware permission.

## Latest HIL observation — preserve before more work

Branch `codex/rewired-breadboard-observation`, base main`761778e` (PR #94 merged).
[2026-10-19 breadboard check](../../hil/fixtures/rewired-breadboard-2026-10-19.md):
first12s capture later qualified by missing analyser GND. One separately requested
repeat with operator-confirmed GND captured15s/8MHz, both UART directions match
host bytes exactly,180 CAN frames with ACK/EOF fields (CRC decoder is incomplete).
Gateway again reports Failed on Discover; no Start,frames0, Stop unconfirmed.
Independent finalized recording reopen preserves that Failed summary. New boot
means this is not a controlled same-boot/ground-only comparison. No agent
reset/flash/Arm/motor command or further retry; ports released. Cause unproved,
not the old silence signature. Next: offline gateway Failed-entry analysis;
do not reconnect unchanged or close incident #86. Original captures stay local.

## Active batch

User approved: compact handoff/validation receipts, then a separate explicit
save/load CAN-bindings slice. Native UI acceptance follows operator feedback.
No hardware operation, palette/docking work, new driver or incident repair.

1. **Complete:** [PR #93](https://github.com/floewald/cansim/pull/93) integrated
   at `caa7dba`; main synchronized. [Tooling receipt](compact-validation-receipts.md):
   six focused regressions, review and core642/Markdown247 PASS.
2. **Software complete:** `codex/saved-can-bindings`, base `caa7dba`.
   [Acceptance](saved-can-bindings.md): explicit local save/load, atomic validated
   replacement and revision guards; no automatic load/Connect or authority.
   Runtime `51609f0`: focused checks, targeted review, core643/Markdown248,
   native83/strict Clippy and reference frontend install/build/aggregate PASS.
   Delivery [PR #94](https://github.com/floewald/cansim/pull/94). Verify live PR/head,
   integrate and sync main; no repeated code gate
   for receipt-only changes.
3. **Next feedback point:** native UI acceptance of setup → capture → finish → reopen.
   No native-window/HIL evidence is implied by browserless tests.

## Latest integrated product checkpoint

Main includes [PR #92](https://github.com/floewald/cansim/pull/92), merge
`4566d81`: process-local provider-neutral CAN bindings and configured Operate
selection. Core636/native80/frontend gates and targeted review PASS.
[Scope, evidence and limits](provider-neutral-hardware-setup.md).
[Usage](../user-guide/can-hardware-setup.md).
Prior [PR #91](https://github.com/floewald/cansim/pull/91) adds owned saved
recording inspection: [receipt](guarded-recording-inspector.md).

## Open limits and decisions

- [Incident #86](https://github.com/floewald/cansim/issues/86) remains OPEN:
  intermittent native handshake cause unproven. No unchanged hardware retries.
- ESP fixed Classic500k/channel0 only; Vector/custom drivers unavailable.
- Explicit local saved bindings are implemented on the active branch, not a
  portable project format; multiple definitions do not enable concurrent sessions.
- Long-running recordings, generic panels/rest-bus authoring, servo integration,
  CAN FD/LIN drivers and chart multi-selection remain separate backlog work.
- Grey accents and functional 80/20 UI remain the accepted direction.

## Historical evidence

The previous pointer's entire body is retained in the
[2026-10-19 history archive](current-work-history-2026-10-19.md).
Read it only for a specific historical question; current Git and owning slice
receipts take precedence. Keep future history in receipts, not this pointer.
