# Rust gateway comparison experiment

Status: R1 RX and R2 first guarded hardware cycle pass,2026-10-26.

## Outcome and branch

User approves a receive-only Rust gateway first, followed by a separately
verified guarded-TX replacement. Use Rust on ESP-IDF to retain the SDK/driver
family; this is not a bare-metal rewrite or a claimed historical fault repair.
Independent branch `codex/rust-gateway-experiment` starts at synchronized
main/origin/main`0ef21183d4d703a6303cee6f09d11f81247bc437` in a separate worktree.
The unmerged servo branch`e879147` and its user edits remain untouched. No
cherry-pick of experimental diagnostics, push or merge is authorized.

## Scientific limit

Safe Rust prevents data races and many memory errors, not general timing
races, deadlocks, starvation, protocol mistakes, unsafe/FFI defects or driver
bugs. ESP-IDF/FreeRTOS remain C. A shared symptom narrows hypotheses but cannot
rule firmware out; a clean Rust run cannot prove the old C fault fixed.
The EN transient and task-progress interruption are separate observations.
No assumed watchdog reset, EN threshold crossing or hardware root cause.

## R1 — receive-only tracer

- Separate standalone Cargo package under`hil/firmware/rust-gateway`; no normal
  workspace/toolchain/default-profile change. Reuse the existing pure Rust
  packet/session/evidence codecs, not C runtime calls or a copied wire grammar.
  A single Rust owner implements capture lifecycle and bounded output ordering.
- Default host tests need no SDK. ESP binaries require an explicit feature;
  physical RX additionally requires a separate explicit feature. No application
  CAN transmission path, Arm, motor target or generic sender in R1. Normal CAN
  mode may ACK frames; RX-only never means electrically silent.
- UART0 GPIO1/3,115200/8N1,1024-byte RX ring, no application/bootloader logs.
  TWAI GPIO21/22,Classic500000, RX16, TX queue0; derive pins from the saved
  observed board file, not a new physical verification. Reject source faults,
  queue/sequence/epoch exhaustion and uncertain writes without recovery/retry.
- Exactly one loop owns UART, state, CAN receive and output. Bound UART work256
  bytes/pass, CAN32/pass and output6/pass. GPIO26 starts LOW and makes at most
  one edge after a completed loop when100ms elapsed, not on a timer/ISR and
  never catch-up edges. It is only a task witness, not full health/reset proof.
- Ready activates only after full local write. Old admitted evidence precedes
  Ready/Stopped. Exact retries retain immutable boundaries; stale/conflicting
  identities refuse before mutation. Partial write permanently fails output.
  Retention is four ordinary packets plus one reserved transition; no hidden
  unbounded queue. Malformed/unsupported requests never enable CAN TX.
- Keep the existing SDK revision`b774170ff46c393eeb5e495ea37936038d3f4f4f`
  (v5.5.5) where bindings support it. Stop/report incompatibility instead of
  silently choosing another SDK. Pin Rust/HAL/dependencies and retain lockfile.
  Compiler/build artifacts remain ignored/project-local; no shell-profile,
  global toolchain default, watchdog, security/eFuse or ECU changes.

## Evidence / decision gates

| Boundary / claim | Smallest evidence and near miss | Still unproven |
| --- | --- | --- |
| Rust runtime → real host | Existing C-produced golden framing/control bytes and actual Rust firmware output consumed by the real RX host owner; wrong boot/nonce, duplicate/conflicting Start/Stop, fragmentation and active replacement | UART/USB timing, source completeness |
| Runtime → output boundary | Partial write/overflow/source fault/exhaustion tests; activation only after full write, old prefix before new boundaries, no TX method | Driver/interrupt/controller behavior |
| Platform → image | Compile safe and physical-RX separately, pin SDK/compiler/config/source and hash every flash image; no flasher in initial tooling | Deployment or bootability on this board |
| GPIO26 witness | Supplied-clock unit tests for100ms gate, one edge after delay, backward clock/error disables, no catch-up | Electrical probe stability or whole-system health |

Use TDD for runtime/witness, then one targeted adversarial review of lifecycle
fences, boundedness and absence of R1 TX before final focused gates. No desktop
or normal-workspace behavior changes; their whole suites are not repeated for
this isolated experimental package. Run local Cargo tests/lint/format, image
build and docs/diff checks. Raw bench data stays local under the corpus policy.

## Physical comparison — pending, not permission

Before any flash/open, ask for fresh gateway0001/ECU6 identity/port, isolated
500k wiring/shared ground/termination, servo absent/unpowered, actual probe map,
power state and serial ownership. The latest historical setup removed all
analyser leads and had a scope onGPIO26; do not infer reattachment or readiness.
Use the same receive-only host opening/capture for C and Rust, with original
host bytes and analyser capture around it. One bounded trial per approved image;
stop/preserve the first fault, no retries to green. Record SDK/config/pacing and
instrumentation differences: this is not a pure language-only A/B experiment.
Flash/reset can trigger the scope and need their own boundaries. Restoration
is explicit, consumes exact saved images and needs approval; never rebuild them.

Read-only inspection confirms both C image sets have all three image hashes
matching their manifests in the original worktree's local evidence:

- Normal guarded-v2: source`0ef2118`, app`63f8d9c8`, under
  `target/cansim/main-gateway-restore-20261024-ok1Xjj/image/`.
- Last historical task-witness diagnostic: source`ce68040`, app`42d26756`, under
  `target/cansim/task-witness-redeploy-20261025-mo05swu1/B/`.

These files are available restoration inputs, not proof of current device state
or a newly tested restoration. The new worktree does not copy/overwrite them.

