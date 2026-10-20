# Current work — resumption pointer

Updated: 2026-10-20. Inspect Git before acting. This is not hardware permission.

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
not the old silence signature. Offline GPIO25 decoding now shows fault-return22
at1.614ms, before observed EN activity/host request. Current firmware latches
Source on a single unsafe CAN alert and keeps diagnostic UART alive while CAN
drain stops; later ACKs do not clear it. First triggering alert was not retained
and is outside this capture. Rewiring/startup transient is the leading hypothesis,
not proven; marker timing/queue loss and image identity remain alternatives.
Operator subsequently reset the boards and explicitly requested one repeat:
`post-reset-breadboard-E87lbs` passes Idle→Ready→61 frames→clean Stopped,
524/524 finalized/reopened records. Paired15s waveform has exact UART-byte
matches in both directions and180 decoded CAN frames; runtime markers now show
CAN processing, no accepted fault-return22. An initial stale analyser USB-address
launch acquired nothing/opened no host; corrected discovery selected1.4.
No agent reset/flash/control. Reset boundary/cause was not captured; neither
wiring nor ESD is proven. Ports released; no further retry. Next proposed slice:
first-fault reason/alert/SDK-result retention with tests, then a separately
agreed cause-resolving measurement. No firmware repair authorized by this
run; do not close #86. Original captures stay local.

## Active batch

User approved [L1a disk-backed growth](long-running-recording-foundation.md)
and a smaller implementation slice; recording-size controls belong in Settings.
Docs-only [PR#95](https://github.com/floewald/cansim/pull/95) merged at`9f30ae4`,
main synchronized, incident#86 still open. Earlier setup/tooling PRs#93/#94 are
integrated; do not repeat their implementation or gates.

The [byte-policy checkpoint](recording-size-policy.md),
[PR#96](https://github.com/floewald/cansim/pull/96), is integrated at`eb3ace4`;
main was synchronized before starting `codex/segmented-recording-prefix` there.
The [prefix store](segmented-recording-prefix.md) adds linked byte-bounded files
and bounded-memory sequential recovery beyond8192 records. Prefix closure never
finalizes a run or invents a source Stop. Sixteen new focused tests and one
targeted review PASS. Final core report PASS at runtime`c700869`:668 tests,
format/lint and252 Markdown files, unchanged clean samples. Delivery
[PR#97](https://github.com/floewald/cansim/pull/97): verify integration
and synchronize main before continuing; do not repeat this unchanged gate.
No live-owner, UI,
Settings, control, firmware or physical change. Next focused command:
`cargo test --locked -p cansim-recording-local --test session_v2_segmented_prefix --offline`.

Next after integration: producer-bound terminal commitment, then bounded
live-owner migration, range/index/Settings and measured load/soak acceptance.
Finite source retention remains a separate blocker. Do not display size limits
as enforced by the old recorder. First-fault diagnostics, panels/rest-bus, servo
and native walkthrough remain separate; no new physical operation is included.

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
- Explicit local saved bindings are integrated, not a
  portable project format; multiple definitions do not enable concurrent sessions.
- Long-running recordings, generic panels/rest-bus authoring, servo integration,
  CAN FD/LIN drivers and chart multi-selection remain separate backlog work.
- Grey accents and functional 80/20 UI remain the accepted direction.

## Historical evidence

The previous pointer's entire body is retained in the
[2026-10-19 history archive](current-work-history-2026-10-19.md).
Read it only for a specific historical question; current Git and owning slice
receipts take precedence. Keep future history in receipts, not this pointer.
