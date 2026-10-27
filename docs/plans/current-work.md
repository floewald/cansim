# Current work — resumption pointer

Updated: 2026-10-27. Inspect Git before acting. This is not hardware permission.

## Active R4 override — 2026-10-27

### R4b — same-open receive harness, healthy HIL path verified

**Subsequent authorized HIL check PASS:** One2s receive-only harness invocation
on unchanged gateway0001/ECU6/servo OFF exits0:26frames,confirmedStop,272records,
zero reported fault/omissions; raw266events/2594bytes,no truncation. Healthy
completion correctly sends NO fault query. Exactly Discover/Start/Stop writes,
same R4 boot,device duration2.059016s. Independent offline archive reopen:
Finalized272records,sourceStopped. Local receipt:
`hil/artifacts/rust-r4b-receive-20261027-PV41yH/run.md`.
Port released,both boards powered,servo OFF,analyser absent,app/server closed.
No retries,reset/reflash,ECU access,control or wiring change. Hardware fault-path
retrieval and original native reproducer remain UNPROVEN. No further run is
authorized by this receipt; do not repeat clean trials as root-cause closure.

User approves host diagnostic tooling after a healthy post-neutral query; the
historical reproducer is still UNKNOWN. Existing experiment branch, no hardware
opening/flash/reset/control/wiring change. Implemented experimental
`same-open-diagnostics`: one receive-only Start/Stop attempt; on failure, one
fault query on the SAME owned port before drop/reservation release. Preserve
original failure independently of diagnostic/export results; uncertain I/O
inhibits querying. Default native/C/MCP paths unchanged; no new firmware image.
See [R4b scope/evidence](rust-gateway-experiment.md#r4b--same-open-receive-diagnostic-harness-authorized-offline).
Acceptance PASS:46 standalone all-target tests,2 focused application ownership/
retry/unwind tests,strict standalone lint/format,and full root gate692 tests
plus264 Markdown checks. One targeted review closes reservation/retry risks
and a red-first overall-export-status regression. Logs `/tmp/cansim-r4b-*.log`.
No native UI/MCP integration,HIL retrieval or confirmed reproducer. Next is one
separately authorized bounded receive-only harness trial, not more neutral or
movement tests. No firmware rebuild/flash needed. Leave servo supply OFF and
analyser disconnected; if UART proves unusable, consider scoped instrumentation.

### R4 deployed — healthy diagnostic query and command path verified

**Latest check:** After the successful neutral cycle, user approves one
read-only query with unchanged HIL/servo OFF. Query3864431832 exits0, same
boot6799747377836211139/configuration1/epoch2, first_fault=null.7 I/O events/
59bytes, no truncation; offline decode exactly matches saved JSON. No Start,
Arm/target, reset/reflash/retry, ECU access or wiring/analyser change. Ports
released, both ESPs powered, servo OFF, app/server closed. Local receipt:
`hil/artifacts/rust-r4-post-neutral-query-20261027-hEZ9Q7/run.md`.
Historical intermittent failure remains unreproduced/unresolved. Proposed next
scope: host same-owner fault retrieval on Failed/Start/runtime failure before
closing serial, tested offline; not yet implemented or authorized by this note.
No further physical run is authorized by this receipt.

**Latest authority/result:** User subsequently authorizes exact gateway0001
flash and, separately, one read-only query with servo OFF. Both PASS. Three
written hashes verified; expected MAC08:3a:f2:b5:81:68. Installed R4 source9d2d7f6,
app4521d274. Query4276211264 reports boot6799747377836211139/configuration1/
epoch0/first_fault=null.7 original I/O events/59bytes,no truncation; independent
offline decode matches saved JSON exactly. Local originals:
`hil/artifacts/rust-r4-flash-20261027-jprxdc/`. No capture Start, Arm/CAN target,
retry, ECU access or wiring/analyser change. Both ESPs stay connected, servo
OFF, ports released, app/server closed. Next requires a separately authorized
bounded receive capture; do not infer control/movement or root-cause closure.
This is healthy diagnostic retrieval only, not on-device fault-path acceptance.
Earlier offline-only/build paragraphs below are historical, not current limits.

**Subsequent receive acceptance:** Fresh unchanged-HIL/servo-OFF confirmation
and Mac unlock permit one native capture. PASS:146 CAN frames,confirmedStop,
zero reported fault/omissions,zero command cycles; audit/traffic finalized.
Saved native reader reopens1166 verified records with originalStopped summary.
Nominal5s wait plus UI overhead gave12.132894s capture on gateway software time;
do not call it exact5s. Same boot as diagnostic query. Original native directory
guarded-v2-972d78e39d9b536cfd678bceff66df43; detailed local receipt:
`hil/artifacts/rust-r4-flash-20261027-jprxdc/receive-acceptance.md`.
App/server closed,ports released,both ESPs connected,servo OFF. No reset/reflash,
Arm/target or ECU access. Next physical action needs a bounded agreement;
servo/control/fault-path/soak and incident closure remain unproven.

**Subsequent single neutral command-path acceptance:** User approves one cycle
with servo external supply OFF. Native Start→Arm10→neutral500/ControllerSuccess11
→confirmedDisarm12→confirmedStop PASS. Received fixture target/position reaches
500 (not measured shaft/PWM). Same R4 boot; no reset/reflash/retry or ECU access.
237 frames,1857 verified saved records,zero reported fault/omissions; audit and
traffic finalized and native saved-reader reopen PASS. Original serial prefix
1818events/21737bytes,truncationNone; source-defined offline envelope/CRC32C
checks verify exactly one Discover/Start/Arm/target/Disarm/Stop sequence.
Detailed ignored receipt: `hil/artifacts/rust-r4-flash-20261027-jprxdc/neutral-acceptance.md`.
App/server closed,ports released,both ESPs connected,servo OFF. Keep supply OFF:
Disarm/Stop does not disable ECU PWM. Powered movement/PWM,first-fault-path,
soak and historical cause remain open; next physical step needs fresh agreement.

After R3 acceptance, user reconnects ECU6 and authorizes powered reduced range.
The sole opening instead receives same-boot/epoch1 Failed before Arm: no target
sent. Operator confirms servo supply OFF; both ESPs remain connected, app/server
closed and ports released. No reset/retry. Original failure diagnostics stay in
native directory guarded-v2-ea8684e2dae209db8e0c87c45d32a29b; details in main's
ignored target/cansim/servo-deployment-preparation-20261027.md. Exact trigger is
unknown: the old DiscoveryReport has no cause payload. Not proof of watchdog.

User authorizes R4 first-fault implementation/OFFLINE tests, no serial opening,
flash/reset or HIL change. Existing experiment branch, no unrelated main edits.
See the [R4 scope](rust-gateway-experiment.md#r4--first-fault-usb-diagnostics-offline-authorization2026-10-27)
and [wire/output contract](../architecture/gateway-first-fault-v2.md). New pure
codec, immutable platform snapshot, passive guarded query and explicit CLI/raw/
JSON reader are implemented.39 experimental tests and690 root-gate tests,
strict lint/format,3 packaging contracts and264 Markdown checks PASS.
One targeted review's non-write-lane and clock-provenance findings had failing
regressions then repairs; closure PASS. Source9d2d7f6 clean guarded build PASS:
`hil/artifacts/rust-r4-20261027-f0AiSx/guarded-image/`, app4521d274/422576bytes.
72 source hashes/3 images/ELF/config independently match; source_bound=true,
hardware_authorized=false. No serial/hardware action or push/merge. Software
slice is complete; next is explicit gateway-only flash permission and one
read-only query with servo OFF, not movement. Flash loses the old RAM fault.
Native/MCP auto-query and default C support are explicit gaps. Installed board
was R3 at that software checkpoint; the approved R4 deployment is recorded above.

### Prior R3 checkpoint

The [R3 repair/acceptance](rust-gateway-experiment.md#r3--delayed-disarm-revocation-repair-2026-10-27)
is complete in this existing Rust experiment branch. Main remains separately
at96e1ac5 with user HIL edits unchanged. Earlier powered neutral produced
motion/quiet settling; expired Disarm prompted red-first reducer/actual-host
regressions, bounded repair and one targeted capacity-finding closure PASS.
29 package tests, strict lint/format,3 packaging contracts and263 Markdown
checks PASS. Source buildd2ec915/app07a75eb2 was explicitly flashed once to
gateway0001,3 written hashes verified. Bundle:
`hil/artifacts/rust-r3-20261027-tQIBQy/guarded-image/`; later receipt commits do
not replace its build identity. No push/merge.

Separately authorized gateway-only/current-main native check PASSes: Arm then
Disarm55.817456s later (30s lease), confirmed Disarm and Arm available on the
same connection, no target/controller enqueue. Normal Stop/join, audit/trace
finalization and independent native reopen PASS:43 records,frames0,omissions0/0,
no first fault. Local receipt:
`hil/artifacts/rust-r3-expired-disarm-20261027-gVzIQe/run.md`.

Owned app/server closed, port released; gateway stays powered on R3, ECU6
unplugged, servo OFF, wiring/analyser unchanged. Next gate: user HIL change
to reconnect ECU and prepare a freshly authorized bounded400/600 servo test.
Do not repeat the completed no-target check. Powered repeated cycles, default
C expiry behavior, incident86 and startup/PWM latch causes remain open;
Disarm is never actuator-stop proof.

## Historical R1/R2 checkpoint — superseded by R3 above

User approves a separate Rust-on-ESP-IDF receive-only gateway experiment,
then a later guarded-TX replacement. See the
[bounded experiment plan](rust-gateway-experiment.md). Branch
`codex/rust-gateway-experiment` is an independent worktree from synchronized
main`0ef2118`, not stacked on the unmerged servo-demo branch`e879147`.
That original worktree and its HIL/PulseView edits remain untouched. R1 software
and clean source-bound safe/RX bundles passed at`1615a70`. On fresh operator
confirmation one Rust RX flash and one20s opening pass:240 frames, confirmed
Stopped, no reported fault/omissions,1718 original I/O events/21430 bytes with
no truncation. Local originals:`hil/artifacts/rust-rx-first-20261026-bpB9Zy/`.
Gateway0001 is left on Rust RX; ECU6 untouched, servo disconnected, analyser
removed, scope off, serial ports released. No TX, restoration, push or merge.
This behavior-only result does not close incident#86 or establish reset/EN
timing. R2 is now software/HIL verified at`c8f849a`:24 native tests, strict
lint/format, actual audited-host composition,3 packaging tests, clean three-
profile bundles and targeted review closure. One authorized guarded flash,
5s RX (60 frames) and one audited500-tick cycle all pass first attempt.
ControllerSuccess, Disarm and clean Stop;3 CAN frames,74 source records;
audit11/11 and trace74/74 finalize and independently reopen. No reported
fault/omissions. Local originals:`hil/artifacts/rust-guarded-first-20261026-fuKajn/`.
Gateway0001 now has Rust guarded app`e03f5bd5`; ECU6 unchanged, servo disconnected,
analyser removed, scope off, ports released. No extra resets/control retries,
actuator power, ECU access or restoration. No more hardware work scheduled.
Incident#86 remains open; this is not soak/motion/native-UI/reset-timing proof.
Next: discuss integration and a separately bounded longer comparison/servo-demo
acceptance. Push/merge and any new physical run need their own authorization.
Older records below remain historical, not live readiness.

## Latest HIL observation — preserve before more work

20October native attempts, preserved locally: `guarded-v2-9f8fde479ee8bfa220833df6d7944241`
has three Discover writes and a received `TG1WDT_SYS_RESET` boot banner, with no
valid reply; its20kHz analyser screenshot is unsuitable for UART/CAN decoding.
`guarded-v2-6274c0a372e116431a9f0b6af041520e` instead contains DiscoveryReport,
Ready by114ms and360 checksum-valid Evidence envelopes in its first30seconds.
Byte diagnostics then truncate at their time bound; resource destruction returns
around60seconds on the separate lifecycle clock. No reset banner in the retained
prefix. Host admission/Stop and the user's reported timeout are not yet correlated;
do not call either a resolved cause or confirmed clean demo. Both report native
build`3d22f07`. Operator provided an8MHz overview for the presentation and reports
saving the new waveform; pending inspect/correlate that file and current Tauri
status, without another reconnect/reset. Earlier evidence remains below.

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

[PR#96](https://github.com/floewald/cansim/pull/96) and
[PR#97](https://github.com/floewald/cansim/pull/97) are integrated; main was
synchronized at`e4eb3e7`. Do not repeat their gates or implementation.
User approved a usable RX path instead of another standalone foundation.
Delivered branch `codex/growing-rx-recording`, base`e4eb3e7`:
[growing RX plan](growing-rx-recording.md). Actual owner → bounded worker →
linked disk → reopen passes beyond9000 records with two display records, actual
source summary and producer commitment, no whole-history Vec. New virtual
[CLI usage](../user-guide/growing-rx-recording.md) records/reopens successfully.
Source faults, optional size limits and storage failure remain separate.
One targeted review PASS after a red-first guarded-mode refusal repair.
Final core report PASS at runtime`849263b`:675 tests, format/lint and254 Markdown
files, unchanged clean samples. [PR#98](https://github.com/floewald/cansim/pull/98)
is integrated at`782dc0d`; main synchronized. Do not repeat its unchanged gate.
No hardware, firmware or control action.

User clarification2026-10-20: **one user-facing recording workflow**, not separate
receive-only/control recording modes. See the
[native integration checkpoints](long-running-recording-foundation.md#native-integration-clarification--2026-10-20).
Delivered application slice: [guarded growing recording](guarded-growing-recording.md),
branch `codex/guarded-growing-recording`, base`6e2a020`. Existing `start_recorded`
supports growing optional traffic with settled-batch draining, bounded required
audit and unchanged control policy. [PR#100](https://github.com/floewald/cansim/pull/100):
core PASS at`20d59c5` (679 tests, format/lint,255 Markdown), clean unchanged
samples; one targeted review PASS. One preexisting RX blocked-writer test race
was repaired with an explicit publication barrier, not a runtime policy change.
Verify integration/main synchronization in Git before repeating a checkpoint.
Active slice: [native growing recording](native-growing-recording.md), branch
`codex/native-growing-recording`, base`a8a1ec9`. Settings-bound growing optional
traffic and owned inspection implemented; focused composition passes saved
policy/linked growth/total limit beyond8192 records while capture/audit remain
independent. Exact gates/review/integration status belongs in that plan; inspect
Git before repeating checkpoints. [PR#101](https://github.com/floewald/cansim/pull/101):
core680/native87/full frontend/256 Markdown PASS at`1d84328`, clean unchanged
samples, targeted review PASS. Verify integration/main sync before new work.
Verified slice: [bounded unrecorded monitoring](bounded-unrecorded-monitor.md),
branch `codex/bounded-unrecorded-monitor`, base`bdcfdc7`. Native recording-off
Connect now selects settled-batch draining and bounded display, not a hidden
whole journal; legacy finite APIs/CLI receipts remain intact. Focused native
old-cap regression and application growth/control/fault/capacity checks pass.
[PR#102](https://github.com/floewald/cansim/pull/102): core683/native88/257 Markdown
and targeted review PASS at runtime`415bfa9`, clean unchanged samples; exact
receipts are in the plan. PR#102 is integrated at`ace4ef3`; main was synchronized.
Verified slice: [recording load probe](recording-load-probe.md), branch
`codex/recording-load-probe`. Measure independent input/storage failure and the
current full-prefix scanner before changing its verification/index contract.
PR#103:7 affected tests, workspace strict lint, format and259 Markdown checks
PASS at`ed1edda`; targeted review P2 fixed/red-first overflow report regression
PASS. No production API/schema/UI/native changes; whole-core/native/frontend
profiles not selected, not newly claimed. Local release run saves/reopens
5000 frames/10009 records with bounded display; unpaced/slow writers truthfully
fail optional recording while source Stop succeeds. Exact measurements/gates
are in the plan. Verify integration/main sync before new work. Next useful
acceptance gate needs an operator-assisted bounded record/reopen demo; indexed
ranges, higher-rate durability batching and HIL/soak stay open. UI after demo.
PR#103 is integrated at`3d22f07`; main was synchronized. Remote preparation:
[CAN demo presenter pack](can-demo-presenter-pack.md) supplies an editable deck
source/speaker notes and [live checklist](../user-guide/live-can-demo.md).
Code/probe/evidence review PASS; deck visually inspected. Documentation only,
no new hardware acceptance. PR#104 integrated at`79c239a`. The follow-up
`codex/demo-can-overview` adds the supplied20October activity screenshot to a
separate9-slide local deck. Single-frame close-up remains pending. At home:
freshly confirm the bench, then one
separately agreed receive/record/analyser rehearsal. No Arm/reset/flash implicit.
The user is
remote: software/headless work only, native visual/HIL checks pending.
First-fault diagnostics, panels/rest-bus, servo and walkthrough remain separate.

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