## R2 — guarded sending

After R1 software and separately authorized receive HIL, implement the existing
full-scope Start/Arm/grant/expiry/one-target/Disarm/Stop contract, final enqueue
checks, single-shot controller outcomes and truthful Unknown quarantine. Reuse
the existing host mandatory audit; no generic CAN sender or relaxed guards.
Actual producer/consumer tests and controller-admission near misses precede
any physical TX. HIL transmission requires its own fresh explicit approval;
servo output remains disconnected. R2 is a distinct profile, never part of
R1's RX image or an inferred TX capability from discovery.

### R2 execution scope — authorized after R1,2026-10-26

User now authorizes implementation, reviewed source-bound flash and unattended
verification with the HIL unchanged. Keep the same branch/outcome; no push/merge
or ECU changes. No retry-until-green: stop/preserve an unexpected physical fault.
Use one explicit `physical-guarded` profile, mutually exclusive with RX, while
safe/RX remain no-application-TX. Software state and fixed output stay Rust;
ESP-IDF remains the pinned driver underneath. No arbitrary-frame sender.

Reuse RX transition/outbox ownership, with real staged-transition preflight,
one pending intent, one controller identity and at most one failed-Discover
slot. Add30s scoped counter/epoch grants, one-use intent, final fresh-time expiry,
old-intent cancellation before Ready/Stopped, and Unknown that never retires
controller work. Source failure alone may report Failed through the sole UART
owner; partial ordinary/diagnostic writes cannot reopen output. Preserve the
between-edge witness guard and retain explicit first-error/alert diagnostics.

Deep-lane software acceptance: red-first policy/fence/clock/capacity/unknown
near misses, actual guarded host/admission composition, single-shot controller
binding and old-alert draining before dispatch, then one targeted adversarial
review and focused native/cross-build/image/docs gates. Build receipts bind
TX-enabled profile separately; no profile substitution or relaxed audit.

Authorized hardware sequence after software acceptance: validate exact guarded
bundle, role/port/ownership and unchanged isolated500k bench with servo absent;
one gateway-only flash, one bounded receive check, then one existing audited
500-tick fixed cycle if healthy. ECU6 untouched, analyser removed, scope off.
No motor-motion/EN/reset-timing claim; retain original bounded host evidence,
required audit and Stop disposition. No extra reset/reflash/open after a fault.
Restoration needs explicit agreement; leave/report the actual installed image.

## Current checkpoint

R1 runtime and build-only tooling are implemented. Red-first regressions cover
session/output boundaries, event-horizon exhaustion, exact SDK idle mapping,
Classic frame validation and witness timing. Native checks pass: one runtime
unit test, nine runtime integration tests and one actual-host composition test;
strict native Clippy/format, two Python packaging tests and fifteen xtask tests.
The targeted adversarial review found a between-edge backward-clock witness
defect; its failing regression and separate last-sample guard repair it.

Both safe and explicit RX profiles compile for ESP32. The development RX
bundle uses the actual final Rust ELF, matching bootloader/partition/config,
valid esptool image checksums and no linked application TWAI transmit function.
Generated watchdog/CPU settings match saved C; task stack and loop/HAL behavior
remain explicit comparison differences. Linker output includes ldproxy's
informational stderr warning; no warning-free cross-build claim is made.

Clean source-bound safe/RX bundles now pass at`1615a70`, including final Rust
app partition fit and image-format validation. Their manifests bind source and
all images. The RX app SHA256 begins`f2e9b76f`; saved C inputs remain unchanged.

Fresh operator confirmation permits one gateway0001 flash and one20s RX
opening with ECU6 unchanged, isolated500k/shared ground, servo disconnected,
analyser removed and scope off. Both exit0:240 frames, confirmed Stopped,
no host-reported fault or omitted records/bytes. Original I/O retains1718
events/21430 bytes, truncation=None, export finished. Local raw artifacts stay
ignored at`hil/artifacts/rust-rx-first-20261026-bpB9Zy/`; no raw bench bytes
are promoted. Ports released; gateway left on the exact Rust RX image.
This single behavior-only run does not reproduce the old silence, establish
EN/reset timing, validate GPIO26 liveness or prove the intermittent fault fixed.
No ECU opening/flash, Arm, application CAN TX, retry or restoration occurred.
R2 software is now eligible; new physical actions need their own preflight.
R2 and incident root cause remain open.
The servo-demo worktree and saved C restoration inputs are preserved separately.

R2 software now implements Rust-owned grants/controller fences and source-only
Failed diagnostics through the shared RX reducer/outbox.24 native tests cover
the actual audited host/storage with the real Rust peer, semantic malformed
requests, final expiry, cancellation/floors, one-use and wrong completion IDs,
Unknown, first-fault and partial/SDK write errors. Three packaging tests check
profile-symbol/config/layout refusal; strict native Clippy/format pass.
The guarded ESP32 development image compiles and fits the partition. One
targeted review found an SDK-error diagnostic retry; its red-first regression,
permanent lane-close fix and the same reviewer's closure pass are complete.

Reviewed R2 source`c8f849a` has clean source-bound safe/RX/guarded bundles;
all actual final Rust images fit and pass offline format checks. Only guarded
links TWAI transmit. Guarded app SHA256 begins`e03f5bd5`,417872 bytes. CPU/
watchdogs remain unchanged; no global toolchain or normal product default change.

