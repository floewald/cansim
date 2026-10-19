# Native handshake recurrence and local support reports

Base: synchronized main `886deb672b6c32d576a5a03b381308e18a0daa4c`
(PR #85). Branch: `codex/native-handshake-diagnostics`.

**Current acceptance scope (2026-10-19):** user explicitly changed the outcome:
integrate verified, generally useful diagnostic tools and synthetic coverage;
retain the physical incident separately as [OPEN issue #86](https://github.com/floewald/cansim/issues/86).
Earlier keep-unmerged instructions below are historical, not the current merge
gate. No speculative fault fix is included and no cause/HIL repair is claimed.
Software delivery: [PR #87](https://github.com/floewald/cansim/pull/87), tested
code04974fc189cb70b76ae2f8f6e052641c5a1273e8 against base886deb6. Subsequent
integration-receipt edits are documentation-only; verify live Git/PR state and
synchronize main after merge before another outcome. Issue #86 must stay open.

## Current incident — 2026-10-18

The operator's next native Connect failed before Ready. Original evidence is
local in the app-managed recordings directory, attempt
`guarded-v2-7955bad9254ff2ab8779a747a8c5119f`. Its `serial.diag` SHA-256 is
`21553474cb404958e7ba88751017c614400a12052aa370427517cd2cd5bbf202`.
It retains 35 events / 48 bytes, no truncation: three locally accepted identical
Discover writes and flushes, 29 read timeouts, no received bytes. Last I/O ends
at 1,521,602 us relative to observer creation. The request bytes match the
successful normal CLI run. Ordered operations/results/bytes match the existing
silent-discovery fixture; timings differ. This is recurrence of the symptom,
not evidence that the UI parser, wiring or gateway firmware caused it.

Two native app processes were observed: a packaged bundle and `tauri dev`.
Neither held either ESP serial endpoint at the ownership inspection. This is
useful context, not proof of competing readers during the failed attempt.
Do not close either process automatically or change firmware/wiring to obtain
a preferred result. The failed handshake is not an application crash.

## Immediate measurement

User authorized starting the logic analyser. Coordinate one 30-second capture
at 8 MHz on existing D0..D4 with one operator-triggered native Connect;
diagnostics remain enabled. Use the development window, no reset/reflash or
Arm/target/servo. Existing CH1/D0 = gateway TX0, CH2/D1 = gateway RX0,
CH3/D2 = gateway D21/CTX, CH4/D3 = gateway D22/CRX, CH5/D4 = gateway D25.
Normal firmware emits no GPIO25 marker. No probe changes are requested.

Preserve the full waveform and the new attempt's diagnostics separately.
Check actual samples/rate, device loss and decoder warnings before comparing
ordered UART bytes. Align clocks by requests, not absolute timestamps. A host
accepted write is not device receipt. Stop after this attempt; no blind retry.
See the [paired procedure](../../hil/docs/startup-uart-measurement.md).

## Authorized runtime-marker preparation

User approved a separate diagnostic firmware preparation after the watchdog
finding. Keep this related work on the existing investigation branch; no flash,
reset, serial open, CAN control, watchdog-policy change or automatic merge.

Acceptance: new `session-v2-runtime-marker` image is normal guarded behavior
plus GPIO25 progress, never the startup Source-fault injection. Independent
build directory/manifest, expected/config/profile guards and CAN-pin collision
refusal. Default/legacy/source-fault images compile progress calls to no-ops.
No UART0 text, dynamic allocation, interrupt masking or watchdog feeding.

Use a distinct compact pulse frame:36us high/36us low header, five LSB-first
code bits followed by five complemented bits (high6us for0 or18us for1,
low6us), then18us high/36us low trailer. Codes1..31 only. Complete frame
requests306us of delay, independent of code; SDK cost/preemption adds jitter.
GPIO error disables further emission, no retry or firmware-state change.
This is intentionally not timing-equivalent firmware: per-byte checkpoints
add overhead. Preserve guards, loop bounds and fresh enqueue/expiry clocks;
HIL timing/load acceptance is not claimed. An incomplete/ambiguous frame must
not be treated as a completed operation or an exact failing code line.

Bracket SDK UART reads/writes, portable UART admission, CAN reads/admission,
alert handling, dispatch, complete steps and scheduler delay. Mark early
fault/busy returns explicitly, without emitting a false successful result.
Keep diagnostic startup separate from normal source initialization. Existing
source-fault marker format/code meanings stay unchanged.

Evidence matrix:

| Boundary | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Real GPIO producer -> pulse reader | Host SDK fake checks all codes, complement/trailer,306us budget, invalid codes and GPIO failure; interrupted-call prefix retains entry without exit | Electrical timing, preemption and probe contact |
| Real platform calls -> progress events | Actual binding tests assert entry before SDK call, exit after return, early-fault path and unchanged protocol/authority scenarios; default marker no-op | ESP scheduler stall/watchdog cause |
| Selected profile -> actual image | Forced-macro near misses, helper manifest substitution/wrong-role checks, actual separate ESP builds/symbols with normal watchdog config retained | Deployment and HIL |

One targeted read-only review checks observer isolation, result ordering,
bounded cost and profile isolation; close its findings before final host/static/
manifest gates and actual builds. Full core gate once at completed boundary.
No root-cause repair or crash-report exporter is claimed by this preparation.

### Software checkpoint

Implemented separate profile, compact GPIO producer and normal no-op callsites.
All29 firmware host checks pass, including actual platform lifecycle/authority
scenarios with call-entry assertions, interrupted-read prefix, complete-frame
consumer near misses, observer failure, real app_main startup and scheduler
entry/resumption. Existing Source-fault marker tests remain green. Helper/
manifest substitution and static/default-input checks pass. Initial missing
producer and missing profile-expectation guards failed before implementation
(`/tmp/cansim-progress-red.log`, `/tmp/cansim-progress-profile-red.log`).
One targeted plan/completed-diff review is closed PASS for observer/profile
isolation, return semantics, fresh clocks and timing limits. See the
[runtime guide](../../hil/docs/gateway-runtime-progress.md) for codes and limits.

### Final preparation evidence

Code checkpoint `4409bb5cdc8efe25d3a1f9f902e0e1186e5e1c3e`:

- Firmware host suite29/29, helper/static/default contracts PASS;
  `/tmp/cansim-progress-final-host.log`, `/tmp/cansim-progress-final-helper.log`.
- `cargo xtask check` PASS:630 Rust tests, format/lint and235 Markdown files;
  `/tmp/cansim-progress-core-gate.log`. Receipt edits below are docs-only.
- Actual pinned-ESP-IDF runtime-marker, normal guarded and old Source-fault
  marker builds PASS; `/tmp/cansim-progress-esp-runtime.log`,
  `/tmp/cansim-progress-esp-normal.log`, `/tmp/cansim-progress-esp-old-marker.log`.
  Independent source/hash/profile manifest verification of all three PASS;
  `/tmp/cansim-progress-manifest-verify.log`.
- Actual ELF symbols: `h1_gateway_progress_start/error` only in runtime-marker;
  `h1_gateway_marker_start/error` only in old Source-fault marker. Generated
  watchdog settings identical across all three. Runtime has no Source injection;
  normal has neither observer. Build does not establish on-device identity.
- Runtime app SHA-256
  `05a45e7a1f90f93e19908aa0a040f6e6240c2c146c4618dd7d2db39dc927ae31`;
  matching ELF `725bd7d139d05ad0140d4dd29c04e051f35cffdfefe16b6d065955a102cbf2b0`;
  manifest `076b5bd9fa6910863e1b871e4df93f989180c7984d012b8968f3f5004f49e50e`.

No hardware/serial/analyser open, reset, flash, command or restoration occurred
in this preparation. Installed gateway remains the previously deployed normal
e5606f4 image, ECU unchanged, historical probe mapping unchanged. Root cause,
electrical pulse decoding, scheduler timing and diagnostic HIL remain unproved.
Keep the investigation branch open. Next is one separately approved gateway-only
diagnostic deployment/paired observation, not another normal-image retry.
Receipt commits invalidate these build manifests' exact HEAD matches; rebuild
and verify the selected clean deployment revision before requesting flash.

### First diagnostic HIL observation

User explicitly approved deployment at clean9a02947 plus one bounded check.
[Receipt](../../hil/fixtures/runtime-progress-2026-10-18.md): gateway-only flash
verified, full20s analyser capture,61 frames/clean Stop, exact bidirectional
UART/host equality and repeated runtime/scheduler progress.20,738 complete
decoded frames/143 ambiguous candidates; no watchdog reproduced. A final
read-entry at the capture boundary is not a hang. Diagnostic image remains
installed by agreed scope; ECU untouched, no servo/control/restoration.
Next condition experiment/restoration is a new bounded decision, not another
automatic retry or a root-cause closure. Source/analyser owners released.

## Connection diagnostics and remaining follow-up

### Authorized next software slice: connection lifecycle receipt

User approved native opener/close timing plus app/process/build provenance.
Keep this on the investigation branch. No hardware, application protocol,
control-line policy, byte-log-v1 format, recording lifecycle or UI-button
redesign changes. Use a separate bounded `connection.diag` companion only when
the existing serial diagnostic checkbox is selected. It is not a crash report.

Acceptance / evidence matrix:

| Boundary | Required software evidence | Non-claim |
| --- | --- | --- |
| Native reserved opener -> same owned port | Enter/return(success/failure) around exactly one opener; drop enter/returned after underlying release; failure has no fictitious close; fake port tests and actual native setup composition | OS syscall internals, physical reset/control-line level, successful device acknowledgement |
| Host clocks -> exported companion | Monotonic diagnostic-creation clock, named opener/wrapper timing distinction, bounded fixed event retention; incomplete/panicked open or close has no fabricated return; original byte log stays unchanged | Atomic cross-clock alignment or power-loss/crash durability |
| Process/build -> local receipt | PID, process-instance token, executable classification, build-time source revision/dirty state or explicit unknown; no runtime Git query or environment dump | Verified firmware identity, cryptographic binary attestation or known working-tree state at runtime |
| Optional observer -> source/desktop consumer | No disk I/O on port read/write/drop, no lock across opener/drop; post-release export failure remains diagnostic-only and native DTO exposes companion status | Automatic crash reporting/upload, HIL pass or root-cause fix |

Deep lane: lowest-layer failing tests first, native fake-port composition,
one targeted completed-diff review for observational noninterference and
identity/clock truth. Focused native tests plus browserless diagnostic receipt
test/build; workspace gate once at completed boundary. No native app launch or
dev watcher-triggered restart without checking existing app ownership first.

Implemented bounded native `connection.diag` companion, private create-new
preflight, sole reserved opener/drop observation, independent post-release
export status, build-time Git observation and process-local identity. Byte
log v1, control lines/guards, firmware and recording lifecycle unchanged.
Clock origins and callback/destructor scope are explicit; no OS syscall
tracing, atomic cross-clock anchor or new crash durability is claimed.
See [usage and non-claims](../development/native-connection-diagnostics.md).
The dev watcher was present; both endpoints were unowned before source edits.
No physical connection/analyser/firmware action was performed in this slice.
Do not claim this addition resolved the intermittent fault.

Software evidence on this branch:

- Red-first lifecycle tests failed on the missing observer; native composition
  failed on missing connection.diag; browserless component failed on the
  absent companion path. Original red logs `/tmp/cansim-connection-red.log`,
  `/tmp/cansim-connection-native-red.log`, `/tmp/cansim-connection-ui-red.log`.
- Native suite71/71 and all-target strict Clippy PASS, including open error,
  observer poisoning, unfinished/panicked opener/destructor, clock regression,
  event bounds, no added protocol writes on close, original-error retention, independent export
  failure, create-new collision, stable process identity and source metadata.
  Logs `/tmp/cansim-connection-native-tests-final.log`,
  `/tmp/cansim-connection-native-clippy-final.log`.
- One targeted completed-diff review PASS for noninterference, lifetime/clock
  truth and DTO/consumer evidence. Bounded follow-up PASS: reject an unrelated
  parent Git checkout, while allowing canonical/linked-worktree roots; never
  report another repository's revision for a source export.
- Reference Node24.21.0/npm11.19.0 `npm ci`, build and complete browserless
  aggregate PASS. Logs `/tmp/cansim-connection-npm-ci-reference.log`,
  `/tmp/cansim-connection-frontend-build-reference.log`,
  `/tmp/cansim-connection-frontend-tests-reference.log`. The temporary Node
  copy's npm symlink was incomplete, so the exact npm11.19.0 package was run
  from the standard npm cache; no global runtime replacement or lockfile edit.
- Workspace `cargo xtask check` PASS:630 Rust tests, format/lint and237
  Markdown files; `/tmp/cansim-connection-core-gate.log`. Receipt-only edits
  subsequently pass Markdown/whitespace checks. No root-cause, hardware,
  native rendering, Windows/Linux runtime, performance or crash-report proof.

The software checkpoint remains on this unmerged investigation branch. One
subsequently authorized [paired native attempt](../../hil/fixtures/runtime-progress-2026-10-18.md#native-connection-lifecycle-receipt--2026-10-19)
on2026-10-19 exported both files: opener137.283ms/port destructor55.040ms,
same-boot discovery/296frames/clean Stop. EN has a brief sampled disturbance
but UART-read progress continues across it; no reboot demonstrated. Waveform
covers the UART prefix, not the later Stop. Initial storage was unfinished;
subsequent Finish independently reopens Finalized2423records/296frames, clean
Stop/zero omissions. This verifies receipt collection and trace persistence
for this successful attempt, not a reproduced failure or demonstrated repair.
Offline comparison below is complete; no unchanged retry or firmware
restoration is authorized by this receipt.

### Offline serial-opening and reset-control analysis — 2026-10-19

Scope: read the real native/CLI composition, pinned dependency and existing
captures; no new serial/analyser open, OS settings query through a TTY,
reset, flash, pin assignment, timeout/policy change or speculative repair.

#### What the code establishes

- Native `start_guarded_v2_monitor` uses
  [guarded serial](../../crates/cansim-esp32-serial/src/session_v2_guarded.rs),
  which delegates to the same `open_serial_explicit` used by the
  [receive CLI](../../crates/cansim-esp32-serial/src/session_v2_rx.rs).
  Serial adapter source and Cargo.lock are unchanged since base886deb6.
  Different scheduling/process/history remain possible; CLI is not a separate
  reset-safe opener. Its earlier pass followed a watchdog reset.
- `cargo tree --locked --offline -p cansim-esp32-serial --depth 1` confirms
  serialport4.10.1. Inspection of that exact installed crate: builder defaults
  to8N1, no hardware flow control, exclusive access and `dtr_on_open=None`.
  Cansim overrides only endpoint/115200baud and50ms read timeout. It never
  explicitly writes DTR/RTS in this path; adding `preserve_dtr_on_open()` would
  restate the current default, not demonstrate a repair.
- POSIX `TTYPort::open`: OS open -> exclusive locks -> raw/CLOCAL settings
  application/readback -> macOS TCIOFLUSH -> blocking mode -> final serial
  settings/IOSSIOSPEED -> optional DTR write. With None the final DTR write is
  skipped. There is no explicit HUPCL policy. These API operations can still
  interact with driver/bridge electrical behavior; source inspection is not
  measured DTR/RTS or EN/GPIO0 state. Do not call None an inactive-pin guarantee.
- Destruction removes exclusivity best-effort and closes the descriptor,
  without an explicit reset sequence or close retry. The measured55.040ms
  brackets this destructor, not an acknowledged device shutdown or cause.
- The [RX owner](../../crates/cansim-application/src/session_v2_rx.rs) opens
  before dispatch; its1.5s reply deadline is based on `first_dispatch`.
  Native setup also has an outer3s wall-clock guard including opening.
  The successful137.283ms opener does not consume the1.5s response window.
  A host deadline alone cannot explain independently observed gateway progress
  cessation and subsequent missing CAN ACKs. No timeout change is justified.

The original byte wrapper starts after OS open/settings/flush; the new companion
brackets the whole callback but has no shared atomic anchor with the waveform.
Earlier failed attempts lack that companion and an EN observation. Therefore
the failed opener's duration/control-line behavior cannot be reconstructed by
subtracting newer successful-run timestamps.

#### Compact fault-tree update

| Hypothesis | Supports / limits | Status and discriminator |
| --- | --- | --- |
| Native UI merely fails to display a valid reply | Failed waveform has exact requests at RX0 but zero TX0 edges, and progress/CAN behavior changes independently | Insufficient as sole explanation; existing wire evidence locates an upstream interruption |
| Port-opening/reset/boot-control disturbance | Failure partial marker starts82.115ms before first request; successful EN disturbances end~79.25/~79.51ms before request | Plausible timing association, not a common clock or causal proof; failed run lacks EN/GPIO0 |
| Gateway execution/peripheral/power/contact failure | Progress ceases and CAN acknowledgements disappear; a separate CLI capture contains a watchdog-reset banner | Still plausible; no exact blocked SDK call, reset cause or power/contact mechanism established |
| Deterministic failure on warm reconnect / host timeout too short | Later passes share one boot across epochs and~8h uptime; real reply timer starts after open | Deterministic claim contradicted; intermittent variants remain open |

Espressif documents that some USB-serial/OS paths can influence automatic
reset lines, and GPIO0 sampled at reset selects normal versus download boot:
[official boot-mode guidance](https://docs.espressif.com/projects/esptool/en/latest/esp32/advanced-topics/boot-mode-selection.html),
checked2026-10-19. This supports a mechanism to investigate, not the exact
reset circuit/population on these third-party boards. DTR/RTS were not probed;
do not infer their levels directly from EN or prescribe a capacitor/pin fix.

Next discriminator: verify an accessible GPIO0/BOOT contact for this actual
gateway, then separately agree power-off probe attachment and one bounded
EN+GPIO0+UART+progress recurrence observation. Do not guess a header position,
hot-attach, deliberately strap BOOT, force DTR/RTS, reflash or repeat until a
preferred outcome appears. If no failure recurs, report inconclusive cause.
No new software regression is claimed: current synthetic silence tests check
host handling, not this unobserved electrical/driver mechanism. Add the lowest
layer failing regression once an actual defect/mechanism is demonstrated.

**Operator warm reconnect passed without a waveform:** same boot as prior
native pass, epoch1Stopped -> Ready2,140 decoded evidence packets and matching
Stopped/next_sequence439. [Host-only receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#operator-warm-reconnect--host-evidence-only).
This contradicts deterministic post-Stop failure but does not explain the
intermittent silence. Traffic prefix is incomplete; do not claim finalized
reopen or EN observation. Stop unchanged retries. Host observability is now
implemented above: opener/port-drop timestamps, process/build identity and
explicit post-open byte-clock origin. No proved reset-policy fix or new
native/HIL acceptance follows from the log.

**EN-observed native pass:** operator added CH6/D5 to gateway EN and clicked one
Connect during a full30s capture.299frames/clean Stop and finalized trace
reopen PASS; EN briefly low40.5us before request but GPIO execution continues
and Ready uptime~80s, no application restart demonstrated at that pulse.
See the [six-channel receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#six-channel-native-acceptance--en-comparison).
This does not explain the failure lacking an EN observation. Operator confirmed
both ESPs were power-cycled after probe attachment, so this is a fresh-boot pass.
Future attachment must occur with target already powered off.
Next proposed discriminating condition
is one same-boot warm Connect after the observed Stop/Close, not a firmware
workaround or repeated reset/reconnect until passing. Diagnostic image remains.
Operator also confirmed both Finish actions, while flagging the Stop/Close/
trace-Finish/audit-Finish interaction as awkward. Record this for later UI
rework, not a new feature in this fault branch: propose a clearer end/save flow
while keeping source Stop, resource closure and each persistence outcome
distinguishable, with partial failures visible. No UI behavior changed here.

**Runtime paired recurrence:** the operator's fresh native Connect again timed
out, now with the diagnostic image. Full30s waveform has exact48 RX request
bytes and no TX edges; gateway progress disappears during an incomplete marker
about82ms before the first request. Later CTX pulses stop and derived CAN slots
are predominantly unacknowledged. Same-boot identity/reset cause not proved.
The [runtime receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#paired-native-failure-with-runtime-progress)
records full timing/hashes, uncertainty and compact hypotheses. No parser,
watchdog or reset-line repair justified yet. Next proposed discriminator is
EN/reset observation, not another unchanged Connect or blind reflash. The
initial idle-only coordination capture is separately labelled, not native proof.

The [single paired observation](../../hil/fixtures/native-handshake-paired-2026-10-18.md)
is now complete: full 30 seconds, three exact Discover requests on D1/RX0,
no transitions/reply on D0/TX0, same native deadline. Hardware owners released.
Next investigate gateway failure domains offline, not another unchanged run.

The user subsequently approved one CLI comparison. Its separately captured
10-second waveform shows a ROM `TG0WDT_SYS_RESET` before replies, then62 frames
and clean Stop. This is successful CLI reception **after a watchdog reset**,
not a same-state UI/CLI discriminator. No deliberate reset/reflash occurred.
The [same receipt](../../hil/fixtures/native-handshake-paired-2026-10-18.md#separately-authorized-cli-comparison)
retains original hashes, bootstrap framing warning and startup byte discrepancy.
Next analyze watchdog/blocked gateway execution offline, before more hardware.

The [local support-report slice](local-support-report.md) now implements
manual closed-attempt export with sanitized defaults and explicit sensitive
choices. Existing bounded serial diagnostics, closed receipts, trace files
and audit remain distinct evidence. There is still no general crash collector,
persisted attempt import, panic hook, OS dump integration or automatic upload.
The operator is away; software work opens no serial/analyser and does not
change firmware, wiring, watchdog/reset policy or the unresolved fault.

Accepted local-report scope, not telemetry:

- Identify schema, app build/dirty provenance, process instance, platform and
  selected attempt. Missing build/firmware identity stays explicitly unknown.
- Export structured connection/lifecycle errors and available bounded original
  diagnostics with limits/truncation, source closure and storage status.
- Distinguish handled failures, frontend errors, Rust panics and external/OS
  crashes. Later panic/error persistence is a separate acceptance step; no
  promise for hard kill, power loss or complete crash dumps.
- Default to sanitized metadata. Raw CAN/UART payloads, local paths, traces,
  audit and OS crash reports need explicit attachment/sharing choices. No
  environment dump, secrets collection, upload or network service by default.
- Create new output, cap report/attachment size, and report missing/failed
  attachments without losing the original error or claiming completeness.
- Export must not open/probe serial, issue protocol writes, clear faults,
  change authority, stop capture, or block its intake on disk work.

Producer/consumer boundaries and deterministic privacy/bounds/storage/lifecycle
evidence are recorded in the selected plan. The real native receipt/JSON/React
composition reuses existing diagnostics rather than a second serial logger.
Reporter acceptance does not fix this incident. Root cause remains open;
successful native receive evidence is recorded separately, not inferred from
this software-only export feature.

## Fresh-context fault-tree review — 2026-10-19

User requested an independent subagent FTA, then asked whether assumed faults
could be simulated. One fresh-context read-only review independently inspected
the failed raw waveform, actual firmware call order and the latest EN-only run.
No hardware or source mutation was performed by that review. Latest observation
is recorded in the [EN-only receipt](../../hil/fixtures/runtime-progress-2026-10-18.md#operator-return--en-only-observation--2026-10-19).

Top event: no valid Discover reply reaches the native owner by its deadline.

| Branch | Evidence and uncertainty | Discriminator |
| --- | --- | --- |
| Opening/closing disturbs reset, boot control, power or reference | Failed progress interruption precedes the first request by~82ms. Successful opens have EN disturbances~79..82ms before request. Failure lacks EN/GPIO0/supply measurements. Association, not proof of a reset mechanism. | A separately scoped open-only intervention could remove request bytes as a variable; secure GPIO0 and analogue EN/3V3 are needed for finer electrical claims. |
| Gateway execution, interrupt or peripheral stall, possibly observer interaction | Progress stops mid-marker; CAN behavior later changes; another run has a watchdog reset. That watchdog is not a reset receipt for this failure. Observer changes timing. | Preserve actual return/marker ordering; no invented blocked-call identification. A PC/crash receipt or electrical discriminator is still missing. |
| Reply/measurement path fault | Fragile probes/reference remain plausible. A single lost TX clip cannot alone explain changed progress and CAN lanes; shared-reference or multiple faults remain possible. | Distinguish missing marker observation from stopped firmware using independent reply/CAN behavior, not a marker alone. |

Important narrowing: last complete failed-run marker is step-entry4. Next
normal marker is alert-entry5, emitted before the alert SDK call. The partial
frame beginning6.910443875s has incomplete/complement-less bits; it cannot
establish that the alert SDK call, much less a UART read, was entered. Observer
failure itself deliberately disables further markers. An ordinary recognized
Source fault alone is also inadequate: its read-only Failed/Discover lane and
outer step/delay markers remain available.

UI-only reply loss, request payload initiating this pre-request interruption,
deterministic post-Stop failure and a host deadline alone are inadequate sole
explanations. Native versus CLI remains confounded by an intervening reset.
Generated diagnostic configuration confirms1000Hz ticks (1ms is not zero ticks),
5s task watchdog,300ms interrupt watchdog and no persisted core dump. Firmware
source is unchanged since deployed9a02947. These checks are not a hardware fix.

### Hypothesis-test proposal (subsequently implemented as software coverage)

Simulation is useful for distinguishing failure signatures and verifying safe
handling. Deliberately suppressing replies reproduces a timeout by construction;
that does not demonstrate what stopped the physical gateway.

Existing tests already cover a native silent peer, exact bounded retries,
uncertain/partial serial writes, actual-C Source-fault reporting, interrupted
SDK-read prefixes and GPIO observer failure in isolation. Do not duplicate those
tests or label them historical root-cause reproduction.

Selected composition, implemented in the software checkpoint below, with a
healthy near miss (not a historical hardware reproducer):

- Observer-only failure: actual marker producer stops, but gateway reply and
  capture policy continue. Missing pulses must not be classified as a CPU stall.
- Pre-request execution interruption: no fabricated successful return/parse/write
  receipt; host handling stays bounded and acquires no authority. Label the
  interruption synthetic; it is not real ESP scheduler or watchdog emulation.
- Recognized Source failure: actual firmware returns explicit Failed discovery,
  unlike a fully silent peer. Keep original failure and refusal of control.

Compare host bytes, completed/partial marker signature, scope/boot identity and
authority rather than the error string alone. CAN ACK/reset/supply behavior
cannot be honestly inferred from a portable fake. If several injected mechanisms
remain indistinguishable, document the missing observable instead of selecting
one cause. The subsequent user approval authorizes the software tests below,
not a production repair, open-only HIL run, control-line change or flash.

### Authorized software signature composition — 2026-10-19

User accepted continuing the proposed software work while deferring further
physical reproduction and BME280 integration. Implement test-only composition
of actual guarded ESP step, UART adapter, GPIO progress producer and portable
runtime. Fake external GPIO/UART/TWAI/time seams only. Cross the C-to-Rust
boundary with checked producer-generated bytes consumed by the real RX owner.
No production behavior, firmware profile, deadline, watchdog or UI change.

Acceptance: healthy near miss and GPIO-only error produce identical Idle
reports despite different marker signatures; interrupted pre-request marker
has no fictitious return/SDK admission/reply; Source fault produces Failed
without recovery or authority. Real host consumer distinguishes AwaitingReady,
explicit Failed and bounded silence, including fragmented reads. Existing
silent-peer/isolated observer tests remain; do not count this as HIL reproduction.

Evidence matrix: actual composed C producer verifies marker/output/state
invariants; fixture consistency prevents drift; real Rust RX owner asserts
observable state, original retained packets, bounded writes and closure. A
targeted review checks that fake seams do not replace the asserted interaction
and no synthetic scenario is presented as the electrical root cause. Run
focused C/Rust checks first, then full firmware host and workspace gates once.
The initially missing producer fixture should fail the consumer compilation;
that is missing coverage, not a newly discovered production defect.

User subsequently approved splitting the verified software outcome from the
unresolved incident. Integrate this tested tooling under normal gates while
issue #86 stays open; no unresolved mechanism is presented as a fix. UI starts
only after integration/main sync, not on a silently dependent branch. BME280
hardware is user-reported available for a later sensor demo, not connected or
integrated by this slice. Inventory and UI changes belong to the next clean track.

### Software composition checkpoint

Actual guarded step, UART adapter and GPIO producer now compose with the real
portable runtime in `h1_fault_signature_tests`; only external SDK/TWAI/time
seams are scripted. GPIO-return-error and synthetic execution interruption
share the partial alert-entry marker position, but only the latter stops UART
admission. A valid Source fault returns Failed without recovery/permission.
Checked actual-C bytes in `gateway-fault-signatures-v2.hex` are consumed by the
real Rust RX owner: Idle progresses to AwaitingReady, explicit Failed stops
before Start, silence has exactly bounded Discover retries/deadline. Three
fragment widths retain that distinction; closure is explicit, no Arm API used.

Missing-fixture compilation red (`/tmp/cansim-fault-signatures-red.log`) precedes
the producer/fixture addition; this proves absent coverage, not a production
bug. Focused C/fixture checks and Rust12scenario combinations PASS, firmware
host31/31 PASS (`/tmp/cansim-fault-signatures-host-full.log`). One targeted
completed-diff review PASS for real-producer/consumer composition, observer
noninterference, authority and honest synthetic scope. No P1/P2 findings.
Final integration gates PASS: workspace631Rusttests/240Markdownfiles
(`/tmp/cansim-diagnostics-integration-core.log`), native78tests and all-target
strictClippy (`/tmp/cansim-diagnostics-integration-native.log`,
`/tmp/cansim-diagnostics-integration-clippy.log`), referenceNode24.21.0/npm11.19.0
clean install/build/frontend aggregate (`/tmp/cansim-diagnostics-integration-*.log`).
Documentation receipts after those checks need only Markdown/diff validation;
code and integration base886deb6 are unchanged. No fresh native visual,
Windows/Linux runtime, representative load or hardware repair proof follows.
No further physical action, production behavior change or root-cause closure.
