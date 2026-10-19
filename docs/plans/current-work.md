# Current work — resumption pointer

Updated: 2026-10-19. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Integration and active work

**Provider-neutral CAN setup — 2026-10-19:** PR #91 integrated at `352322f`;
main synchronized before `codex/provider-neutral-hardware-setup`.
[Accepted slice](provider-neutral-hardware-setup.md): process-local network /
provider / endpoint / channel intent with revision guards; existing ESP fixed
profile through that boundary, simulated second-provider contracts and honest
unavailable Vector/custom entries. Multiple definitions, not simultaneous
physical sessions. Software complete: targeted review, core636/Markdown245,
native80/strict Clippy and reference Node/npm install/build/frontend aggregate
PASS. Runtime `fa7ce6a`; `423287e` fixes only a sliced-App test stub, with the
frontend aggregate rerun PASS. Delivery
[PR #92](https://github.com/floewald/cansim/pull/92); inspect current Git/PR state,
verify head/base and sync main after GitHub integration. No hardware operation,
palette work or incident #86 repair; native window/real drivers remain unproved.
Next: operator UI feedback and separately scoped saved project bindings or a
selected second-driver discovery/receive slice, not automatic SDK integration.

**Saved recording inspection — 2026-10-19:** PR #90 merged at9b30a03 and
main synchronized. User accepted read-only reopening of retained guarded
recordings; branch `codex/guarded-recording-inspector` starts from that base.
[Acceptance/resume](guarded-recording-inspector.md). Include W3a backlog note
for multi-selected/thicker signal curves only; do not implement or polish it.
Fixed owned file, joined source/closed writer, bounded pages and historical
chart; no hardware/replay/import or authority changes. The 7% docs-only checkpoint
was `e977275`; runtime/native DTO and actual React inspector are now implemented.
Software complete at `8146de0`: targeted read-only review, core gate (631 tests /
243 Markdown files), native 78/strict Clippy and reference Node/npm clean
install/build/frontend aggregate PASS. Delivery is
[PR #91](https://github.com/floewald/cansim/pull/91); inspect live Git/PR state,
verify its head/base and synchronize main after GitHub integration before the
next outcome. Receipt-only changes do not alter tested code. Next candidate:
normal setup driving Operate, then separately planned long storage. No native
window/HIL/load or incident #86 repair claim. Resume from the slice receipt,
not theme work or another hardware attempt.

**Neutral interface / functional priority — 2026-10-19:** user explicitly
reverted the sage accent and deferred fine visual design (80/20). Branch
`codex/neutral-interface-accent` from clean synchronized mainecc14b8 (PR #89
merged). Grey brand/primary actions in dark/light; black workspace, semantic
signal/error colours and working handlers unchanged. Verify/integrate this
small rollback (reference frontend, contrast and Markdown gates PASS), then
resume owned read-only saved-recording inspection in the
UI. Persistent catalog/import, generic setup and long storage remain separate.
[Palette receipt](black-workbench-theme.md#neutral-interface-follow-up--2026-10-19).
No hardware access; unresolved incident #86 remains open.

**Functional work resumed — 2026-10-19:** user deferred accent trials and
general cleanup. PR #88 is merged atad55386; clean main synchronized before
`codex/guarded-file-completion`. Next bounded outcome is explicit storage-only
Finish saved files after source join, with separate audit/trace results and
no hidden Stop/Disarm/Close. Implemented: focused regressions, one targeted
review, final reference frontend gate and 242-file Markdown gate PASS.
[Acceptance and resume](guarded-file-completion.md). Next candidate is owned,
read-only saved-recording inspection; integrate/sync before starting it.
No hardware access authorized or needed; colours unchanged, issue #86 open.

**Black workbench presentation — 2026-10-19:** diagnostics PR #87 is merged
at67dbf08 and main was synchronized before `codex/black-workbench-theme`.
User approved neutral black dark-mode background and Start/Record treatment.
Actual app and isolated layout proposal now use black workspace, separate
neutral menu/sidebar and charcoal panes. Existing Connect capture/Start fake
recording gain presentation only; global Start/Record lifecycle remains unwired.
Focused regressions, reference Node/npm clean install/build/frontend aggregate
and browser Dark/Light/System inspection PASS. See the
[slice receipt](black-workbench-theme.md) for limits and final delivery status.
Verified code16a3217; [PR #88](https://github.com/floewald/cansim/pull/88).
After confirmed merge, synchronize main; next slice is capture lifecycle UX,
not additional palette variants. Global Start/Record and docking remain separate.
No hardware open/reset/flash/control; issue #86 remains OPEN.

**Current outcome split authorized — 2026-10-19:** integrate generally useful,
verified diagnostics and synthetic signature tests separately from the physical
fault. [Issue #86](https://github.com/floewald/cansim/issues/86) remains OPEN;
no root cause or repair is claimed. This user decision supersedes historical
"keep branch unmerged until fixed" notes below for this software-only outcome.
Reviewed branch codex/native-handshake-diagnostics contains no speculative deadline,
watchdog or reset-control fix. New actual C platform/UART/GPIO composition and
producer-generated fixture/real Rust RX-owner test pass healthy, observer-error,
pre-request interruption and explicit Source-fault cases (3 read widths).
Firmware host31/31 and targeted completed-diff review PASS. Final workspace
gate631tests/240Markdownfiles, native78tests/strictClippy and reference
Node24.21.0/npm11.19.0 clean install/build/frontend aggregate PASS. Tested code
04974fc189cb70b76ae2f8f6e052641c5a1273e8 against base886deb6; delivery is
[PR #87](https://github.com/floewald/cansim/pull/87). Inspect live Git/PR state:
after its merge, sync main before selecting independent UI work. No new HIL
attempt. After verified tooling integration and
main sync, select a small UI slice; do not stack unrelated features here.
User also reports a BME280 module available; sensor integration is deliberately
deferred, with physical pinout/power/interface verification still pending.

**Operator return, EN-only observation PASS; fault remains open:** GPIO0 pad
identified by power-off continuity report but not safely grippable; operator
chose existing EN/UART/CAN/GPIO25 probes, CH7 disconnected. Fresh0001gateway/
6ECU unchanged isolated bench confirmation, one cued native Connect/Stop/Close.
Full30s/8MHz waveform in hil/artifacts/native-en-return-96qgHb; EN12transitions
over66.5us precede first request81.563ms, progress continues across disturbance.
Host codecs decode166Evidence/clean matching Stop; waveform covers91Evidence
and exact UART prefixes only, not later Stop. New boot8789880667483285742,
Ready uptime~353s, so not same-boot comparison with the prior run. Finalized
trace independently reopened1325records/166frames/faultNone/omissions0; audit
final copy retained but not decoded. Ports/analyser released, diagnostic
firmware unchanged; no flash/reset/Arm/target/retry, no root-cause repair or new
software regression claim. [Receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#operator-return--en-only-observation--2026-10-19).
Stop unchanged retries; next discriminator/secure GPIO0 access needs agreement.
Integration follows the current explicit outcome split above, not fault closure.

## Earlier checkpoints (historical; current outcome split above takes precedence)

**Local support report implemented — software verification PASS:** operator is
away from HIL and authorized [local export](local-support-report.md), no hardware.
Closed owned-attempt JSON, allowlisted metadata, separately opted-in bounded
serial text/error details, private create-new output and no automatic upload.
Seven focused tests, full native78/78, strict Clippy, reference Node/npm clean
install/build/frontend aggregate, one targeted review and workspace gate
(630 Rust tests/239 Markdown files) PASS. [Usage](../user-guide/local-support-report.md).
Export does not close/finalize or change source/control state. Current-process
closed attempts only; old folders are not imported and crashes are not collected.
Keep investigation branch unmerged. GPIO0/BOOT observation remains deferred
until operator returns; no open/reset/flash/retry or fault-repair claim.

**Offline opening/reset-control analysis complete:** native and CLI share the
same unchanged adapter opener and pinned serialport4.10.1. Default DTR=None
means no explicit library DTR write, not electrically guaranteed inactivity;
no explicit RTS/HUPCL policy. macOS settings/flush occur before byte diagnostics.
The reply deadline starts at request dispatch, not opener entry; do not enlarge
it to explain gateway progress cessation. Failure interruption~82ms before
request versus successful EN disturbances~79ms before request is correlation,
not causal proof. [Analysis and discriminating next step](native-handshake-diagnostics.md#offline-serial-opening-and-reset-control-analysis--2026-10-19).
No code/firmware/hardware change. Recommended next measurement needs a verified
GPIO0/BOOT observation alongside EN during recurrence; power-off attachment
and a fresh bounded procedure remain a decision gate, not automatic permission.
Latest traffic now finalized/reopened:2423records,296frames, clean Stop, no
fault/omissions. Audit pending marker removed; no independent audit read claim.
Keep investigation branch unmerged; do not perform unchanged retries.

**Paired native connection receipt PASS, intermittent cause open:** operator
confirmed ready/unchanged bench, then one Connect/Stop/Close with full30s/8MHz
D0..D5 waveform in hil/artifacts/native-connection-en-dU3nzK. Same boot as the
prior evening, epoch2Stopped -> Ready3,296 evidence packets -> matching clean
Stopped/next_sequence735. New connection.diag exported: opener137.283ms,
underlying destructor55.040ms, PID15518/builda102edc-modified. These are callback
intervals, not OS reset timing. EN has12 sampled transitions over46.375us before
request; valid UART-read progress continues across it. UART equals the host
prefix only; Stop is outside waveform. Both ports released; diagnostic firmware
unchanged, no reset/flash/Arm/target/retry. [Receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#native-connection-lifecycle-receipt--2026-10-19).
Initial traffic prefix was Incomplete; subsequent Finish produced an independently
reopened Finalized2423-record trace with clean296-frame summary, zero omissions.
Audit96bytes/pending marker removed; not independently reopened. New diagnostics
work on this run; fault not reproduced or repaired. Keep branch unmerged.
Offline comparison is complete above; no automatic retry.

**Native connection receipt implemented — software verification:** optional
`connection.diag` beside unchanged serial.diag now retains bounded opener/drop
timing plus process/build provenance. Separate clocks and destructor/API scope
are explicit; no DTR/RTS/firmware/authority change. [Usage](../development/native-connection-diagnostics.md)
and [accepted slice/evidence](native-handshake-diagnostics.md#authorized-next-software-slice-connection-lifecycle-receipt).
Native71tests and strict Clippy PASS; reference Node24.21.0/npm11.19.0 clean
install/build/all browserless tests PASS; focused read-only review PASS including
unrelated-parent-Git near miss. Workspace final gate PASS:630 Rust tests,
format/lint and237 Markdown files. Source edits began with both ESP endpoints unowned; dev watcher
could rebuild the passive app, but no serial/analyser/flash/control action ran.
Fault remains open; keep this branch unmerged. Next new physical attempt must
be coordinated with EN recording and the rebuilt app, not an unchanged retry.

**Latest operator warm reconnect PASS, no analyser:** attemptf2e4a32e shares
boot15650324234046650175 with the prior pass, ReportStopped/epoch1 -> Ready2,
140 decoded evidence packets -> matching Stopped/next_sequence439. Original
diagnostics1093events/12,632bytes, untruncated. No waveform/EN observation for
this additional click. [Host-only receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#operator-warm-reconnect--host-evidence-only).
Traffic remains Incomplete938record prefix/119frames; pending marker still
present, Finish click uncertain. Audit pending marker removed. No retry to
repair storage status. Owners released, diagnostic image remains, fault open.
Post-Stop failure is not deterministic; avoid more unchanged Connect attempts.
Host opener/close/process preparation is now implemented above; separately
agreed capture of recurrence with EN monitored remains pending. Keep branch unmerged.

**Latest six-channel native attempt PASS, cause open:** CH6/D5 added to gateway
EN (GPIO0 unprobed); full30s/8MHz waveform in hil/artifacts/native-en-paired-JJF60y.
Attempt7b06a669: Discover/Ready,299CANframes, clean Stop/fault=None/omissions0.
Finalized2454-record trace independently reopened. EN has a40.5us low pulse
79ms before first request, but execution continues/Ready uptime~80s: no reboot
at that pulse demonstrated. UART waveform equals only the host prefix; Stop
occurs after acquisition. [Receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#six-channel-native-acceptance--en-comparison).
No reset/flash/control, owners released, diagnostic firmware remains installed.
Operator confirmed both ESPs power-cycled after EN probe attachment; this is a
fresh-boot pass, not recovery of the prior failed runtime. Attach future probes
only after target power is off. Both storage Finish actions confirmed clicked.
Next proposed single same-boot warm reconnect after Stop/Close with EN observed;
do not retry automatically or call the intermittent fault fixed.

**Native failure paired with runtime markers:** operator clarified no click in
the initial idle-only window, then explicitly clicked once in a fresh30s/8MHz
capture. Full240M samples, attempt8cf06c42:35events/48bytes, no truncation,
three exact Discover requests on D1 and no reply edges on D0. Progress stops
during a partial marker about82ms before first wire request; later gateway CTX
pulses cease and CAN decoder sees many NACK slots. No valid parse/write marker,
boot identity or reset receipt. Do not label an exact SDK hang, watchdog cause,
or UI-only bug. [Receipt / fault hypotheses](../../hil/fixtures/runtime-progress-2026-10-18.md#paired-native-failure-with-runtime-progress).
No reset/flash/Arm/control/retry; both ports/analyser released, runtime diagnostic
image remains installed. Next discriminate reset/boot-control versus execution/
electrical interruption with an EN/reset observation, after separately agreed
power-off attachment/preflight. Current v2 opener has no explicit DTR/RTS
policy; this is a hypothesis, not grounds for an unmeasured workaround.

**Latest HIL — runtime diagnostic installed:** user approved one gateway0001
flash/reset and5s RX-only check; ECU6 unchanged, no servo, GPIO25 still CH5/D4.
Clean9a02947 runtime-marker app931a55c4/manifest/ELF preserved and flash verified.
Full20s/8MHz capture:61 frames/clean Stop/fault=None,468 I/O events/5679 bytes,
untruncated; analyser UART bytes equal host112written/5567read exactly.
Decoded20,738 complete progress frames and143 ambiguous candidates; repeated
scheduler20/21 progress, no observed watchdog reset. Final UART-entry7 at
19.996s is capture-end censored, NOT a hang. [Run receipt](../../hil/fixtures/runtime-progress-2026-10-18.md).
**Diagnostic firmware remains installed**, not normal e5606f4; no restoration
was authorized/attempted. Source/analyser released, ports unowned. Root cause
not reproduced; no more reset/retry/control implied. Next agree a bounded
same-boot condition experiment or normal restoration. Keep investigation open.

**Native handshake recurrence — investigation reopened:** PR #85 merged and
main synchronized at `886deb6`; new branch `codex/native-handshake-diagnostics`.
The user's next native Connect retained 35 events/48 bytes: three accepted
Discover writes, no reply, deadline. This supersedes operational closure below,
not the successful CLI evidence. No cause proved. Two app instances observed;
neither held the ESP ports at inspection. One user-authorized coordinated
[paired native observation](../../hil/fixtures/native-handshake-paired-2026-10-18.md)
completed: full30s at8MHz, exact48 request bytes on D1/RX0, D0/TX0 high with
zero transitions/reply; native deadline again. No reset/flash/control. Analyser
closed and ESP ports unowned at post-check. Do not repeat; next is offline
gateway failure-domain/lifecycle analysis, preserving probe-contact uncertainty.
**CLI comparison at ed08f83:** one explicitly requested5s receive check with
full10s analyser capture received62 frames/clean Stop/fault=None. Crucially ROM
reported `TG0WDT_SYS_RESET` during capture before replies, plus a bootstrap
framing warning. No deliberate reset/flash/control; no repeat. This is not a
same-state CLI-versus-UI comparison. Source/analyser released, ports unowned.
**Authorized next slice — runtime checkpoint preparation:** separate normal
`session-v2-runtime-marker` image now adds GPIO25 operation entry/return and
scheduler pause/resumption without Source injection or watchdog changes.
Code4409bb5: all29 firmware host checks, helper/static/profile guards, one
targeted review and `cargo xtask check` (630 Rust/235 Markdown) PASS. Actual
pinned-SDK runtime, normal and old fault-marker builds/manifests verify;
observer symbols occur only in their own images; watchdog settings match.
No hardware operation or cause/fix claimed;
installed image remains normal e5606f4. See [runtime guide](../../hil/docs/gateway-runtime-progress.md).
Next separately approved gateway-only diagnostic flash/paired observation;
no further run implied. Receipt commits invalidate manifest HEAD matches:
rebuild/verify selected clean deployment revision first. Keep branch open.
[Incident and next report slice](native-handshake-diagnostics.md) records original
artifact/hash, measurement bounds and requested local support-report feature.
General report export/error persistence is not implemented. Preserve running
code for the measurement; no report feature or hardware pass claimed yet.

**Investigation operationally closed — native walkthrough next:**
codex/gateway-fault-investigation from synchronized
5d408b6a63dc43bc1e3021f934f01b61ddb7b674 (PR #84 merged).
User explicitly accepted suspected wiring/connection as the working
classification and approved closure/integration on 2026-10-18. This supersedes
the branch hold, not the unknown historical cause. Gateway0001 runs normal
e5606f4 guarded-v2 firmware after an explicitly approved restoration; ECU6
unchanged, no servo, CH5/D4 remains on gateway D25 (normal emits no markers).
No live capture/grant; latest owners released.
**Positive HIL:** coordinated reset at e6d6587 captured full30s, ROM boot and
markers1..9,11. Approved post-reset paired discovery at c654571 captured full10s,
markers12..15 and exactly matching16-byte request/46-byte reply across analyser
and host. Valid Failed report/epoch0; untruncated I/O7events/62bytes, recording7
records finalized/reopened. No application TX/control. No more button presses.
[Run receipt with originals/hashes/history](../../hil/fixtures/gpio25-observer-2026-10-18.md).
Historical silence and first USB acquisition loss remain unexplained. Fragile
wiring plausible, not proven; regressions do not reproduce a loose wire.
**Restoration gate PASS at e5606f4:** verified normal flash plus one5s RX-only
baseline,60 frames (50status/10heartbeat), clean Stop, fault=None/omissions0,
453records finalized and independently reopened. Diagnostics444events/5590bytes,
untruncated. No ECU/analyser operation, Arm/motor command or retry. Do not repeat.
**Next:** integrate this docs/evidence PR, sync main, then user starts the real
Tauri app for a receive/chart/short-record/reopen walkthrough. Existing native
bindings are implemented; do not reimplement or repeat the CLI baseline.
Inspect the visible setup before a freshly scoped native Connect; no Arm,
target or servo in the first walkthrough. No serial/analyser action authorized
by this closure. Rebuild/verify a selected clean HEAD only for a newly
approved future deployment; receipt commits invalidate old manifest HEAD matches.
Learning guide includes guarded binding and measurement-evidence lessons.
See [investigation scope](gateway-gpio25-stage-marker.md#investigation-continuation).

**Software preparation complete:** [GPIO25 stage-marker test image](gateway-gpio25-stage-marker.md),
branch codex/gateway-gpio25-stage-marker from synchronized 7563496 (PR #83).
Checkpoint c84172b: separate marker profile and bounded framed stage codes;
26/26 firmware host checks plus helper/static contracts, C/Rust replay 2/2,
one targeted review and workspace gate (630 Rust tests/231 Markdown files) PASS.
Actual marker, RAM-only fault and normal ESP builds/manifests verify; marker
symbols occur only in its own image. No UART0 text or normal-image GPIO change.
Operator confirmed D25 unused/accessible, but no probe attachment/reset/flash/
capture occurred. Installed gateway remains 74a60ab. Next: power-off CH5/D4 to
gateway D25 and one freshly approved named observer procedure; see plan.
Receipt-only commits invalidate checkpoint manifest HEAD matches for flashing;
rebuild/verify the selected deployment revision first. Root cause is unresolved.

**Software preparation complete:** [gateway startup-stage diagnostics](gateway-startup-stage-diagnostics.md),
branch codex/gateway-startup-stage-diagnostics from synchronized da661ae (PR #82
integrated receipt/probe correction). Preserve exact startup stage/SDK errors
and bounded UART progress through the real adapters, no UART0 debug text or
recovery. Source-fault-only RAM observation; analyser exposure awaits a verified
free-pin decision. No hardware action, flash, new probe or repair authorized.
Checkpoint 6ca0431: actual-driver startup/progress composition, 24 CTest checks
plus helper/static/manifest gates, C/Rust 2/2, one targeted review and core gate
(630 Rust tests/229 Markdown files) PASS. Both source-bound normal/fault ESP
builds and manifests PASS; 52-byte diagnostic symbol only in fault app.
Delivery [PR #83](https://github.com/floewald/cansim/pull/83); inspect actual
merge/main before repeating work. Next verified free-pin/out-of-band observer
decision, not another unchanged HIL attempt. Current ESP image remains 74a60ab.

**Probe identity clarified:** operator confirmed yellow CH3/D2 probes gateway
D21/CTX, not ECU D21. Saved preset/docs/test corrected; earlier run-note node
labels are explicitly superseded, originals preserved. Constant-high D2 cannot
be interpreted as ECU silence. UART evidence and pending software startup/UART
analysis remain unchanged. No wiring/firmware/hardware action for this correction.

**Latest ground-correction comparison — silence persists:** operator identified
the loose lead as gateway ESP GND to its own transceiver, then freshly confirmed
it seated, both boards powered again and no servo. One authorized20s/8MHz
paired analyser/RX-only check at receipt-only eaab73e: all48 host writes exactly
match D1/RX0; D0/TX0 high throughout, no reply/Ready/CAN. Diagnostics35events/
48bytes untruncated; Finalized3record stream independently reopened with same
deadline failure. No flash/deliberate reset/control, ECU unchanged, ports and
analyser released. Originals ignored in
hil/artifacts/source-fault-ground-fixed-mFlbDQ/; details in the run receipt below.
Test image remains installed; no restoration. Ground correction/re-power did
not resolve the symptom, but software root cause remains unproved. Next
software-side startup/UART/Failed-service analysis, not more blind HIL retries.

**Current HIL gate stopped — unexpected silence:** [Source-fault run receipt](../../hil/fixtures/source-fault-hil-2026-10-18.md),
receipt-only branch `codex/source-fault-hil-receipt` from merged/synchronized
`74a60ab` (PR #81). User approved the complete named fault/restore procedure.
One verified fault-image flash succeeded, but the single RX check timed out:
three locally accepted Discover writes, no reply bytes/report/Ready/CAN.
Diagnostics35 events/48 bytes untruncated; Finalized3-record stream independently
reopened with the same failed summary. This is FAIL, not expected Failed-report
acceptance. **Test image remains installed; normal restoration NOT attempted.**
Both ports released, ECU/analyser/actuators untouched; no Arm/control/retry.
Originals ignored in `hil/artifacts/session-v2-source-fault-HBVgUn/`.
Operator then requested one paired analyser observation:20s/8MHz/160M samples,
one RX-only run, no flash/deliberate reset. All48 host request bytes exactly
match D1/RX0 decode; D0/TX0 sampled high throughout, no reply. Internal UART
consumption/startup/progress and TX clip contact remain unproved; no root cause.
Originals ignored in hil/artifacts/source-fault-paired-NXBi6G/.
Test image still installed, serial ports/analyser released. Next inspect
startup/Failed diagnostic and UART-driver seams before proposing minimal
instrumentation; no blind retry, spare-pin attachment or repair yet authorized.
Restoration/healthy baseline remains a separate decision. The receipt supersedes
the no-hardware-yet pointer below; do not repeat either completed run.

**Software preparation complete:** [controlled source-fault profile](guarded-source-fault-profile.md),
branch `codex/guarded-source-fault-profile` from synchronized `917a2fc` (PR #80
receipt merged; do not repeat its flash/healthy run). Prepare separate compile-time
gateway-only Source-fault image, no host toggle or electrical bus disturbance,
with unconditional controller-enqueue refusal and explicit image/manifest guards.
Normal images and existing wire/runtime contracts stay unchanged. Physical
fault-image flash/check plus normal restoration/baseline need one fresh named
procedure approval after software preparation; no hardware action yet authorized.
Checkpoint `4fa1a77`: real platform/profile TDD red→green, firmware host gate
23/23 plus helper/static guards PASS, Rust composition 2/2 and targeted review
PASS. Both source-fault and normal guarded ESP images build and their separate
manifests verify; generated flags/symbols distinguish injection/no-send from
normal mode. Workspace gate PASS: 630 Rust tests, format/lint, 227 Markdown files;
log `/tmp/cansim-source-fault-final-gate.log`.
Delivery: [PR #81](https://github.com/floewald/cansim/pull/81). Inspect actual
merge/main state and rebuild/inspect both manifests against the selected merged
revision before asking for the one HIL procedure. Do not repeat completed gates.

**Latest completed HIL gate:** [healthy deployment/receive receipt](../../hil/fixtures/guarded-discovery-repair-2026-10-18.md).
PR #79 merged at `08e5132`; one newly approved guarded gateway build/flash and
five-second RX-only run PASS: 60 frames (50 status/10 heartbeat), clean Stop,
521 acknowledged/finalized/independently reopened records, no reported fault
or omissions. Gateway 0001 now has this image; ECU 6/analyser/servo unchanged,
ports released. This is healthy-path acceptance only: no source fault occurred,
and flash reset the old state. Next gate is a separately planned/approved
bounded on-device source-fault diagnostic exercise, not an unchanged retry or
claim of historical root-cause resolution. No further physical action authorized.
Receipt-only branch `codex/guarded-discovery-hil-receipt` starts at `08e5132`.

**Active software repair:** [faulted-discovery diagnostic repair](failed-discovery-regression.md),
branch `codex/failed-discovery-regression` from synchronized `e6c3581`.
User authorized repair, small original fixture promotion and missed-coverage
lesson. Initial real-ESP-step RED reproduced 0/16 UART bytes consumed after a
source fault. Guarded Source-only diagnostics now reply Failed through one
separate bounded slot; original fault/evidence/controller state stay frozen,
non-Discover and uncertain-write recovery stay blocked. Host explicitly faults
without Start. Original 35-event diagnostic replay and actual-C report → real
serial/owner composition pass; C host gate 22/22 and targeted independent review
PASS. Workspace final gate PASS: 630 Rust tests, format/lint and 224 Markdown
files. Verified code `5632786` is in [PR #79](https://github.com/floewald/cansim/pull/79);
integration follows the standing verified-slice policy. On resumption inspect
the actual merge/main state and guarded build manifest before repeating work.
Next source-bound gateway build/manifest inspection, then fresh named HIL
preflight/authorization. No hardware open/reset/flash/control occurred;
the original live fault/state/cause remain unknown. Large waveform stays local.
The completed healthy build/flash/receive gate above supersedes that next-build
pointer; inspect the actual receipt/Git state before repeating any work.

**Latest diagnosis — requests reach probed RX0, no reply:** after complete
rewiring, passive CAN observations returned. One separately approved
[paired run](../../hil/fixtures/rewired-discovery-analysis-2026-10-18.md) at clean
`974817c` then timed out: analyser D1 decodes all 48 bytes exactly matching
three host Discover writes; D0 stays high for 30 s with no response. CAN-shaped
activity continues. No Ready/control; diagnostics untruncated, optional 3-record
prefix independently Incomplete. Code/reviewer found a supported mechanism:
guarded source Failed stops UART/discovery entirely without stopping the CAN
controller. Existing focused C tests 3/3 PASS; live latch/cause/identity remain
unproved. The software-only diagnostic repair above supersedes the proposed
visibility discussion; no speculative bypass, timeout tuning, reset, flash
or additional Connect authorized. Ports/analyser released, servo untouched,
app retains failure. Originals ignored in
`hil/artifacts/native-guarded-v2-rewired-paired-Tpwgjr/`; prior captures preserved.
Operator later moved bench; reconfirm contacts/preflight before future hardware.

**Completed software / next diagnostic gate:** [native I/O diagnostics](native-guarded-v2-diagnostics.md),
branch `codex/native-guarded-v2-diagnostics` from synchronized `aa28dbf`.
User authorized diagnostics-only attachment/offline proof. Backend checkpoint
`a405a34` and UI/shared report fixture `d2e5936` are verified. Scoped native
18/18, full desktop 60/60, adapter diagnostics 6/6, all-target desktop Clippy,
reference frontend install/build/aggregate, format/220-file Markdown/diff and
targeted review PASS. Later receipt edits are docs-only.
Delivery receipt: [PR #75](https://github.com/floewald/cansim/pull/75).
Inspect actual integration and sync main before requesting one fresh named
diagnostic Connect/UART capture. The open native app predates this feature: rebuild/relaunch
before that run, with ownership/preflight checked again.
No unchanged core/firmware suite or physical retry. Observer is default-off on
the existing raw stream; export follows source closure, independent of required
audit/optional trace. No deadline change; request a named diagnostic run after
software integration. Historical failure remains unresolved below.

**Current HIL finding — do not retry:** after PR #73 merged at `c1e2010`,
one approved native receive/recording Connect failed discovery. The
[run receipt](../../hil/fixtures/native-guarded-v2-startup-2026-10-17.md) records
three locally accepted Discover writes, no positive reads/Ready/CAN, a closed
source and an independently verified incomplete prefix. No Arm/target, flash,
reset or repeat Connect. Ports are released; app remains on historical failure.
Fresh-context analysis found no native/headless serial-setting divergence;
cause is unknown. Bounded native I/O diagnostics and silent-peer retention
are now verified in software above, not a root-cause repair. Request one fresh
diagnostic Connect/UART capture, not another routine HIL retry.
Raw evidence stays ignored in `hil/artifacts/native-guarded-v2-startup-k46Ohi/`.

**Software batch complete, integration receipt:** PR #72 merged at `1218988`;
[PR #73](https://github.com/floewald/cansim/pull/73), branch
`codex/native-guarded-v2-chart`, adds the [same-source chart](native-guarded-v2-chart.md)
at `bfd87cb` and small test-only allocator repair `f1ad144`. Strict projection,
stable Ready origin and raw-linked markers are software-bound. Application
3/3, scoped native 12/12, full desktop 54/54, core gate, all-target desktop
Clippy, reference frontend install/build/aggregate and two narrowly scoped
review closures PASS. Five original gate failures were stale test-name
collisions, reproduced/green without deleting evidence or changing the writer.
Later receipt edits are docs-only. Inspect actual PR integration and sync main;
if main contains `f1ad144`, do not reimplement or repeat unchanged full gates.

**Next feedback gate:** native UI walkthrough and one freshly named HIL
receive/chart/short-recording/fixed-control acceptance. No more software batch
scope is implied. Do not repeat CLI proof or expand into servo/docking/panels/
LIN. User deferred servo and reports bench restored after analyser removal;
this is not fresh roles/wiring/ownership confirmation or hardware permission.

**Completed recorded-command checkpoint:** PR #71 merged at `9e5905e`, main synchronized before
`codex/native-guarded-v2-control-recording`. [Recorded command binding](native-guarded-v2-control-recording.md):
explicit exact displayed-selection actions, staged/uncertain/controller DTOs,
optional pre-created whole-attempt trace, independent trace/audit finalizers.
Eleven focused native contracts + actual component/shared producer fixtures
pass; single review's poll-failure latch finding closed with red/green regression.
Final Rust gate, desktop 53/53/all-target Clippy, reference frontend gate,
docs/format/diff PASS at `bd5c048` in [PR #72](https://github.com/floewald/cansim/pull/72)
(later receipts docs-only); merged and synchronized at `1218988`. Do not
recreate this owner/recording/control checkpoint. No hardware action authorized.

**Completed native connection slice:** `codex/native-guarded-v2-monitor` from
synchronized `10ae8b5` (PR #70 merged). The [first v2 binding](native-guarded-v2-monitor.md)
connects actual Operate to the existing audited background owner: explicit
guarded profile/endpoint/preflight, shared reservation registry, settings-bound
audit storage, passive bounded observations, separate Stop/resource join/audit
finish. No command API/buttons, optional full trace or chart binding yet.
Five offline Rust contracts and the shared producer-DTO/frontend contract pass;
review receipt-retention finding repaired with a failing mutation regression.
Final core gate, desktop 47/47/all-target Clippy, reference frontend build/full
aggregate, docs/format/diff PASS at implementation `42946f3` in
[PR #71](https://github.com/floewald/cansim/pull/71); later receipts docs-only.
Inspect actual PR/Git integration and synchronize main before the next slice.
No serial/analyser, reset, flash, CAN command
or servo action occurred. Next complete gates/integration, then guarded command/
optional trace/chart composition and a freshly authorized native HIL attempt.
Do not recreate the CLI/worker or repeat prior hardware proof.

**Actual UI composition:** proposal PR #69 merged at `0ab842c`; branch
`codex/native-workbench-composition` implements the approved first
[native-entry layout](native-workbench-composition.md). Normal Tauri launch,
Analysis: existing Rust virtual report → shared chart/latest messages/selected
frame/example summary. No proposal data imported. Left searchable/grouped
signal table, magnifier icons and contextual help; 30-series contract keeps
all samples and readable scrollable lanes. Appearance stays in Settings.
Reference frontend gate and focused producer tests pass; actual App browser
render uses freshly exported Rust data. Native launch succeeds, but native
window interaction is not accessible to the UI tool. Guarded-v2 native hardware
binding, live recording/controls, docking, overview navigator and servo remain
open. Legacy Operate tools are explicitly labelled v1-incompatible with the
deployed gateway. Implementation `c02b9e4` is verified in PR #70; later receipt
edits are docs-only. Inspect actual Git/PR integration, then synchronize main
and continue v2 setup/binding, not another mock or repeated layout/CLI work.
No hardware was opened or changed; no repeat HIL cycle is authorized.

**Current checkpoint:** guarded-v2 physical cycle passed on 2026-10-17;
[measured receipt](../../hil/fixtures/session-v2-guarded-2026-10-17.md).
Exactly one freshly approved gateway-only flash and target-725 cycle at clean
`c5c4d27`: controller success, later ECU status target 725/actual 13, confirmed
Disarm/clean Stop, 11 acknowledged audit entries and 90 trace records/5 frames.
Both files independently reopen Finalized; audit records match the full trace.
Raw artifacts stay local in `hil/artifacts/session-v2-guarded-wDPio3/`.
ECU `6` unchanged, servo absent; gateway `0001` now guarded-v2. Native H2/v1
controls cannot use this image. No restore, second run or further control
authorized. Disarm is not ECU-motion stop; actual 13 is not arrival at 725 or
physical shaft feedback. Next: explicit application setup/native binding of
existing guarded owner/monitor/chart, not another owner or repeated HIL proof.
UI/panel/rest-bus design, indefinite recording and servo remain separate gates.

Software batch already integrated:
PR #64 (`80f5b0a`) optional guarded trace; PR #65 (`e702f0c`) explicit guarded
serial transport; PR #66 (`57f5535`) headless audited cycle and commands. Do not
recreate these layers. Scope/gate receipts are in their linked plans below.

The source-bound build/manifest was verified for that exact physical run;
it is historical evidence, not a flash manifest for arbitrary later HEADs.
Do not repeat the completed cycle. Future physical work needs fresh roles,
wiring/actuator/ownership checks and explicit named authorization.

The detailed entries below are completed checkpoints/history, not active branches.

PR #65 merged at `e702f0c`; main synchronized to the reviewed tree. Active
software-only slice: [headless guarded-v2 bench](guarded-v2-headless-bench.md),
branch `codex/guarded-v2-headless-bench` from that base. Prepare one explicit
fixed-cycle CLI and synthetic adapter/owner/file/reopen proof, then request
fresh named HIL permission before any hardware action. Native integration and
panel/CAPL design remain open; do not claim demo completion from this CLI.
Headless software checkpoint is ready: seven example contracts, all 70 scoped
adapter/example tests, adapter all-target Clippy and the standalone synthetic
cycle/reopen pass; targeted review P2 closed with a simultaneous-fault regression.
Guide: [guarded CLI](../../hil/docs/session-v2-guarded-cli.md). Integrate/sync,
then prepare a source-bound guarded gateway build without hardware access and
request fresh role/wiring/owner/servo confirmation and exact flash/run approval.

PR #64 merged at `80f5b0a`, main synchronized with the reviewed tree. Active
software-only slice: [guarded v2 serial binding](guarded-v2-serial-binding.md),
branch `codex/guarded-v2-serial-binding` from that base. Add a separately explicit
guarded transport; RX remains RX-only. Then native setup/owner/storage binding,
followed by freshly authorized HIL. UI/panel/CAPL design remains deferred.
No serial, flash, analyser or actuator action is authorized by this handoff.
Serial implementation `4181196` passes the 615-test/210-Markdown workspace gate,
63 adapter tests and targeted review. Integrate/sync before the next branch.
Next software proof: a headless fixed guarded-cycle entrypoint using this
transport, existing owner and actual-C fixture replies. Prepare explicit
hardware flags and evidence output without performing hardware actions; then
request fresh named HIL permission before native UI migration. This early HIL
checkpoint does not replace native integration or long-running recording.

PR #63 integrated at `206c717`; do not recreate its background owner. Active
batch slice: [guarded v2 full trace](guarded-v2-full-trace.md), branch
`codex/guarded-v2-full-trace` from synchronized main. Attach optional original
whole-attempt recording independently of required command audit. Then explicit
setup/adapter and native binding. Panel/CAPL discussion deferred by the user;
no hardware action authorized. Preserve finite/interval limitations.
Implementation `026ab62` passes the 610-test format/lint/209-Markdown workspace
gate, focused contracts and targeted review after three lifecycle P2 repairs.
Inspect Git/PR integration before resuming; integrate/sync before next branch.

PR #62 merged at `20a6911`, main synchronized. Active next slice is the
[guarded v2 background owner](guarded-v2-background.md), branch
`codex/guarded-v2-background` from that base. Consume the existing audited
owner on one worker; passive views and explicitly selected bounded commands,
not a second reader or new policy. No UI/firmware/hardware action in this
slice. Next explicit adapter/setup/native composition, then fresh HIL.
Nine focused background contracts and twelve prior owner contracts pass with
real files/C-produced replies; focused clippy passes. Closure regressions
repaired stale pending state and blocked-audit unwind publication. Targeted
review PASS, no actionable P1/P2. Final `cargo xtask check` PASS at `b41a67d`:
600 Rust tests, format/lint and 208 Markdown files; log
`/tmp/cansim-guarded-v2-background-final.log`. Later receipts docs-only. No new source opener,
native/firmware/UI/hardware action or optional trace attachment. Current source
remains finite; background software does not finish the live demo.
Inspect Git/PR integration before resuming. After synchronization, continue
explicit setup/adapter and optional full-trace attachment, then native bindings
and fresh HIL, not another background owner or repeat of unchanged gates.

PR #61 is integrated at `f452343`; do not recreate the guarded owner. Active
software-only continuation: [guarded v2 ESP profile](guarded-v2-esp-profile.md),
branch `codex/guarded-v2-esp-profile` from synchronized `f452343`. Add the
separate matching gateway image/controller seam and source-bound tooling, then
background/native attachment where decisions are settled. No physical action
authorized. CAPL-style automation, panel creation/rest-bus design remain a
later discussion; do not infer a scripting language/runtime from this batch.
The profile implementation `ffcbcb0` now passes 20 C/profile/fixture tests,
tooling/static guards, targeted review (no actionable P1/P2), pinned ESP-IDF
compile-only build and `cargo xtask check` (591 tests/207 Markdown). Logs
`/tmp/cansim-guarded-v2-profile-{host,idf,final}.log`. No flash/serial/analyser
access; last deployed image remains RX-only v2. Inspect Git/PR integration;
after sync continue explicit host/background binding, not another firmware
profile or repeated completed gates. Build manifest is bound to `ffcbcb0`, not
arbitrary later HEADs; native controls are still v1.

Learning-only follow-up: [From bits to Cansim](../learning/from-bits-to-cansim.md)
connects UART/CAN basics, actual firmware/code and architecture replacement
boundaries. PR #60 integrated at `dd84edb`; documented offline commands (14
tests), 204-file Markdown/link validation and diff check pass. PR #59 integrated
at `422d2a5`. Do not recreate either component or learning document.

[PR #61](https://github.com/floewald/cansim/pull/61), branch
`codex/guarded-v2-owner` from synchronized `dd84edb`, implements
the [fixed guarded owner](guarded-v2-owner.md): exact audit ACK, intake-first
post-ACK revalidation and private sole dispatch; one Arm/target/Disarm cycle.
Twelve focused contracts pass, including real C → source → real storage
and reopen, late/canceled/expired ACKs, independent audit failure, retained
controller outcome, explicit Disarm audit gap and bounded compact evidence.
Plan/diff review PASS after a red-first Discovery/Ready mismatch repair.
Full gate PASS at implementation `7f3a387`: 591 Rust tests, format/lint and
205 Markdown files, `/tmp/cansim-guarded-v2-owner-final.log`. Subsequent docs
and test-only ACK-wait strengthening have focused twelve-test/clippy PASS;
production is unchanged. Verified head `0d450ea`; later receipts docs-only.
Inspect GitHub/Git; if merged, sync main and move to binding, not another owner
or repeat of the completed gate. No
serial, analyser, firmware/native change or hardware action. Next after this
component is explicit matching guarded deployment/adapter binding, followed
by background/native composition and separately authorized HIL.

PR #53 integrated guarded-result observation at `6a8f7da`; do not recreate it.
PR #54 integrated presentation-only H2 [control labels](control-permission-labels.md)
at `da44452`: Enable/Disable control, unchanged backend guards and callbacks;
reference frontend install/build/aggregate PASS.
PR #55 integrated [command correlation](session-v2-command-correlation.md) at
`f7136a3`: exact prepared/settled writes matched to scoped C results. Eight new
contracts plus actual owner/archive/reopen composition pass; targeted review
closed. Final gate PASS: 554 Rust tests, format/lint/198 Markdown files,
`/tmp/cansim-command-correlation-final.log`. Main synchronized; no sending API
or mandatory-audit persistence claim.

PR #56 integrated the user's approved [option A](required-command-audit-contract.md)
at `74ba47b`: compact mandatory audit companion, independent of optional full
trace. Review/docs PASS; no runtime/schema implemented by that decision.
PR #57 integrated the user's [Arm/Disarm wording](restore-arm-disarm-labels.md)
at `26e2ef7`, with permission/expiry help and unchanged callbacks/guards.
Reference frontend install/build/aggregate and 200-file Markdown/diff PASS.
PR #58 integrated [finite compact audit storage](guarded-audit-companion.md)
at `35c58c0`: immutable intent/dispatch/evidence/host decisions, exact run/intent
links and verified-prefix readback. Review closed (including sidecar P2);
572-test format/lint/201-file Markdown gate PASS. Main synchronized before the
next branch; do not recreate or rerun this completed storage checkpoint.

[PR #59](https://github.com/floewald/cansim/pull/59), branch
`codex/guarded-audit-worker` from `35c58c0`, implements the
[bounded asynchronous audit worker](guarded-audit-worker.md). Six worker and
ten correlator contracts pass; exact writer/run/index/content ACKs, wrong
worker/file/body/index near misses, delayed real storage and actual-C → real
file → historical reducer composition. Targeted review PASS, no P1/P2. Final
`cargo xtask check` PASS: 579 Rust tests, format/lint and 203 Markdown files;
log `/tmp/cansim-audit-worker-final.log`, tested implementation `8f43897`.
Later receipts are documentation-only. Inspect PR/Git integration; if merged,
sync main and continue rather than repeating these tests or implementation.
Scope remains software-only, not live
audit-before-dispatch permission. The user defers servo movement; see the new
[plain-language demo map](../learning/current-demo-map.md) before reassessing
the remaining work. UI design stays open; no hardware action authorized.

The active owner above supersedes this worker-only return point: it now
composes persisted intent, post-ACK revalidation and reserved result capacity,
preserving valid explicit Disarm on audit fault. Next is matching deployment/
adapter and background/native binding, then separately authorized HIL. No
generic transmitter, servo movement or indefinite recording is implied.

## Prior integration receipts — historical, not active branches

PR #49 generalized provider–consumer verification; PR #50 added bounded offline
RX-v2 pages. Both are merged, main synchronized at `a98ab24`. Final software
gate: 542 Rust tests/format/lint/192 Markdown PASS, targeted code review PASS.
Offline page 100–102 of the unchanged saved HIL recording retains its
465-record/61-frame clean receipt. No hardware opened.

PR #51 integrated the [demo delivery checkpoint](demo-delivery-checkpoint.md).
PR #52 integrated the accepted
[measurement-run/audit direction](../architecture/measurement-run-policy.md)
at `fa678ad`; current software-only branch `codex/session-v2-guarded-observer`
implements [explicit guarded-result observation](session-v2-guarded-observer.md).
Normal Start/Stop measurement can orchestrate deliberate scoped permission;
optional trace failure is separate from mandatory command-audit failure. The
fixed recorded-control demo requires audit; current H2 one-use wire guards and
native UI are unchanged. Policy review/docs PASS (195 Markdown files). The
observer now reuses the real RX owner/guarded admission, with no command-write
methods. Four new actual-C owner/archive/page contracts and nine prior RX owner
cases pass; targeted review PASS. Final gate PASS: 546 Rust tests, format/lint
and 196 Markdown files, log `/tmp/cansim-v2-guarded-observer-final.log`. The
Unknown-at-tail mutation check proves immediate outer fault propagation. No
hardware accessed. After integration/sync, resume the plan's pending-command/
required-audit contract before physical control, not another observer or suite.
UI/panels remain open. R2L still needs
streaming receipt/chunk/index/budget semantics. No new hardware run authorized.

Latest HIL: [finite RX-v2 recording PASS](../../hil/fixtures/session-v2-recording-2026-10-16.md),
one freshly approved five-second run at clean PR #47 `b6a93ac`, receipt branch
`codex/session-v2-recording-hil`. 61 real Classic frames (51 status/10 heartbeat),
sequences 120–180, same boot/epoch 3 and clean Stop at 181. All 465 recording
records acknowledged and independently reopened Finalized; no fault, omissions
or diagnostic truncation. Originals `hil/artifacts/session-v2-recording-Ta2LG0/`.
Serial released, ECU/analyser untouched, servo absent. No flash/reset/Arm/TX or
retry; no further physical run authorized. Long-running chunk/index/rotation
and guarded audit/native work are separate, as prioritized above.

PRs #45–#47 are integrated; main was synchronized before this evidence branch.
That historical software baseline was 535 tests; the current page-reader gate
above is 542. Details below are historical checkpoints, not instructions to
recreate, reintegrate or rerun completed slices.

## Recording-batch checkpoints — historical

Active recording batch: PRs #45/#46 merged; now
[background recording CLI](session-v2-recording-cli.md), branch
`codex/session-v2-recording-cli` from synchronized `063598c`. Route synthetic
recording and prepare opt-in finite receive recording through the shared owner.
No physical access, UI or new Goal. Six example tests/review pass; full gate
passes (535 Rust tests, format/lint, 189 Markdown files). Synthetic manual record
and independent inspect exit 0/0: 49 records, one frame, clean Stop, no fault or
omissions. Local artifacts `/tmp/cansim-v2-batch.SYl1j1/`. Integrate this exact
head and sync main; next is one finite receive/store/reopen HIL attempt only
after fresh confirmation/authorization. No reset/flash/TX/retry implied. UI
stays open; arbitrary recording intervals, guarded audit/native and indefinite
chunk/index storage remain later work. Do not recreate these software slices.

Active recording batch: PR #45 merged at `9adc2c9`; now
[recorded background RX](session-v2-recorded-owner.md), branch
`codex/session-v2-recorded-owner` from synchronized main. Attach a fresh finite
storage worker before source creation; explicit finish only after source close.
UI/hardware/guarded/indefinite work remains separate. Eleven owner contracts,
eight worker contracts and one targeted review pass; 531-test workspace gate
passes, then the strengthened open-failure barrier passes the focused suite.
Integrate this head and sync main, then expose the path through the CLI. No
hardware access or new Goal.

Verified recording batch checkpoint: bounded [storage worker](session-v2-recorder-worker.md),
branch `codex/session-v2-recorder-worker` from synchronized PR #44 `3e05f2b`.
Then attach to the existing single background RX owner in a separate PR. UI,
hardware, guarded TX and long-running storage are separate gates. Eight worker
tests and seven CLI unit tests pass; allocation finding closed. Full workspace
gate passes (format/lint/Rust/docs), including a deterministic CLI temp-path
collision repair. Integrate this exact head, sync main, then start attachment.

Verified workflow slice: [continuous delivery skill](continuous-delivery-workflow.md),
branch `codex/continuous-delivery-skill` from synchronized `8a47c61` (PR #43).
Adds an agreed-batch continuation route across sequential verified PRs, without
new hardware or integration authority. Both skill validators, links, Markdown
and seven fresh-context routing scenarios pass; the review's policy wording
finding is corrected. No runtime/HIL test or automatic skill-discovery claim.
Inspect Git for integration status. Application return point remains bounded
recorder attachment to the merged background RX owner; no active batch Goal.

Verified software slice: [V2.3b background RX](session-v2-background-rx.md), branch
`codex/session-v2-background-rx` from synchronized `d4ff00c` (PR #42 integrated
the finite incremental sink). One finite worker reuses the real v2 owner with
bounded passive receipt pages, explicit capture Stop versus resource shutdown,
and reservation retained through source close/join. Six contract tests and
focused review pass; full gate passes (517 Rust tests, format/lint/docs).
No native/UI/firmware/hardware access,
TX or recorder attachment. The user-approved CANoe/motor-bench notes are now
committed separately at `c05bb48`, not left as unrelated dirty work. Inspect Git
for integration status; next after this slice is bounded recorder attachment
to this owner without a second reader. Hardware/Bench UI remains a discussion.

[Same-boot fresh-host HIL PASS](../../hil/fixtures/session-v2-rx-2026-10-15.md#follow-up-same-boot-fresh-host-after-clean-stop),
receipt branch `codex/session-v2-warm-hil-evidence` from synchronized `224c5d5`
(PR #38). One approved five-second receive run, no reflash/intentional reset:
same boot, epoch 1 → 2, Ready floor 60, 60 frames at sequences 60–119 and clean
Stopped next 120. No fault/omissions; diagnostics 462 events/5590 bytes without
truncation. Port released; ECU untouched, servo absent. Logs:
`hil/artifacts/session-v2-warm-KpozXf/`. No further attempt authorized by this
receipt. Gateway still RX-v2, incompatible with old desktop/H2.
This proves fresh-host-after-clean-Stop, not active takeover or fault recovery.
The SDK-defaults packaging gap is addressed in the active slice above; next is
v2 lifecycle recording/storage. Active takeover, power-on timing and guarded TX need separate
HIL authorization; no blanket V2.6 completion.

Software baseline is PR #37 (`0d2d9c4`), the
[finite RX CLI/profile](session-v2-rx-cli.md); focused/full checks and the one
review's partial-Ready repair are recorded there. PR #38 added the first flash/RX
receipt, sequences 0–59, with exact image/input hashes and local originals in
`hil/artifacts/session-v2-rx-grzU38/`. No automatic fallback/restoration.
Use the [procedure](../../hil/docs/session-v2-rx-cli.md), not historical permission,
for any new attempt. Preserve unrelated backlog/bench/inventory edits. Guarded
background/native migration, v2 canonical recording and indefinite capture remain
open. Historical malformed-byte cause stays unknown.

## Earlier checkpoints — historical, not next actions

Earlier baseline: one [paired CLI warm attachment](../../hil/fixtures/warm-attach-cli-2026-10-15.md)
at `f1a5895`, unchanged operator-confirmed isolated gateway `0001`/ECU `6`, four
probes, servo absent. PulseView exited; analyser 20 s/8 MHz and host 5 s
receive-only both exit 0.
126 valid pin packets precede host request; host gets capability first, then
57 complete CAN observations without fault/gap. All retained host bytes match
pin bytes; one incomplete final host packet is explicit. Local originals and
derivation: `hil/artifacts/logic-analyser/2026-10-15/warm-attach-kgE61P/`.
No intentional reset/flash/Arm/target, no retry; serial/analyser released.
This is one clean baseline, not historical root-cause closure. The receipt and
actual producer/consumer regressions are integrated through PRs #27/#28.
Continue the versioned session contract above, not another hardware attempt
until failure.

[Behavioural dependency harness checks](boundary-lifecycle-checks.md) integrated
via PR #26 at `f1a5895`; no new framework/review/full-suite loop or runtime change.
Unrelated backlog edits preserved.

Latest agreed HIL investigation: [startup verification checklist](../../hil/docs/startup-verification-checklist.md),
prepared in `codex/startup-verification-checklist` from synchronized main
`81b61d5`. Case A is fresh host attachment to a powered gateway with no Reset;
case B is a separately selected fresh-start intervention. A has now run once
as above; B remains pending.
Pre-capture traffic is not promised retroactively; the early valid-event
warning and older framing incidents still need distinct evidence. No code,
firmware or Start/Stop policy changed. Wait for the operator and fresh physical
preflight/authorization; no reset/retry by default.
Documentation checks: separate cases, capture-boundary caveats and one-owner
preflight inspected; Markdown gate (159 files) and diff check PASS. No runtime
tests repeated for unchanged code, and no hardware acceptance claimed.

PR #23 integrated the [desktop monitor](desktop-physical-message-monitor.md)
at `02fd8dd`. Operator assessment of its receive-only table remains pending;
the user is remote. Native ownership is still finite/legacy, not S2/S4, and
there is no native-window/HIL claim. Sage styling/docking is separate work.

Verified software checkpoint: `codex/offline-recording-summary-json`, based on
synchronized main `02fd8dd`. The [read-only summary slice](offline-recording-summary-json.md)
adds `inspect physical-stream-v1 --input PATH --summary-json`: one versioned
document for remote analysis, exact decimal quantities, bounded typed concerns,
original clock provenance and explicit unknowns/non-claims. Six subprocess
regressions PASS; independent review's bitrate-type finding is fixed red-first
and closed. Saved recording `run-RVJqSa` exports 61 facts / 59 CAN frames and
retains its startup concern; no hardware was opened. Final core gate PASS at
`766c728`; documentation-only receipt checks PASS. See [PR #24](https://github.com/floewald/cansim/pull/24)
for delivery evidence; do not recreate this implementation.
Unrelated backlog edits remain untouched.
PR #24 is merged at `81b61d5`, local main synchronized before the checklist
branch. Next software topic: shared guarded-session recording still
needs its persisted audit/version and writer-failure policy decision before
S3/S4 implementation. Operator UI/ESP verification and eventual servo setup
remain separate pending steps; no automatic reconnect or control.

Latest incremental recording checkpoint (2026-10-14): one authorized five-second
receive-only run at `ce5bec2`, same operator-confirmed isolated gateway `0001` /
ECU `6`, servo absent. CLI receive and independent offline reopen both exit 0.
Local receipt, logs and private recording:
`hil/artifacts/recordings/2026-10-14/run-RVJqSa/`. Finalized 61 facts: one
`EventBeforeCapabilities` concern, one capability, 49 status / 10 heartbeat
frames; gateway sequence 70051..70110 contiguous after capability. Concern is
preserved, not a clean-startup pass or historical root-cause closure. Existing
early-valid-event ordering regression passes (one executed test). No Arm, CAN
command, deliberate reset/flash or analyser capture; serial owner absent after.
This verifies low-rate incremental save/reopen, not UI recording, indefinite
capture or complete bus retention. Offline reconnect check completed: gateway
can remain active while a fresh host still lacks correlated scope; the warning
is not malformed framing. Exact original event/older root causes remain unknown.
All 14 parser/session tests and the selected application fault-latch test pass;
later good status must not restore guarded control. No retry or speculative
repair. See the [reasoning and evidence](uart-capture-learning.md#passive-recording-and-reconnect-check--2026-10-14).
PR #21 integrated this learning/evidence branch at `84b6454`. Proposed
UI direction remains a scoped latest-message monitor, separate dockable chart,
dark controls/light workspace and calm sage accents; not implemented here.

Latest bounded host RX acceptance (2026-10-14): operator confirmed gateway
`0001`/ECU `6`, unchanged isolated wiring/shared GND and servo absent. One
authorized five-second receive-only CLI run at `796a6b6` exited 0; capability +
49 status `0x101` + 10 heartbeat `0x102` packets retained, sequence 0..59
contiguous, CRC-32C valid, diagnostic truncation None, fault None / Disarmed
shutdown. Local originals and run receipt:
`hil/artifacts/logic-analyser/2026-10-14/host-rx-QX6fEL/`. Serial owner absent
before/after. No Arm/target, reset/flash, ECU serial open or analyser capture.
Short-run forwarding into the host is now verified, not native UI/durable
recording, H2 TX-profile identity, servo motion or historical startup repair.
Any next hardware action requires its own current authority/preflight.

Newest operator evidence (2026-10-14): local
`hil/artifacts/logic-analyser/2026-10-14/can-startup-01.sr` and companion setup.
Offline analysis saved alongside as `can-startup-01.analysis.md`: 37,860,864
samples at 8 MHz = 4.732608 s, shorter than planned. Three standard `0x101`
DLC8 status frames at about 4.456/4.556/4.656 s on gateway CRX, counters 0/1/2,
ACK observed, independent CRC-15 matches. ECU CAN transmission/bus delivery
observed in this run; no host capability/intake command or forwarding proof.
Early capture-stop cause remains unknown: inspect existing PulseView terminal
messages, not a new hardware retry. No heartbeat conclusion from short window.
Installed sigrok CAN CRC validator is a TODO; do not infer CRC correctness
from absent warnings alone. No analyser/ESP access performed by offline analysis.

Active outcome: [UART capture learning note](uart-capture-learning.md), branch
`codex/uart-capture-learning` from synchronized main `2179e22`. Documentation
only: operator screenshot, offline byte comparison/code tour and unpowered
pause guidance. No new hardware action, production repair or raw fixture
promotion. See the [walkthrough](../learning/uart-capture-walkthrough.md).
Screenshot/source inspection, both offline decoder commands, seven selected
software tests, Markdown gate (154 files) and diff checks PASS. Local commit
only; no new push/merge is implied by this handoff.

Related checkpoint: operator's saved UART/CAN setup restores decoders but not
all channel mappings after rediscovery. Added a derived
[fresh-device preset](../../hil/config/pulseview/README.md) with fx2lafw D0..D7
channel identity and manual sampling/trigger checklist. Original ignored `.pvs`
unchanged. Actual native/device restoration remains pending. The reported
`LIBUSB_ERROR_NO_DEVICE` means the previous acquisition could not access its
USB device; stale connection versus physical disconnect remains unresolved.
No ESP firmware repair or new acquisition. Preserve unrelated backlog edits.
Operator screenshot disproved the first numeric-key preset: driver uses D0..D7.
Source-backed regression fails on that preset; corrected keys and instructions
supersede its earlier static PASS. Duplicate decoder rows came from additive
restore attempts. Actual corrected live restore remains unverified; do not
restore again into the duplicate-filled session or start capture yet.
Operator export `current-devices.pvs` confirms D-prefixed identities but still
default names/unassigned inputs. Corrected file parses with real Qt QSettings;
which file was applied remains unknown. Preset now uniquely named
`cansim-live-uart-can-v2.pvs` with visible `preset v2` row labels. Next is one
verified-file restore after preserving data/removing duplicate decoder rows,
not a rescan or hardware capture.
Latest operator export is now the single active
`hil/config/pulseview/current-working-uart-can.pvs`: D0..D3 enabled, correct
UART RX/TX and CAN CRX inputs, one decoder each, CAN 500000. Qt read/static
positive and numeric-key negative checks PASS. Operator manually repaired
inputs, so automatic restore remains unproved. Provisional v2 preset removed
recoverably in Git; standalone local attempts archived under ignored
`hil/artifacts/logic-analyser/superseded-configs/2026-10-14/`. Recording companion
setups and raw evidence retained. No new acquisition or firmware action.

Latest operator capture: local `hil/artifacts/logic-analyser/2026-10-11/post-reset-1Isxzl/`.
Offline decoding found RX0 16 bytes / TX0 54 bytes, each exactly matching the
successful host write / concatenated reads. Capability present, motor status
absent; host exit 1, diagnostic truncation None. This establishes one UART
exchange, not CAN acceptance or a repair of prior startup incidents. Earlier
`paired-uaAYCA` retained three requests at RX0 without TX0 response; `paired-abc`
retained five ROM outputs following five operator button presses. Originals
remain ignored/local. Next: investigate missing ECU status with fresh operator
preflight and specific authorization; do not silently reset/reflash/retry.
Recommended overnight state is unpowered with servo disconnected; actual
shutdown remains operator-confirmed, not assumed from this note.

[PR #20](https://github.com/floewald/cansim/pull/20) integrated the
[native Mac sigrok setup](sigrok-macos-build.md) at `2179e22`; main synchronized.
Previous branch `codex/sigrok-macos-build` started from `e09e7e2`. User authorized
software setup/dependency installation, not device discovery or ESP access.
Parent `../pulseview` is clean at `af021987`, equal to freshly fetched upstream
master. Native ARM64 PulseView/CLI/libraries and FX2 firmware files are built
under ignored `target/cansim/sigrok-prefix/`. Launcher fake contracts, native
offline UART/.sr round trip, no-scan version and three-second offscreen demo
startup PASS; focused review closed; tested code `bfe4255`. The
[Mac setup receipt](../../hil/docs/sigrok-macos-setup.md) has versions/commands.
Software complete and integrated; do not rebuild the completed tooling.
Subsequent captures are recorded above. No new scan, serial open, firmware
upload or actuator action is authorized by this handoff; do not start capture
merely because boards are attached. `cargo clean` removes this local tool install.

[PR #19](https://github.com/floewald/cansim/pull/19) integrated
[analyser preparation](logic-analyser-preparation.md) at `e09e7e2`; main synced.
No-scan helper/fake contracts, focused review, shell syntax/diff and Markdown
gate (150 files) PASS at code `67be3af`. Do not rebuild those foundations.

[PR #18](https://github.com/floewald/cansim/pull/18) integrated the
[startup fault tree](startup-capture-findings.md#fault-tree--what-failed-and-what-did-not)
and original-prefix tests at `4d48a8b`; local main synchronized before this
preparation branch. Do not recreate or remerge that outcome.
[PR #17](https://github.com/floewald/cansim/pull/17) integrated the original-byte
findings at `870882b`; do not recreate that capture or documentation outcome.
Completed PR #18 outcome: four-byte original-derived regression plus read-only
serial-open/UART-write inspection. Three permanent
regressions and the fixed-time retry check PASS; mutation check previously
failed as intended and restored tests pass. Adversarial review PASS after
closing its scheduling-sensitive request-count assertion (tests only).
Final `cargo xtask check` PASS at tested code `0ad6ae5` (148 Markdown files).
Software outcome complete and integrated; prepare the operator-gated
measurement through the active analyser slice above. Do not regenerate
these tests or inspection. See the selected plan's closure receipt for evidence.
No production repair/settings/firmware or new hardware action. Approved tiny
prefix is retained; full originals/replay remain local under
`target/cansim/h2-startup-2026-10-10-rx-02*`. The failed clean HIL acceptance and
unknown byte origin remain open, despite later valid capability/CAN traffic.
Pinned macOS opener's temporary settings transition is a candidate, not proof.
Next physical evidence needs operator probe/tool preflight and fresh permission
for [paired UART capture](../../hil/docs/startup-uart-measurement.md). Keep the
servo disconnected/unpowered for that investigation; no reset/retry until green
or suppression of evidence to regain authority. Startup-policy decisions,
demonstrated repair and fresh HIL acceptance precede powered servo control.

[PR #16](https://github.com/floewald/cansim/pull/16) integrated
[bounded diagnostics](bounded-serial-diagnostics.md) at `4ed9432`; main synced.
All 46 serial/duplex/capture/bench checks, review and `cargo xtask check`
(145 Markdown files) PASS at code `ab8805a`; later receipts were Markdown only.
Do not recreate or remerge that software.

[PR #15](https://github.com/floewald/cansim/pull/15) is integrated at `fd7eec0`;
its [synthetic attachment tests](startup-attachment-regressions.md) sweep every
generated packet offset with 1/7/256-byte reads, retaining exact valid tails and
fault-latched Arm refusal. Review/serial gates/docs passed at code `daf4338`;
later receipts were Markdown only. Do not recreate or remerge these tests.
The [harness update](startup-evidence-readiness.md) is integrated in
[PR #14](https://github.com/floewald/cansim/pull/14) at `90db477`; 143 Markdown
files and diff/self-check passed. Do not recreate or remerge it.

[PR #13](https://github.com/floewald/cansim/pull/13) is merged at `f7a968e`;
the [ESP duplex binding](esp-h2-duplex-binding.md) is not awaiting integration.
Five encoded-stream tests, four entrypoint guards, review closure and the core
gate passed at tested code `5ea3d2a`; later receipts were Markdown only.

The subsequent early background HIL check received status/heartbeat but exited
1 with startup malformed COBS and four pre-capability facts. Clean receive
acceptance failed; no Arm/target, flash or deliberate reset was attempted.
Local evidence: `target/cansim/h2-duplex-2026-10-10-rx-01.md` and adjacent log.
Rejected original ingress bytes/write boundaries remain unavailable; root cause
is unknown. Existing damaged-envelope/tail and worker-lockout tests passed,
not a reproduction of those missing bytes. No repeat until preferred success.

Original-byte findings above supersede the missing-evidence return point for
this new attempt, not the earlier uncaptured incident. TX requires exact H2
firmware profile verification; last
recorded restoration used the receive-only gateway profile. Historical bench
assignments are not fresh physical-action authorization.
Then return to S3 shared recording, S4 native migration, L1 long storage/L2 soak.
No native UI, persistent audit, indefinite recording or generic TX is implied.

Previous outcome: [background duplex component](background-duplex-owner.md),
[PR #12](https://github.com/floewald/cansim/pull/12), merged at `2ae11b7`.
Core gate (140 Markdown files), desktop 39 and review closure passed;
tested code `486fc04`. Do not rebuild the worker, S1 feed or S2a reservations.
Native H1/H2/recorder remain conservatively exclusive; recording limits apply.

- [PR #9](https://github.com/floewald/cansim/pull/9) integrated S1 and the
  shared-session plan at `7c30894`.
- [PR #10](https://github.com/floewald/cansim/pull/10) integrated S2a connection
  ownership at `2d0ee65`, tested code `f68d0c9` with docs receipt `4d310bb`.
  Registry, conservative native wrapper, stress/rotation direction are done;
  trusted identity resolution and native multi-adapter maps are not.
- [PR #11](https://github.com/floewald/cansim/pull/11) integrated S2b incremental
  H2 state at `d641f507`, tested code `37ed5b2` with Markdown receipts;
  core gate, desktop 39, H2 18 and private counter checks passed.
- [PR #1](https://github.com/floewald/cansim/pull/1) merged all accumulated work
  into `main` at `bbc80c5`; local `main` was synchronized. See the
  [integration verification](main-integration-2026-10-09.md).
- [PR #2](https://github.com/floewald/cansim/pull/2) merged the Git workflow into
  `main` at `9f5f4a0`; local main was synchronized. The
  [procedure](../engineering/git-workflow.md) owns future integration rules.
- [PR #3](https://github.com/floewald/cansim/pull/3) merged native fake-source
  recording controls into main at `3db7d40`; local main was synchronized with
  identical tested product content. See the
  [native controls plan](native-finite-recording-controls.md).
- [PR #4](https://github.com/floewald/cansim/pull/4) merged the
  [DevOps gates](devops-local-gates.md) at `7dda88e`; local main synchronized
  with identical tested content. Actions remain disabled; local gates work.
- [PR #5](https://github.com/floewald/cansim/pull/5) merged the
  [ordered H2 batch repair](h2-read-batch-evidence.md) at `ed79fd1`; local main
  synchronized with identical tested content. No hardware proof is implied.
- [PR #6](https://github.com/floewald/cansim/pull/6) merged the
  [source-failure boundary](recording-source-failure.md) at `0ed1608`;
  local main synchronized with the verified tree. No new hardware proof.
- [PR #7](https://github.com/floewald/cansim/pull/7) merged the
  [background owner](background-recording-owner.md) at `a1213d3`; synchronized
  main is the base for the current native binding. Do not rebuild that owner.
- Latest delivery: `codex/native-h1-recording-binding` from `a1213d3`,
  [PR #8](https://github.com/floewald/cansim/pull/8), tested code `6c41701`.
  [native H1 binding plan](native-h1-recording-binding.md). Receive-only adapter
  source, native background commands and shared H1/H2/recorder gateway lease.
  No frontend controls, shared live-history view or new hardware acceptance.
  Resume: `cargo test --locked -p cansim-desktop --offline h1_recordings`.
  Software complete: adapter 10 checks, desktop 39 checks, core/desktop gates
  and targeted review closure PASS. PR #8 is merged at `10de8b3`; local main
  synchronized before this planning branch. The shared-session return point
  above supersedes frontend-only controls; do not rebuild this
  binding, feed recording from UI polling or open a second reader for its chart.
  Actual OS thread-creation failure is state-modeled, not injected.
  Verified, agreed-scope merges now have the user's standing approval under the
  [Git procedure](../engineering/git-workflow.md); unresolved decisions wait.
  Product versions remain deferred.

## Product return point — R2/M2/H2d

Implemented foundations and native fake-source controls:

- [Finite Stop/health](finite-recording-controls.md),
  [persistent storage Settings](recording-storage-settings.md) and
  [finite recording workspace](finite-recording-workspace.md): owned handles,
  bound destinations, explicit finalization and immutable prefix/reopen.
- Shared chart [time](chart-time-navigation.md),
  [pointer](chart-pointer-navigation.md) and
  [stacked readability](chart-stacked-readability.md) checkpoints; completed
  [virtual latest-message table](latest-message-monitor.md).

Native worker ownership and fake-source UI Start/manual Advance/Stop/Finalize/
health/reopen are implemented using the setting bound at Start. Follow the
shared-session plan above before frontend-only recording work. Native-window
and separately authorized live ESP acceptance remain required;
**R2L/M2a long-running capture** is an explicit follow-on, not a finite-cap bump.
Persistent catalog/import and physical latest-message freshness need separate
contracts. Do not reimplement the completed recorder layers.

Start from the [backlog triage](../backlog.md#next-slice-triage--2026-10-09) and
[milestone roadmap](mvp-milestone-roadmap.md). Next focused application check:
`cargo test -p cansim-desktop --offline finite_recordings`.

## Historical hardware checkpoint

On 2026-10-10, the operator confirmed unchanged gateway `0001` / ECU `6`,
onboard termination and isolated wiring. A five-second receive-only CLI run at
`a1213d3` saved/reopened 60 Classic frames plus one capability at 500 kbit/s,
with zero reported diagnostic concerns. Full recording/run metadata remain
local under ignored `target/cansim/esp-stream-2026-10-10-baseline-01*`. This
proves the existing CLI path, not the new native/background binding, and is not
permission for a new hardware action.

Last hardware-evidence commit: `d8fa784`. The
[bounded fault bench](hil-fault-bench.md) passed two selected scenarios and
retained an original-byte regression. Both boards were restored to normal
receive-only/servo-disabled profiles; servo was absent. This is historical
evidence, not current wiring/role or physical-action permission.

## Still open / not implied

- H3b: original startup prefix now has permanent replay regressions;
  byte origin/historical missing-first-reply cause and repair remain open.
- H2: mixed-valid/error read-batch evidence loss is repaired in software in PR #5.
  Native/HIL fault acceptance and durable error export
  remain unproved; the H1 fault-bench acceptance does not establish them.
- Native UI/HIL walkthrough, generic physical TX, servo motion, LIN and other
  adapters/protocols remain separate work. Recheck actuator and bench state
  before any new physical action.
- Chart toolbar/ribbon redesign, layered value axes and native gesture/load
  acceptance remain separate; do not infer these from component/browser checks.