Under the user's unchanged-HIL flash/TX authorization, one gateway0001 flash,
five-second receive check and one audited500-tick cycle all exit0 first attempt.
RX:60 frames, clean Stop, no fault/omissions/truncation. Guarded cycle:
Grant→Accepted→ControllerSuccess→Disarmed→clean Stopped;3 CAN frames and74
original owner records, no reported fault/omissions. Required audit11/11 and
optional trace74/74 finalize. Existing offline readers independently reopen
Finalized11-entry audit (3 intents/3 dispatches and the four TX outcomes) and
all74 trace records with clean source summary. Retained status target500 ticks
is ECU CAN observation, not measured shaft position or independent command ACK.
Same reported boot/epoch1→2 is scope evidence, not analogue reset timing.

Raw local originals remain ignored in
`hil/artifacts/rust-guarded-first-20261026-fuKajn/`; no bench bytes promoted.
Gateway is left on the exact guarded image; ECU6 untouched, servo disconnected,
analyser removed, scope off, serial ports released. No retry, extra reset,
restoration or further hardware action. This is one low-rate fixed-target
acceptance, not arbitrary TX/native UI/soak/actuator proof or incident#86 closure.
The silence did not reproduce; cause remains unknown. Next decision: integration
and separately bounded comparison/servo-demo acceptance, not more automatic runs.

## R4 — first-fault USB diagnostics (offline authorization,2026-10-27)

### Main reintegration before probe setup (2026-10-28)

User explicitly authorizes merge of latest main into this investigation.
Incoming origin/main d4b88b0 (Linked workbench PR111) onto cd05e07. Primary
main96e1ac5 and user-edited HIL notes/preset stay untouched. Single current-work
conflict resolved by retaining both tracks; no source conflict. Rust/core,
native diagnostics and firmware unchanged; preserve first-fault option/DTO/UI.
Acceptance: reference frontend build/full aggregate,docs/diff checks and exact
source comparison for unchanged owners/firmware. Reuse prior798 core/111 native
tests for unchanged source,not a new HIL or native-rendering claim. Reference
Node24.21.0/npm11.19.0 clean install,build/full frontend aggregate and293 Markdown
checks PASS; exact Rust/native/firmware and incoming UI comparisons PASS.
Logs `/tmp/cansim-r4-main111-{frontend,docs}.log`. Only handoff/receipt conflict
resolution changes incoming content; both tracks retained. No push/main merge.
AI/API impact: presentation integration only; same native/MCP authorities and
services,physical MCP unsupported. No new physical permission or fault fix.

Operator at bench confirms servo OFF,both ESPs/analyser UNPLUGGED. Next setup
checks ground,actual channel labels and probe contact before repowering and
one passive qualification. Prior allHIGH/no-heartbeat capture remains unresolved;
do not assume firmware hang or wiring success. No flash/reset/control/campaign
authorized by this plan. Existing UI worktree's1420 server remains untouched.

### R4c — current desktop same-open first-fault attachment (offline)

User explicitly authorizes bringing current main96e1ac5 into the existing
investigation branch. Local merge6415c7e retains both documentation tracks;
application close/single-attempt seam and289-document checks pass. Main and
its user HIL edits stay untouched. No push or GitHub integration authorized.

Implement one development-only opt-in, `CANSIM_RUST_FIRST_FAULT=1`, on the
CURRENT native guarded connection. Validate selection before opening; require
normal bounded serial diagnostics. Default C/desktop behavior stays unchanged.
No firmware rebuild/flash or hardware test in this slice. Read-only inspection
occurs once in the explicit native STARTUP failure path, with SAME port and
reservation held. Discovery Failed/Start failure invoke the inward optional
hook through retained-source close. Ordinary close/background runtime failure,
Drop/unwind/resource-only fallback do NOT invoke it. Review exposed those
shutdown paths; runtime auto-collection is deliberately deferred rather than
adding implicit query I/O to them. Existing retry/timing/control policy unchanged.

Adapter uses the actual shared fault codec, bounded parser and existing raw
observer. It tracks stream boundary/known boot through reads. Query at most
once,2s/256reads/8192bytes;
prior uncertain writes or unusable reads inhibit it. No query on healthy Stop,
no restore/retry/Start/Arm/cleanup Stop. Reply is historical-only; source receipt,
fault, audit and authority remain unchanged even if query succeeds/fails.
One small passive shared result feeds native DTO and create-new first-fault.json
after port release. Preflight precedes opener, export does not hold native locks.
Unavailable/export failures stay distinct. Explicit JSON/DTO values support AI
inspection; no physical MCP command or default C support is introduced.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Original desktop startup path inspects before release | Actual Rust producer bytes through adapter/native setup, exact query/drop ordering and no extra owner | HIL reproduction, runtime collection and physical timing |
| Default and authority unchanged | Default peer sees no query; uncertain I/O/healthy Stop and resource-only Drop cases; immutable failure and controls | Root cause or recovery |
| Raw/result/export reach UI/API | Producer-backed native DTO/file and monitor regression; query unavailable/export failure | Native rendering and hardware retrieval |

Red-first focused tests, one targeted review of query/ownership/fault boundaries,
then adapter/application/desktop focused tests, merged root gate, standalone
experiment tests and reference frontend build/aggregate. No more synthetic
frameworks or ordinary clean HIL retries. Next physical scope needs agreement.

R4c offline checkpoint: production adapter6/6 tests include uncertain original
write/partial-prefix error/flush/read inhibition, one uncertain query without
replay, wrong-ID/foreign-known-boot/malformed reports rejecting later good data,
conflicting original boot and expired raw prefix. Current native111/111 tests
compose the Rust-produced fixture through both retained port wrappers and
assert ownership/drop/export ordering, unchanged startup retry policy, original
failure and no query on healthy/runtime close. Standalone47 tests verify fixture
provenance against actual Rust runtime output. Reference frontend build and
aggregate pass, including passive historical display and original failure.
Strict native and standalone lint/format pass. Targeted review closes its
production-probe coverage and owning-doc findings. Root final gate PASS:
798 tests and289 Markdown whitespace/local-link checks.
Logs `/tmp/cansim-r4c-*.log`; no hardware actions or native visual walkthrough.

