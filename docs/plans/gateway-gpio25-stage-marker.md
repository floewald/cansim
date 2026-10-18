# GPIO25 stage-marker test image — preparation and HIL follow-up

Current disposition — 2026-10-18: user accepted operational closure as a
suspected wiring/connection issue after normal guarded firmware restoration
and verified receive/store/reopen. Historical cause remains unconfirmed, not
a proved wiring defect or software root-cause repair. User approved integrating
the investigation branch and proceeding to the real Tauri walkthrough.
The preparation/checkpoint text below is historical; current hardware state
and detailed evidence are in the [run receipt](../../hil/fixtures/gpio25-observer-2026-10-18.md).

Base synchronized 7563496 (PR #83); branch codex/gateway-gpio25-stage-marker.
Operator confirmed gateway D25/GPIO25 unused and accessible on 2026-10-18.
This permits software preparation, not connection, flash or another capture.
Keep the installed 74a60ab test image and existing probes untouched.

## Bounded outcome

Separate session-v2-source-fault-marker profile, defaults, expected macro,
build directory and manifest. It retains the source-fault injection and both
unconditional enqueue refusals. Reject ordinary/mixed configurations, wrong
role or CAN pins overlapping fixed marker GPIO25. No normal/fault-only image
drives GPIO25. UART0 and session grammar stay unchanged; no recovery or new CAN
API. The existing RAM diagnostics remain the exact SDK-error record.

Emit framed pulse-count codes on GPIO25 from the sole owner: startup entry,
attempted stage, startup failure/complete, first loop, first RX byte, first
prepared request and first UART write attempt/result. No periodic heartbeat,
per-byte stream, callbacks, dynamic allocation or new task. GPIO setup failure
disables observation, not gateway startup. GPIO write failure disables later
markers and retains its error; never invent a completed frame.

Frame: high500us/low500us header; N high50us/low50us pulses; high250us/low500us
trailer. Valid N=1..16. Require complete framed capture; counts alone or absent/
malformed markers are inconclusive. Nominal inserted delay <=3350us per frame,
plus GPIO call/interrupt/scheduling time; no interrupts disabled or timing/load
equivalence claimed. Observer perturbation cannot establish historical cause.

## Evidence matrix

| Claim | Evidence | Near miss / non-claim |
| --- | --- | --- |
| Fixed pin and bounded framing | Actual marker C with fake GPIO/time, every code, exact level/delay sequence and initialization failure | Invalid codes emit nothing; interrupted output disables later markers |
| Producer stages agree with GPIO observation | Real UART/TWAI/startup composition with marker implementation, decode fake pulse counts before SDK calls and writes | Same tests without observer; no assertion of real pulse widths/contact |
| Image isolation | Actual profile guard negative matrix and helper manifest/tamper checks | Normal/fault-only binaries never select marker source or app init |
| Authority unchanged | Existing source-fault/guarded and C/Rust composition tests | No Arm or physical effect; normal controller ACK remains possible |
| Ready software | One targeted review, firmware host gate, one final workspace gate, actual ESP marker and normal builds | No flash/HIL or original fault repair |

Use TDD, then one independent review of GPIO isolation, finite work and unchanged
authority. Stop after software preparation at probe/flash gate. Next physical
proposal: with power off, CH5/D4 to verified gateway D25, shared analyser GND
unchanged; fresh preflight and one named flash/capture/restoration procedure.
Do not ask operator to attach now or infer permission from free-pin confirmation.

## Software verification checkpoint

TDD RED: the profile guard originally accepted marker configuration without
its expected test-profile macro (/tmp/cansim-gpio25-profile-red.log). The new
producer target initially could not configure without its implementation
(/tmp/cansim-gpio25-marker-red.log). These prove missing observer/profile
behavior, not reproduction or repair of the historical live UART silence.

GREEN: firmware host gate 26/26 CTest checks plus helper manifest/tamper and
static defaults contracts PASS. Real startup/UART/TWAI composition observes
complete pulse codes before the corresponding SDK calls and first write;
successful and failed startup, GPIO configuration failure, accepted/short
writes, malformed requests, saturation and idle progress remain distinct.
The same composition also passes without the observer. Existing real-C/Rust
Failed-report and original silence replay 2/2 PASS. One targeted independent
review of profile isolation, finite failure handling and unchanged authority
PASS with no actionable findings. No hardware action occurred.

Final workspace gate PASS: 630 Rust tests, format/lint and 231 Markdown files.
Final focused marker/startup/profile checks 4/4 PASS after include/doc cleanup.
Logs: /tmp/cansim-gpio25-host-gate.log, final-focused.log, composition.log,
final-gate.log. Only complete
measured marker frames can later support HIL stage claims. User-confirmed free
GPIO25 does not establish electrical contact or approve deploying the image.

## Build receipt — no deployment

Verified implementation checkpoint c84172b08ee4f83c057e43375779c566d1610bc5.
Actual ESP builds and source/config/image manifests verify for all three
profiles using pinned IDF b774170ff46c393eeb5e495ea37936038d3f4f4f (v5.5.5).
Generated config/compile flags identify the separate marker image; console,
application logging and bootloader logging remain disabled. ELF inspection
finds marker start/emit/error symbols only in the marker image. The 52-byte
source-fault RAM record is present in both fault images, absent in normal.

| Profile at c84172b | App SHA-256 | Manifest SHA-256 |
| --- | --- | --- |
| source-fault-marker | c92e47689c11e69bd2f6bfca15a50f5e3e09083c46fd3dc24d9a59f6532ac956 | 2354fc6a7e8bddac6b5f35e25cc9cfdc6e2bdcdbace7ac3c01c0bacd77aaec1e |
| source-fault, RAM-only | dbcf646649ea4e3a3283165bce52a5be951d2d77c6d9babe013400e93877ca89 | 3b4d7556c20ffbd1136458c3a6cb5641450d6165c77967c99a67994715a91dc5 |
| normal guarded | 2f47d7cda02487ad73ceadbebc8e6f38ce667181ef5345592d52b42903961aab | 9233f3a972fc0f37f2685a32c40421a25ab4030dca8384d11c53d8426c256309 |

Build/manifest logs: /tmp/cansim-gpio25-marker-build.log, marker-manifest.log,
normal-build.log, normal-manifest.log, ram-only-build.log, ram-only-manifest.log.
No flash, reset, serial/analyser open, probe change, physical CAN or motor
command occurred. Installed gateway remains the earlier 74a60ab test image.
Later receipt/integration commits are documentation only; these manifests
remain bound to c84172b and are not valid for flashing a different HEAD. Rebuild
and verify at the selected deployment revision before the approved procedure.

Software preparation is complete. Next is the operator/probe and named HIL
procedure gate in [the observer guide](../../hil/docs/gateway-gpio25-stage-marker.md),
not another unchanged discovery attempt. Stage observation, on-device fault
diagnostic acceptance and historical root-cause resolution remain unproved.

## Investigation continuation

On 2026-10-18 the user asked to keep this fault investigation on one branch
until fixed, rather than merge each diagnostic step. Active branch
codex/gateway-fault-investigation starts from synchronized PR #84 merge
5d408b6a63dc43bc1e3021f934f01b61ddb7b674. Keep related checkpoints here; no
additional merge until the agreed fault-resolution result is complete or the
user explicitly revises the scope. Preserve previous PRs/history.

Operator reports CH5/internal D4 now connected to gateway D25. Read-only checks
found both assigned serial ports present, no serial owner or PulseView/sigrok
capture process, and the local analyser tools available. This is a snapshot,
not permission or a guarantee of ownership at the future run. Marker firmware
and the existing RX host example build at 5d408b6; no device was opened/reset.
These source identities must be refreshed after documentation checkpoints.

Next bounded step: one explicitly approved marker-image gateway flash with
8MHz/240M-sample (30s) D0..D4 capture started before boot, then one RX-only
discovery/diagnostic recording. Confirm current roles/isolated wiring/shared
ground/termination/no actuators and ownership before the procedure. Stop on
unexpected behavior; no retries, ECU flash, Arm, motor commands or implicit
restoration. Complete-procedure confirmation/approval is pending.

Fault-resolution acceptance for the eventual PR:

- Preserve and interpret complete startup/UART marker frames and paired raw
  UART/host evidence, explicitly retaining unknowns and observer timing effects.
- Reproduce a demonstrated defect in a deterministic regression with a near
  miss before repairing it; no speculative recovery or weakening of guards.
- Verify the repair with focused/final software evidence, one required review
  and the agreed real-bench repeat; record installed image/restoration state.

With 9% account budget reported, limit the immediate attempt to that single
diagnostic procedure and its evidence/handoff. Do not start an unbounded repair
or merge because the budget is low. If approval is unavailable, retain this
checkpoint and leave hardware untouched.

The proposed procedure was subsequently freshly confirmed and performed once
at bfab421: [observer run receipt](../../hil/fixtures/gpio25-observer-2026-10-18.md).
New image returns the expected Failed diagnostic and preserves/reopens7records,
but analyser acquisition is incomplete (44,452,352/240M samples, USB timeouts).
D4 remains high in that prefix, so no stage interpretation is justified.
No retry/restoration; marker image stays installed. Historical silence remains
unresolved; keep branch unmerged and investigate offline before a new HIL plan.

## Operational closure acceptance

The later [run receipt](../../hil/fixtures/gpio25-observer-2026-10-18.md) supersedes
the initial incomplete capture above: coordinated startup and paired reply
markers verified, normal firmware restored, 60 frames/clean Stop and independent
reopen of 453 records verified. The user explicitly changed the closure criterion to suspected
wiring/connection with working normal operation, not a required proven cause.
Do not fabricate a regression or fix for an unproved physical mechanism.

Closure checks: current installed image/ownership recorded; raw originals stay
ignored; historical uncertainty retained; native acceptance remains open;
documentation links/whitespace validate. This investigation branch contains
docs/workflow/evidence only relative to PR #84, so unchanged code/firmware
gates are not rerun. Keep one useful outcome per branch/PR, as requested.
