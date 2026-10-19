# Current work — resumption pointer

Updated: 2026-10-19. Inspect Git before acting. This is not hardware permission.

## Active batch

User approved: compact handoff/validation receipts, then a separate explicit
save/load CAN-bindings slice. Native UI acceptance follows operator feedback.
No hardware operation, palette/docking work, new driver or incident repair.

1. **Active:** `codex/compact-validation-receipts`, base
   `4566d81ddac004b836a55c973b994b1e4e7b3a69`.
   [Acceptance and checkpoint](compact-validation-receipts.md).
   Six focused regressions, targeted review and final core report PASS at
   `24d1a46` (clean Git samples, 247 Markdown files). Next: GitHub integration
   and main synchronization before the next branch.
2. **Next:** explicitly save/load provider-neutral CAN bindings. Preserve
   validation/revision guards; loading must never connect or grant authority.
   Separate acceptance plan before implementation; no universal project format.
3. **Later:** native UI acceptance of setup → capture → finish → reopen.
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
- Bindings currently disappear on application restart; multiple definitions
  do not enable concurrent physical sessions.
- Long-running recordings, generic panels/rest-bus authoring, servo integration,
  CAN FD/LIN drivers and chart multi-selection remain separate backlog work.
- Grey accents and functional 80/20 UI remain the accepted direction.

## Historical evidence

The previous pointer's entire body is retained in the
[2026-10-19 history archive](current-work-history-2026-10-19.md).
Read it only for a specific historical question; current Git and owning slice
receipts take precedence. Keep future history in receipts, not this pointer.