AI/API impact: covered passive native DTO/private versioned JSON with exact
identity/time strings and independent query/export outcomes; same application
failure truth as UI. Physical MCP operations remain unsupported, not added by
this slice. Support exports retain sanitized statuses only. Runtime collection
is deferred here; it needs an explicit non-Drop failure boundary and its own
acceptance before integration. No new scheduler/control capability is delivered.

#### R4c healthy native path acceptance (2026-10-28)

User confirms unchanged HIL/servo OFF,Mac unlocked and preserving the current
firmware/boot. One original native opening at host c3bbe0f,explicit Rust option
enabled,installed R4 unchanged. PASS:40 CAN frames,device-software interval
33419267294..33422585426us (3.318132s including UI overhead over nominal2s),
confirmedStop,zero fault/omissions or command cycles. Reported R4 boot
6799747377836211139 unchanged,epoch3→4. No flash/reset/retry,ECU access,Arm/
target or wiring/analyser change. Attached-servo policy used,external power OFF.

Original serial336events/3834bytes,no truncation; independent COBS/CRC32C/header/
length check verifies exact Discover1/Start99/Stop100 only,oneDiscoveryReport,
oneReady,40Evidence,oneStopped. No FaultQuery on healthy completion; private
first-fault.json notRequested/reportnull/exported matches native historical
display. This is not an answered no-retained-fault query. Required audit and
traffic finalized; actual application reader reopens Finalized343records,
sourceStopped,Stopconfirmed,frames40,firstfaultNone,omissions0/0. Private native
directory guarded-v2-ff13a373c9de220d9736b06f201d350a. Local receipt:
`hil/artifacts/rust-r4c-native-20261028-nQL5aA/run.md`.

Owned app/server closed,ports released,both boards powered,servo OFF. Healthy
native rendering/source/save/reopen accepted; fault reply rendering/retrieval,
runtime collection,loaded operation and historical cause remain open. Next
proposed experiment is one controlled ECU restart with gateway power/firmware
unchanged before one native opening. Earlier same-boot Failed after ECU
reconnection motivates this CAN-alert branch; it is not proof. Needs fresh
approval,not more clean USB retries or a speculative repair.

#### Controlled ECU EN restart observation (2026-10-28)

User confirms one ECU6 EN press/release,servo OFF,gateway untouched. Same native
executable c3bbe0f and installed R4 image. One opening/normalStop PASS:74frames,
596records,zero reported fault/omissions/commands. Same reported gateway boot
6799747377836211139,epoch4→5; device-software interval33877237229..33883433917us
(6.196688s,nominal2s plus UI overhead). ECU status target/position0/0 rather than
prior500/500 is consistent with its restart,not shaft feedback. No query on
healthy startup; historical notRequested/exported matches native/private JSON.
Original raw584events/6824bytes,no truncation; offline COBS/header/length/CRC32C
checks exact Discover1/Start99/Stop100 only and74Evidence. Actual application
reader reopens Finalized596records,Stopped/Stopconfirmed,no fault/omissions.
Native private directory guarded-v2-54ed55646d0705547fefe9f08055632f; local receipt
`hil/artifacts/rust-r4c-ecu-restart-20261028-45JSMB/run.md`.

Owned app/server closed,ports released,both ESPs powered,servo OFF. No extra
reset/flash/retry,ECU serial access,control or wiring/analyser change. ECU reset
invalidates prior neutral/PWM assumptions. This does not reproduce/resolve the
historical incident or exclude sporadic electrical/CAN failures. An EN-only
restart is distinct from earlier ECU USB power removal/reconnection. A single
ECU-only USB power-cycle comparison is proposed but needs fresh approval;
do not repeat clean runs or induce other faults without a bounded agreement.

#### Probe qualification and operator power-down (2026-10-28)

User requests GPIO26 analyser setup for a later remotely operated bounded
opening campaign. After instructed power-off attachment,user reports wired/test.
Both ESP aliases present/unowned at preflight. One analyser-only3s/2MHz capture
completes cleanly,6000000samples. All8channels are steadyHIGH,zero transitions,
including intended D6/GPIO26,D5/EN and D0/D1 UART. No heartbeat found on another
channel. This is not a qualified wiring baseline or proof of firmware failure;
contact/mapping versus source state remains unknown. No ESP serial opening,
query,captureStart,Arm/target,flash/reset or campaign follows. Local receipt:
`hil/artifacts/rust-r4c-probe-check-20261028-FVO99S/run.md`.

User leaves and confirms both ESPs/analyser unplugged;servo supply remainsOFF.
HIL waits until operator returns. Power removal loses prior RAM-fault/boot
continuity; next action needs fresh preflight and passive heartbeat/probe
qualification. No remote repower/reset/opening authorized while unavailable.
Independent UI work should use another chat/worktree from main and leave this
unmerged investigation intact. No root cause/reproducer/fix is established.

### R4b — same-open receive diagnostic harness (authorized offline)

User approves continuing diagnostics; the reproducer remains UNKNOWN. Keep the
existing investigation branch; no firmware change, flash, physical opening,
movement or retry campaign in this slice. Outcome: opt-in experimental host
harness using the real application receive owner over one owned serial
stream. On discovery/Start/intake/Stop failure, consume capture into an immutable
receipt while retaining its port/reservation for one explicit diagnostic
inspection; query the first fault once before releasing that same stream.
Preserve original owner receipt/error separately from diagnostic
success/unavailability. No Arm/target API is exposed. Default native/C paths
stay unchanged; this is a harness tracer before desktop integration.

