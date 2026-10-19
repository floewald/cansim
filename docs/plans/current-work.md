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

**Latest requested direction — implementation and docs-only integration
authorized:** move toward long-running recording with
[L1a disk-backed growth](long-running-recording-foundation.md), including a
configurable maximum trace size, stop/linked-next behavior and separate total
run budget. First checkpoint is the validated byte policy and red-first boundary
tests; Settings must not imply the old finite recorder already consumes it.
First a segmented storage/reader tracer; then bounded live-owner migration,
range/index/settings and measured load/soak acceptance. Existing finite source
retention is a separate blocker; file rotation alone is insufficient. No new
hardware operation or firmware work is included. Operator approved a
documentation-only PR/merge of the current evidence/plan branch, keeping
incident#86 open, then a small recording slice from synchronized main.
Size controls belong in Settings; do not expose them as enforced until the
live recorder consumes the policy. Do not infer
that a successful reset proved the old fault's cause. First-fault diagnostics stays
a separate open follow-up; panels/rest-bus and servo do not block offline L1a.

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