The application owner retains port/reservation through final query and drop.
Capture writes are strict Discover/Start/Stop, once per operation; an explicit
single_attempt policy suppresses the owner's duplicate dispatches without
fabricated adapter write results. Default retry/deadline behavior is unchanged.
Diagnostic write is one exact
query with no partial/flush-error replay. Uncertain prior writes or an unusable
read path inhibit querying; mark unavailable instead. Query parsing must handle
any already-consumed partial frame tail without treating old bytes as a reply.
Bound capture to1..10 seconds after Ready, handshake/Stop via current owner,
overall polls/time, raw retention and diagnostic2s/256reads/8192bytes. No claim
of hard OS/storage deadlines. Stop on first failure; no automatic cleanup Stop
after failure, reset, re-open, re-arm or fallback. Save create-new raw/owner
archive and machine-readable summary after port release; no raw bytes committed.

| Claim | Focused evidence / near miss | Still unproven |
| --- | --- | --- |
| One source and no recovery/control | Actual Rust peer and real Rx owner, fragmented replies, fault before discovery/after Start/during intake; opener/drop/query ordering and exact writes | Physical reproducer or causal USB timing |
| First failure survives retrieval | Query success/failure/unavailable with original Failed receipt and nonzero command outcome unchanged; healthy path sends no query | On-device retrieval after a fault |
| Bounded original evidence survives | DiagnosticSerial plus original receipt/archive reopen and JSON; partial-frame tail, wrong ID, absent reply, retention/error cases | Native UI/MCP integration and crash durability |

AI/API impact: explicit CLI and versioned JSON/raw-linked report, no GUI-only
feature or new physical MCP authority. Add exact usage/limits to Rust guide.
Use red-first tests, one targeted review for retained lifetime/no-extra-writes/
first-error fidelity, focused standalone tests/lint and docs plus final relevant
root gate only if product sources change. Do not rebuild the deployed image.

#### R4b software acceptance

Application seam regression first fails because no single-attempt/retained-port
inspection exists, then passes. Default three-attempt behavior, actual stream
drop before lease release and inspection-unwind cleanup also pass. Real Rust
peer + real receive owner cover pre-discovery Failed, Start timeout, post-Ready
fault/Stop timeout and an already-consumed partial frame at1/7/256-byte widths.
Exactly one opener, no TxRequest, no duplicate capture writes; successful query
retains original Failed receipt. Absent/wrong-ID/foreign-boot/byte-budget/partial
query replies stay unavailable. Uncertain capture write/flush/read inhibits
query. Healthy Stop sends none. Original DiagnosticSerial bytes and unchanged
archive reopen retain Failed; the existing offline decoder reconstructs the
same report JSON from the clean raw prefix. These are synthetic fault scenarios,
NOT reproduction of the historical bench incident.

One targeted review closes the planned ownership/retry hazards by keeping the
actual stream inside the application owner through inspection and suppressing
dispatch at owner policy, not by fabricating adapter outcomes. Its export-status
finding fails red before overall JSON `ok` includes required raw/archive export
success; separate `source_ok` remains source-only. Focused closure PASS; lesson
recorded in the existing harness lessons. No new review tier.

46 standalone all-target tests, strict Clippy/format and root `cargo xtask check`
(692 tests,264 Markdown files) PASS. Focused root seam tests2 PASS. Logs:
`/tmp/cansim-r4b-{owner-red,owner-green,composition-red,export-red,final-focused,all-targets,final-lint,core-gate,docs}.log`.
Only host/example/application seam/tests/docs changed; deployed R4 firmware is
unchanged, not rebuilt/flashed. Primary main/user HIL edits remain untouched.
No serial opening, CAN command, powered movement or analyser/wiring change in
this slice. Default native/C/physical MCP paths remain unchanged. Next needs
fresh authorization for one bounded receive-only harness attempt. Hardware
fault-path retrieval and historical cause remain open; no push/merge.

#### R4b healthy physical path acceptance

User separately approves one2s receive-only run on unchanged isolated bench,
gateway0001/ECU6,servo external supply OFF,analyser absent. Hostfb7980a,
installed R4 unchanged. One opening exits0:26 frames,confirmedStop,272 records,
omissions0/0,no source fault; original raw266events/2594bytes,truncationNone.
Exports succeed and normal offline reader reopens Finalized272records with
identical Stopped summary. Independent raw envelope checks show exactly one
Discover/Start/Stop, no TxRequest/FaultQuery/retry. Same boot; device duration
2.059016s. Local originals: `hil/artifacts/rust-r4b-receive-20261027-PV41yH/`.
Port released,both ESPs powered,servo OFF,app/server closed,wiring unchanged.
Healthy branch only: on-device failure-query/native reproducer/historical cause
remain unproven. No more physical work inferred; no reset/reflash/ECU access.

Continue this related investigation on the existing Rust experiment branch,
head69ba8f2; main/user HIL edits remain untouched. After the successful R3
gateway-only session, a same-boot/epoch1 DiscoveryReport reports Failed before
any control. Source cause is not present in the existing report. User authorizes
implementation/offline tests only; no serial opening, reset, flash or HIL change.

Outcome: immutable first-fault reason/stage/device-time availability, exact SDK
code/alert mask and separately qualified post-detection CAN status, through a
bounded versioned read-only request/report. Keep DiscoveryReport unchanged;
older/default C peers do not implement this optional diagnostic operation.
One sole UART owner, no automatic recovery/retry/Arm or relaxed source guards.
Uncertain writes permanently close the diagnostic lane too. A dedicated
command-line reader saves raw bytes and structured historical JSON; no physical
MCP/native UI parity is claimed. API consumption uses the same pure codec and
host collector, not screen scraping. Default product host/control stays unchanged.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| First event wins, including stage/time/mask and status availability | Deterministic first/second fault and missing-time/status-error tests | Actual triggering electrical condition |
| Report is strictly bounded/correlated and read-only | Real runtime→fragmented host collector→saved/reopened JSON; wrong ID/version/shape/CRC refused | USB/hardware timing |
| Fault/Unknown/pending evidence remain latched | Fault then query; no controller enqueue or session advance; short/error write cannot retry | Actuator state or recovery |
| Platform samples the actual failure boundary | Pinned ESP SDK cross-compile; pure boundary/context tests and packaging contracts | On-device capture (separate authorization) |

TDD: failing focused tests before implementation, then bounded codec/latch,
firmware integration, host collector/explicit CLI and one targeted adversarial
review of first-cause fidelity/output safety. Run affected package/core checks,
strict lint/format, cross-compilation and docs/diff once final. No deployment
image or hardware success is implied by software acceptance. Stop before flash.

### R4 software acceptance

Initial test failed before the new codec/runtime API existed. The targeted
review then found two demonstrated defects: already-latched non-write reducer
faults could suppress diagnostics, and a later successful clock read could
mask clock unavailability. Both real regressions failed before repair and now
PASS; the same review closes PASS. A separate output-uncertainty latch prevents
ordinary/diagnostic short or failed writes from reopening even when Clock or
Source remains the first cause. Handler-clock and post-detection status are
explicitly labelled, not electrical-event telemetry. A tentative review concern
about transmit SDK errors was withdrawn: callback rejection is the unchanged
nonfatal ControllerQueueUnavailable refusal, not a first source fault.

39 experimental all-target tests PASS, including actual peer→fragmented reader
and original DiagnosticSerial→offline CLI decode→JSON reopen; first wins,
healthy/no-readiness, missing values, wrong ID/version/CRC, capacity/conflict,
actual clock fault and frozen live-controller/Unknown cases. The shared codec
also tests exact80-byte maximum and truncated/invalid discriminants. Whole root
`cargo xtask check` PASS:690 tests, strict lint/format and264 Markdown checks.
Standalone all-target strict Clippy/format and3 packaging contracts PASS.
The new host serial/JSON dependencies are dev-only and locked; firmware driver
versions/settings remain pinned. No UI/native changes or new HIL acceptance.

Local logs: `/tmp/cansim-r4-{red,review-red-both,review-green,final-tests,final-focused,final-lint,packaging-tests,core-gate,cross-build}.log`.
First development-only guarded ESP build PASSes; it is source_bound=false and
not a deployment input. Next: commit verified source, package one clean
source-bound guarded bundle, then stop before any flash/open. The board remains
R3 with its existing fault; R4 cannot retroactively extract that old RAM cause.

### R4 source-bound build — ready, not deployed

Verified source commit9d2d7f699ae5d6c0a4bca7d150e9929045c18f3f was packaged
from a clean checkout with pinned ESP-IDF5.5.5/Xtensa Rust1.97.0.0. Guarded
bundle: `hil/artifacts/rust-r4-20261027-f0AiSx/guarded-image/` (ignored/local).
Manifest profile rust-physical-guarded, role gateway, source_bound=true and
hardware_authorized=false. SDK/compiler/clock/watchdogs/flash layout unchanged.
Actual final Rust app fits the1MiB partition:422576bytes.

Application SHA2564521d2749ab90f9a94ea53023fddd3937a950cf39353c2b81a185b50a8cd7d02;
ELF0358e582bdad9b5c2798acd385b9e5615bf8c81736de535578419b2d9d12d5fa.
Bootloader/partition/config match the prior pinned inputs. Independent read-back
hash checks match all72 source inputs,3 images, ELF and sdkconfig. Build log:
`/tmp/cansim-r4-source-build.log`; later documentation-only commits do not replace
this build identity. Main remains96e1ac5; its three user HIL file hashes match
the prior receipt. No serial open, flash/reset, CAN command or HIL change.

Next needs separate permission/current role/port/ownership/power confirmation:
flash only gateway0001 with this exact bundle, then one explicit read-only
diagnostic query with servo power OFF. No analyser required. Flash loses the
old in-memory fault; this instruments future occurrences, not retroactive
extraction or a repair. Do not resume movement, reset/retry to green or treat
a healthy/absent report as incident closure. Native/MCP auto-query and C parity
remain outside this slice. No push/merge performed.

### R4 authorized deployment and one query — 2026-10-27

User explicitly requests the flash with HIL unchanged and servo OFF, then
separately authorizes one read-only query. One gateway0001-only flash exits0,
three image hashes verified; actual ESP32-D0WDQ6rev1.0/MAC08:3a:f2:b5:81:68
matches prior target. Exact9d2d7f6/app4521d274 bundle consumed after all72
source/3 image/ELF/config hashes match; no rebuild. ECU6 remains connected,
not opened/flashed. No changed wiring/analyser or motor power/control.

One FaultQuery4276211264 exits0: reported boot6799747377836211139,
configuration1,epoch0,first_fault=null.7 original I/O events/59bytes,
truncation=None; one17-byte query and42-byte reply, no Start/Arm/target.
Port closes before create-new export. Offline decode of saved serial.diag
produces byte-identical reopened JSON. Local original receipt/logs/output:
`hil/artifacts/rust-r4-flash-20261027-jprxdc/` (ignored). Ports released;
both ESPs remain connected, servo OFF, app/server closed. No retry/additional
reset or physical action. Fresh bounded capture permission is the next gate.

This verifies healthy/no-retained-fault diagnostic retrieval, not on-device
first-fault-path acceptance, CAN reception, controller/servo control or motion.
Flash discarded the previous RAM fault. A working reply after that new boot
does not establish its cause or close incident86. README/receipt-only changes
after deployment do not replace the firmware source/build identity above.

### R4 native receive/record/reopen acceptance

Fresh unchanged-HIL/servo-OFF confirmation and Mac unlock authorize one receive
check. One native Start/Ready→146 frames→confirmedStop/join PASSes with no
Arm/target,reported fault or omissions. Restrictive attached-servo host policy
retains declared wiring/image facts,not a powered-servo run. Nominal5s host wait
plus native interaction produces12.132894s on the gateway software clock.
Exactly Discover/Start/Stop writes,zero command cycles. No retry/reset/reflash,
ECU access or analyser/wiring change. Same reported boot as the earlier query.

Required audit/traffic finalize; separate native reader reopens1166 verified
records,sourceStopped,Stopconfirmed,frames146,omissions0/0,firstfaultnone.
Original serial prefix1141events/13160bytes,truncationNone. Native originals:
guarded-v2-972d78e39d9b536cfd678bceff66df43 in the local app recordings directory.
Detailed ignored receipt: `hil/artifacts/rust-r4-flash-20261027-jprxdc/receive-acceptance.md`.
Owned app/server closed,ports released,both ESPs connected,servo OFF. No further
physical action. Fault-path retrieval,control/PWM/motion,load/soak,wire/reset
timing and historical root cause remain unproven; next run needs agreement.

### R4 single neutral command-path acceptance

User approves one neutral500 cycle with servo external power OFF. Native
Start→Arm10→target11/ControllerSuccess→Disarm12→Stop PASS. Fixture CAN status
reaches target/position500, not measured shaft/PWM feedback. Same R4 boot as
prior query/receive checks; no reset/reflash/retry, ECU access or wiring change.
237 frames,1857 verified records,zero reported faults/omissions; audit/traffic
finalized and separate native saved reader reopens Finalized/sourceStopped.
Original prefix1818events/21737bytes,truncationNone; independent offline
COBS/header/CRC32C checks verify exactly Discover/Start/Arm/target/Disarm/Stop.
Device capture duration19.837893s. Local originals guarded-v2-e1f7e9f385b87d064e83299e1d046151;
ignored detailed receipt: `hil/artifacts/rust-r4-flash-20261027-jprxdc/neutral-acceptance.md`.
App/server closed,ports released,both boards powered,external servo supply OFF.
This accepts one command path, not powered servo/PWM, first-fault retrieval,
reliability/soak or historical root-cause closure. Disarm/Stop does not stop PWM;
keep servo supply OFF pending fresh physical agreement. No push/merge.

### R4 post-neutral read-only query

One newly authorized query with unchanged HIL/servo OFF exits0: request3864431832,
same boot6799747377836211139/configuration1/epoch2,first_fault=null.7 retained
I/O events/59bytes,no truncation; independent offline decode matches saved
JSON exactly. No capture/control,reset/reflash/retry,ECU access or analyser/
wiring change. Ports released,both boards powered,servo OFF,app/server closed.
Local receipt: `hil/artifacts/rust-r4-post-neutral-query-20261027-hEZ9Q7/run.md`.
No latent first fault found at query time; historical failure remains open.
Proposed next scope is same-owner host fault retrieval before closure, with
offline tests, not another movement/flash/retry. This note grants no new run.

## R3 — delayed Disarm revocation repair (2026-10-27)

Resume this related repair on existing `codex/rust-gateway-experiment`, head
`3d585d7`; do not stack a new branch or import unrelated main work. User
authorizes software repair after a powered neutral move settled quietly but
Disarm arrived beyond the30s lease and returned Expired. Gateway/ECU are now
unplugged and servo unpowered. The owned desktop stopped capture normally,
closed resources and finalized audit/traffic; Disarm remained unconfirmed.
Original private evidence stays in the main worktree's ignored preparation
receipt and native recording directory; no raw bench data is committed.

Outcome: a same-scope Disarm for the exact still-retained grant can revoke it
and emit Disarmed even at/after its deadline. Expiry still prevents MoveTo at
request and final controller enqueue. Revocation does not renew permission,
cancel controller work, remove Unknown or prove actuator stop. No new tokens,
retired-token tombstones, automatic retry/re-arm, timeout extension, generic
CAN transmission, host/UI change, C firmware repair or flash in this slice.
If an earlier expiry path already discarded a grant, do not invent its token
or confirmation: NotArmed remains valid. The pre-existing Unknown branch is
separate: its live controller record retains the exact revoked token and can
acknowledge that revocation without clearing Unknown/controller work. Invalid
tokens must not revoke a different retained grant when their rejection fits;
true evidence-capacity exhaustion still faults the source closed. Current
default C behavior is unchanged.

| Claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Late matching revocation is acknowledged | Real Rust reducer at deadline and later, fresh/consumed/pending grants | Wrong grant/stale scope cannot revoke; no retained grant cannot acknowledge | Hardware delivery and native repeated cycles |
| Revocation cannot enable transmission or retire controller work | Enqueue spy, final expiry, retained controller identity and Unknown tests | Expired MoveTo and old-token reuse never enqueue | Electrical motion/stop and load |
| Existing host consumes the actual reply | Actual Rust peer and real audited owner/storage with injected time beyond lease | Audit still precedes sole write; controller enqueue count unchanged | Current-main powered native integration/HIL |

TDD: narrow failing reducer/composition tests first, bounded repair, one
targeted independent review of scope/token/expiry/controller fences, then
native package tests/strict lint/format, packaging contracts and docs. Build a
new source-bound guarded image only after verified source commit if the pinned
cross-toolchain remains available; no deployment authority follows.

AI/API impact: existing typed Disarm operation/result and shared host consume
the same producer bytes; no GUI-only recovery, new API, capability or physical
permission. Physical MCP tools remain unsupported as documented in main's AI
guide; this firmware repair does not claim that parity or change host policy.

### R3 verified software checkpoint

Four reducer regressions first failed with Expired rather than revocation;
the real audited-host delayed case also failed before repair. The bounded
revocation branch now handles its matching token before the send-expiry guard.
One targeted reviewer found over-reservation for wrong-token Disarm with one
free output slot. That case failed red with Capacity; token-aware preflight
repairs it. A matching-token near miss still needs cancellation plus reply
space and preserves Capacity/no-enqueue. Its assertion was corrected to expect
the retained error from dispatch, not Ok(false); no fault was suppressed.
Same reviewer closed the finding PASS; no additional review round.

Final package tests PASS29 (including actual-peer/audited-host composition),
strict all-target Clippy PASS, format PASS, three packaging contracts PASS,
docs263 Markdown PASS and diff whitespace PASS. Logs remain local under
`/tmp/cansim-rust-r3-{final-tests,lint,packaging-tests,docs}.log`; red evidence
uses `red`, `host-red` and `capacity-red` suffixes. Only this standalone firmware
package and related docs/tests changed: product-core/native/frontend gates
are not rerun or claimed. Current-main host/native powered HIL stays pending.
Next: commit verified source and create the explicit source-bound guarded
bundle if the pinned toolchain is available. Do not deploy without fresh
role/port/wiring/power/ownership and flash permission.

Clean source commit `d2ec915f2d0e00988ac8ce52d68b531aad55a9bd` now builds the
explicit guarded ESP32 image with the pinned SDK/compiler and offline Cargo.
Create-new bundle:
`hil/artifacts/rust-r3-20261027-tQIBQy/guarded-image/` (local/ignored).
Manifest reports source_bound=true, rust-physical-guarded/gateway, expected
TX linkage and no hardware authorization. All three images, ELF and SDK config
hashes were independently checked; app418224 bytes fits the1MiB partition.
App SHA256:
`07a75eb2a8bf06f25d99276408a1fb14934e6e743c39f9037f830bdc9dbd25bd`.
Build log/packaging log remain beside the bundle. This receipt-only checkpoint
does not change the tested source or replace the manifest's build revision.
No flash/reset/serial opening or further physical command occurred. Default
C/host/native sources are unchanged; safe/RX profiles were not newly rebuilt.
Next is a separately authorized gateway-only flash and bounded acceptance,
not automatic continuation into powered movement.

### R3 gateway deployment — acceptance still pending

On fresh gateway-only flash permission, gateway0001 is present/unowned and
ECU6 absent; operator keeps external servo supply OFF. Clean checkout head
aa60a5b differs from the manifest's d2ec915 only in receipt docs. Every manifest
source/image/ELF/config hash matches and pinned SDK is clean. One esptool
invocation with one connect attempt exits0; all3 written hashes verify and
the tool performs its normal post-flash hard reset. Gateway identity matches
the prior ESP32-D0WDQ6/MAC08:3a:f2:b5:81:68. Local originals:
`hil/artifacts/rust-r3-flash-20261027-u1MtNx/` (ignored).

Gateway is now R3 app07a75eb2; ECU6 untouched/unplugged and servo unpowered.
No follow-up opening, Arm/target, retry or powered-servo run. Image programming
is verified; live startup, delayed-Disarm hardware acceptance, repeated powered
cycles and incident86 closure remain pending. New physical work needs its own
current setup/authorization; this receipt does not extend the flash scope.

### R3 gateway-only late Disarm acceptance

User authorizes continuation without HIL changes/analyser. Fresh gateway0001
is present/unowned, ECU6 absent and servo power OFF. One current-main96e1ac5
native session uses the existing audited owner with restrictive servo policy;
no false disconnected-signal assertion, target command or application CAN TX.
Exactly one Arm and one deliberately delayed Disarm are requested. Same device
clock reports Grant249575288us and Disarmed305392744us:55.817456s apart, beyond
the30s lease. Target was disabled before revocation; afterward Disarm is
confirmed and Arm available again on the same connection. No second cycle,
automatic re-arm, retry, ECU access/reset/flash or powered move occurs.

Normal Stop confirms source Stopped, joins/releases ownership and finalizes
audit/traffic. The actual native saved reader independently reopens Finalized43
verified records, frames0 (expected without ECU), omissions0/0 and no first
fault. Source finalization is not bus completeness. Native serial diagnostics
retain their configured30s prefix, not full-run byte/timing coverage.
Local run receipt:
`hil/artifacts/rust-r3-expired-disarm-20261027-gVzIQe/run.md` (ignored); original
native files stay in the app-managed directory named there, not Git.

This closes R3's real gateway/current-host late-revocation check, not powered
repeated movement, analog stop, CAN load/soak, default-C behavior or incident86.
Owned app/server closed; gateway left on R3, ECU unplugged, servo OFF, probes
and wiring unchanged. Next reduced400/600 servo test needs a fresh HIL change
and bounded movement scope. No push/merge or new physical action follows.
Only documentation changed after source build d2ec915; deployed binary identity
remains that build, not the later receipt revision.
