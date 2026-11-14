> Historical snapshot retained on 2026-11-15. Status, ordering, branch names
> and permissions below describe earlier checkpoints, not current readiness.
> Resume from [current-work.md](current-work.md); no historical bench record grants hardware authority.
> Open backlog items are preserved, not implicitly completed or cancelled.

<!-- Preserved snapshot begins -->

# Current work — compact working document

## Optional Tickets and packaged AI workflow — 2026-11-14

PR170 merged the reworked default workbench at `7f25661`. Active branch
`codex/jira-cloud-ticket-foundation` in `cansim-c5-fd-reference` integrates that
main with optional Tickets and the executable-embedded MCP workflow guide.
Core check (392 docs), native156 tests/strict lint/build and frontend checks
passed; the obsolete two-tab expectation was corrected and its entire suite
rechecked. Bounded reviews closed. No hardware or live Jira.

Native acceptance completed 2026-11-15 on `499c7c4`: owned Jira example, local
draft, retained inputs across navigation and stale-preview clearing all passed.
Delivery receipt: [PR171](https://github.com/floewald/cansim/pull/171), with only
documentation after that tested code. See
[the Jira plan](jira-cloud-ticket-foundation.md). No further implementation is
pending in this slice. The next live-Jira step is JIRA2 (site/auth choice and
production HTTP transport); native accessibility snapshot omissions are
`UI-A11Y-TICKETS`. Installer packaging/registration and real user reviews remain
separate acceptance work. Check GitHub merge state and synchronize main before
starting the next bounded slice; do not repeat unchanged completed gates.

## Workbench integration — 2026-11-14

The [integration plan](workbench-main-integration.md) records verified code
9102693 over main570baa5: combined core check, native155 tests (153 first pass
plus two regenerated producer-fixture rechecks), native strict lint, reference
frontend build/aggregate and native virtual Door walkthrough. User authorizes
GitHub merge completed as PR170/main7f25661. Normal native launch now uses the engineering Bench/Run entry;
legacy tools remain explicit. Next: synchronize main after merge, then resume
preserved Jira code in the C5 worktree and integrate optional Tickets plus
binary-embedded AI workflow discovery. No hardware or live Jira action.

## Configured engineering bench and HIL preparation — 2026-11-05

Local implementation fa8486c includes the
[configured measurement](configured-measurement-preparation.md). Normal Run,
CLI and isolated MCP can exercise configured classic-CAN nodes, a public
authenticated Door example and receiver decisions. The
[walkthrough](../user-guide/engineering-bench-preparation.md) covers the
portable Python/ARXML project and offline FD/LIN rehearsals. Physical C5
capture preparation lives on the separate C5 reference branch. Hardware
acceptance and active two-board transmit remain open.

## Mac bench node authoring — 2026-11-05

Continue the existing Mac UI worktree at `b4fdecc` with the
[node authoring slice](bench-node-network-check.md). Implemented at `9b79dc2`: add extra CAN
participants to a saved project and explicitly test their one-shot traffic
in an isolated virtual network. The native app reopened the Body CAN walkthrough
and confirmed that its listener received both frames. The ordinary servo measurement keeps its own
bounded motor profile. The [Mac queue](../backlog.md) records the session-limit
repair, matrix binding, normal-run node behavior and Python-driven tests.

## Fresh workbench UI experiment — 2026-11-01

The user requested a fresh UI trial because the previous shell remained too
cluttered. `codex/workbench-reset` starts independently from synchronized main
`b077bdb` (PR #145 already merged), in `cansim-workbench-reset`. It does not build
on the separate unmerged `codex/dockview-virtual-tracer` experiment. Preserve
both that worktree and all primary/HIL user changes.

The user authorized the [engineering usability batch](workbench-engineering-usability.md)
after `a439bcd`: contextual chart settings, richer explicit-send Python panels,
source-folder access and read-only saved recording review. Implementation and
core/frontend/native software gates now pass, including135 native tests. No
additional permanent navigation or hardware work. Final native visual checks
are pending because the Mac locked; an unlock request is outstanding. The
[batch checkpoint](workbench-engineering-usability.md#remaining-acceptance-and-exact-resume-action)
records the exact rebuild/relaunch walkthrough. This remains a local trial with
no push/merge permission.

After `112740a`, the related Python round-trip slice adds Project → Configuration
source → Import JSON: bounded generated v2 definitions are previewed then
explicitly applied to the draft. Topology/gateway stay intact; imported setup
and panel replace the draft fields and clear the optional virtual cycle.
The same inert composition is available through `cansim_servo_bench_prepare`.
No Python execution, source-folder link, active-run mutation or hardware access.
See the [round-trip guide](../user-guide/workbench-reset.md#edit-python-and-bring-it-back-into-the-workbench)
and the slice evidence in the concept plan. Full user workflow review is pending;
the user is unavailable to test it today. No push/merge approval applies.

The [servo cycle concept](servo-workbench-cycle.md) extends the verified
`014f0b2` tracer into a complete workflow at `f0e668c`. User review then selected
Bench → Run, with Edit panel inside Run, a persistent Project menu, expandable
node/message values and a read-only current-draft Python/JSON source view.
The related interface-list clipping repair uses nonshrinking, wrapping rows.
Additional ECUs, per-participant physical/simulated behavior and diagnostic
stubs are later general-bench work, not capabilities of this motor profile.
Refinement verification passed: native navigation/source/message walkthrough,
synthetic long-interface rendering in both themes, real Python-generation
round-trip, reference frontend build/full regressions, docs and diff checks.
No new Rust-owner or physical behavior was introduced or exercised.
The user selected panel-driven target
commands; a continuous physical sender is not in scope. The project owns the
gateway wizard binding, fixed CAN topology positions, typed panel and virtual
rehearsal setting. Native project versions and read-only MCP preparation share
strict application validation. Physical Run uses the existing guarded owner,
pre-Arm copied bindings and neutral-first powered policy, with exact endpoint,
network, provider/channel/bitrate checks. No legacy tool view is embedded.

Core check, 131 native desktop tests, desktop Clippy, frontend build and full
frontend regressions passed. The native walkthrough verified wizard, topology,
panel editing/reordering, saved versions, edited virtual targets, chart/raw
selection and Stop/Save; physical review was cancelled with no attempts created.
A final unreliable pane-tab drag was replaced with pointer-based docking;
native grouping, splitting and retained layout checks then passed. The targeted
identity/uncertainty review found two gaps, addressed with full gateway binding
checks and explicit closed-session reconciliation after uncertain Start.
See the [launch and workflow guide](../user-guide/workbench-reset.md). No physical
hardware access, flash or servo motion was performed or authorized by this UI
work. No push/merge approval applies to this trial; preserve other worktrees.
The historical handoffs below are not new hardware permission.


## Testable ticket and interoperability priorities — 2026-11-14

Base `9bbc82d`, branch `codex/ticket-interoperability-priorities`. Docs-only
clarification: owned [LOCAL-001](ticket-001-status-timeout.md), local-first
ticket runner, optional native Jira, bidirectional native interchange and broad
AI capabilities with separate hardware grants. Correct the stale L2 status.
Acceptance: a ticket with falsifiable failure/pass/near-miss/inconclusive cases;
explicit autonomous versus joint acceptance order; format losses and current
implementation limits; valid links and whitespace. AI/API impact: no product
capability change in this documentation slice; future slices require shared
application/UI/MCP coverage. No hardware or external ticket action.
Next implementation: LOCAL-001 behavior/scenario-to-report tracer using the
existing virtual engine and supported ARXML, with a reviewed deep-lane plan.
C5 UI/MCP work remains pending but is not an offline-ticket prerequisite.
Validation: documentation gate (365 Markdown files) and diff checks passed;
no executable regression, Jira adapter or interchange implementation is claimed.

## Workspace AI policy decision — 2026-11-14

PR159 is integrated at `9c107cc`. The user resolved grant lifetime as a
[workspace-selectable policy](../architecture/workspace-automation-policy.md):
read-only default, one-capture approval or selected-channel access until revoked.
Persist policy, never live authority; opening a workspace grants nothing.
[Ticket reproduction](ticket-reproduction-workflow.md) is a named follow-up using
ARXML plus explicit stimuli, timing, assertions and original evidence. This is
approved direction, not an implemented workspace setting or ticket runner. Next
is the integrated C5 workspace definition/owner, settings and shared UI/MCP
receive path; no remaining grant-lifetime decision or new HIL permission.
The decision-contract diff passed bounded independent review and docs validation.

## Native FD configuration — 2026-11-14

PR158 is merged at `7939bc3`, matching the verified tree. Active
`codex/c5-native-fd-configuration` follows the
[native FD configuration plan](c5-native-fd-configuration.md). Preserve both
rates in native/editor/storage and refuse C5 from the legacy Classic connection.
Red/green regressions, bounded review, 131 native tests/strict lint and reference
frontend build/aggregate pass. Integrate, then await the pending AI physical
grant-lifetime choice before capture UI/MCP activation. No hardware action in
this slice. C5 remains unavailable from the legacy Classic Connect route.

## Configured C5 receive provider — 2026-11-14

PR157 is integrated; physical twenty-frame proof and decoder caveat are recorded.
Active `codex/c5-configured-receive-provider` follows the
[configured provider plan](c5-configured-receive-provider.md): FD-aware immutable
intent and exact selected C5 start through the existing shared worker. Focused
profile/selection/SDK/archive tests, bounded review and full core/docs gate pass.
Integrate this slice, then preserve FD configuration through native storage/UI.
AI physical-capture grant lifetime is a pending product choice; no hardware or
product UI/API activation yet.

## C5 wire3 physical tracer — 2026-11-14

Active `codex/c5-wire3-first-capture`, synchronized base `997adf8` (PR156).
The [physical receipt plan/result](c5-wire3-first-capture.md) now records one
measured twenty-frame FD64 pass: exact ECU-audit/host-archive payload equality,
confirmed Stop and strict reopen. Both prepared images flashed with verified
writes; no repeated burst/reset after the run. Both serial ports are released.
An original sigrok CRC-delimiter/NACK warning was traced offline to its Classic
stuffing logic inside the FD CRC field; raw ACK pulses and a temporary decoder
copy corroborate the label shift. Original warning retained; no independent
CRC validation or installed decoder repair claimed. Finish bounded evidence
review/docs and integrate, then shared native/AI C5 capture-provider work. No
new hardware mutation is required for that software implementation.

## C5 wire3 commissioning command — 2026-11-14

PR155 merged at `ae7e1f0`, matching verified `186b52f`. Active branch
`codex/c5-wire3-commissioning` follows the
[commissioning plan](c5-wire3-commissioning.md): a finite structured demo/physical
capture entry point using the shared owner. Five focused tests, actual CLI
demo/inspect, strict lint and bounded review pass. Full core formatting/lint/tests
pass; its documentation-link failure was repaired and the docs gate passes.
Both firmware builds match prior verified hashes; a source/image manifest is
prepared under ignored `target/c5-fd-reference/commissioning-wire3-20261114/`.
Current bridge ports are present and no owner was reported. Operator bench-state
confirmation is pending before flash and one 20-frame proof; no hardware action
has run. Integrate the software slice while waiting. Product native Run/MCP
provider integration remains pending.

## C5 shared background receive — 2026-11-14

PR154 merged at `5e24a4d`; synchronized main tree matches reviewed `123df5e`.
Active `codex/c5-background-receive` follows the
[shared background plan](c5-background-receive.md): non-blocking source lifecycle,
passive status/pages and independent finite archive export. Nine background
regressions, fourteen owner tests, strict lint/docs and review closure pass.
Full core gate passes; integrate this slice. Native/UI/API composition follows this shared
boundary. No hardware or firmware changes.

## C5 finite ECU telemetry — 2026-11-14

PR153 merged at `5ede414`; synchronized tree matches `8a82f12` (only test-harness
whitespace after the verified implementation). Active branch
`codex/c5-finite-ecu-telemetry` follows the
[finite fixture plan](c5-finite-ecu-telemetry.md). Build an explicitly started
bounded FD64 ECU source and durable authorization helper: 39 CTests, 19 actual
SDK fake cases, 10 host tests, four profile tests, pinned cross-build and bounded
review and final core/docs gates pass. Integrate this verified slice, then shared host
background/UI/API integration. No new flash or physical action.

## C5 SDK receive binding — 2026-11-14

PR152 merged at `439612b`; its tree matches reviewed `e07b4c6`.
Active `codex/c5-wire3-sdk-receive` follows the
[SDK binding plan](c5-wire3-sdk-receive.md): explicit inactive-at-boot gateway
profile, supervised controller worker and full wire3 capture. Sixteen actual
SDK-binding fake scenarios (ASan/UBSan), fourteen Rust owner tests, three profile
tests, pinned cross-build, bounded review and the full core gate pass. Integrate
this verified slice next. No flash or HIL; finite ECU telemetry and common
background/UI/API integration follow.

## C5 portable receive runtime — 2026-11-14

PR151 merged at `d1f98f4`; synchronized tree matches reviewed `04e8708`.
Active branch `codex/c5-fd-receive-runtime` follows the
[portable runtime plan](c5-fd-receive-runtime.md). Next is the portable firmware
owner and real C-to-Rust receipt composition: 37 CTests, 13 Rust owner tests,
ASan/UBSan, bounded review and the full core gate pass. Integrate this slice,
then SDK and shared background integration. No new physical action; deployed images remain the bench reference.

## C5 telemetry-first integration — 2026-11-14

PR150 is merged at `a260a8c`. The user accepted telemetry/recording first and
autonomous implementation through routine ordering choices. Active branch
`codex/c5-fd-recorded-receive` follows the [recorded receive plan](c5-fd-recorded-receive.md):
bounded shared owner, serial profile and offline receipt persistence first.
No hardware action; deployed C5 firmware remains the one-shot bench reference.
Twelve owner/archive regressions, the serial boundary test, bounded review,
strict lint and the full core gate pass. Integration is next, then the matching
portable firmware runtime. Product UI/MCP, continuous recording and the SDK
binding remain pending.

## C5 receive admission — 2026-11-14

PR149 is merged. The [admission slice](c5-fd-receive-admission.md) validates
selected FD profile, capture scope and ordering using pure state transitions.
Eleven focused tests, bounded review and the full core gate pass. No hardware
change. Next workspace choice is pending: periodic telemetry first or fixed
request/reply. Runtime, recording and desktop/MCP integration remain open.

## C5 FD session grammar — 2026-11-14

PR148 merged at `c3f584e`. The [session grammar plan](c5-fd-session-grammar.md)
continues the product receive integration batch with pure wire3 control payloads
and shared FD capabilities. Its 35 C tests, C/Rust composition, sanitizer, review
and core gate pass. No firmware or hardware change. Receive admission,
shared runtime, recording, desktop and MCP integration remain pending.

## C5 product receive transport — 2026-11-14

PR147 is merged at `0a1baf2`. The [wire 3.0 plan](c5-fd-wire-v3.md)
records a verified bounded codec slice from synchronized main: full FD payloads,
explicit version selection and C/Rust composition evidence. No new hardware run
or product session admission is implied. All 33 portable C tests, Rust composition
tests, bounded review and core gate pass. Next is wire3 session-control grammar,
then the shared C5 receive owner.

## C5 first physical FD exchange — 2026-11-14

On `codex/c5-fd-reference`, the separate audited bench profile has now flashed
both new C5 boards and completed one independently captured request/reply at
500k/2M. The [bench guide](../../hil/firmware/c5-fd-reference/bench/README.md)
records ports/pins, image hashes, startup-intake correction, offline checks,
measured result and non-claims. Both sessions reported CLOSED/revoked with no
controller errors; no further physical run is authorized by this handoff.
The product Run/MCP C5 transport remains unimplemented. LIN remains software-only.
The older Classic CAN fault remains unresolved. Continue with a shared C5
transport/session provider after integrating this bounded reference slice.

## C5 FD and LIN capture preparation — 2026-11-05

The [two-board handoff](../../hil/docs/c5-fd-lin-preparation.md) covers
public host fixtures, build-only inactive roles, optional receive-only
monitors and offline capture readers. The active FD policy is fake-only.
Both physical two-board exchanges and any deployment remain pending.

## C5 reference firmware — 2026-11-05

The [six-item C5 firmware plan](c5-fd-reference.md) has its own independent
worktree from synchronized main b077bdb. The gateway and ECU roles share a
synthetic FD codec with a host rehearsal. The [operator guide](../../hil/firmware/c5-fd-reference/README.md)
covers expected modes and the pending hardware checks.
The Mac workbench plan and wide ARXML importer live separately on
`codex/arxml-fd-matrix` at e48ae61.

## Disconnected-servo policy wording — 2026-10-31

On `codex/clarify-disconnected-actuator`, clarify the existing UI declaration:
the default requires a physically disconnected and unpowered servo, not merely
an unpowered attached one. A red-first component regression covers the label
and visible unsupported-case explanation. This is presentation/documentation
only: native requests, authority and AI/API operations are unchanged. A true
attached-but-unpowered monitor-only policy is deferred until its control
restrictions are enforced and tested in the native owner; no HIL is implied.

## Current integration — Rust gateway diagnostics, 2026-10-31

The user chose to pause the unresolved intermittent CAN-alert/watchdog
investigation, retain diagnostics, and integrate the experimental Rust
gateway work after review and current-main verification. Neither the physical
root cause nor reliable reproduction has been established; keep the existing
fault latch and do not claim production readiness. The latest local native
failure, a later healthy gateway startup, and an analyser disconnect are
recorded in ignored HIL artifacts. Both ESPs were last reported powered and
the servo disconnected and unpowered. Fresh HIL preflight and authority remain
mandatory; this handoff authorizes no hardware action.

The sections below preserve concurrent software and hardware checkpoints;
their old active-branch, device-state and permission statements are historical,
not the current integration decision. Consult Git for the actual merged state.

Updated: 2026-10-28. Inspect Git before acting. This is not hardware permission.

## CAN-alert and watchdog investigation — 2026-10-31

[Offline stream feasibility](gateway-live-stream-feasibility.md) now includes
a bounded stdin receipt reader and successful real sigrok file replay. This is
not live timing or phase targeting. Live use is blocked until the analyser
process is explicitly supervised and bounded cleanup is verified. Desktop and
diagnostic harness share the serial opener, but differ in retry, capture
duration and desktop recording/audit lifecycles; no observed difference proves
the reported failure's cause. User now says they use the same UI flow that the
agent opens. A native UI receive-only opening with analyser is a candidate to
compare with the harness; fresh bench/ownership and Mac-unlock confirmation are
pending. No live timing or physical action is authorized by this checkpoint.

The authorized 20-opening launch-delay pilot passed 20/20 (737 frames); no
fault or selected D4/D3-low overlap was observed. Requested 0–97 ms delays
yielded 147.709–228.929 ms from delay-start event to post-Popen event, which
includes checks/scheduling and is not port-open time or a phase measurement.
Nearest D4-low samples were 8.4505 ms before and 6.8775 ms after selected EN
intervals (different attempts). This pilot does not demonstrate phase targeting
or frame absence and did not test the suspected exposure. No flash, ECU serial
access or motor command. [Plan](gateway-en-can-phase-analysis.md); local receipt
`hil/artifacts/ecu-txd-timing-pilot-20261031/run.md`. Next needs an improved
timing/clock-anchor design and discussion; do not claim a root cause.

The [timing-variation pilot](gateway-en-can-phase-analysis.md#timing-variation-pilot--authorized-preparation)
adds a reviewed deterministic launch-delay schedule, keeping original readiness,
ownership and first-fault stops. Host tests pass; this varies host timing only,
not measured ECU phase. Up to 20 HIL attempts were requested with the same
wiring/firmware and servo off; actual waveform evidence remains to be recorded.

The gateway starts its 500k normal-mode CAN controller at firmware startup,
before a capture session; desktop connection does not itself call CAN start.
Its BUS_ERROR alert policy latches Source even when the bus might recover.
The [offline phase checkpoint](gateway-en-can-phase-analysis.md) found no
D4/D3 low samples during the selected EN-low interval in 221 new-probe runs;
the nearest preceding/subsequent ECU-TX lows were 261/672.5 us away. These
are digital samples, not complete-frame or analog proof. Current buffered
analyser readiness cannot support claimed live phase targeting. Physical
experimentation and policy changes remain separate, unproven work.

With D4 moved to ECU6 D21/CTX, a manual gateway-EN startup capture cleared D7
and showed D6 heartbeat for the remaining ~49.47 s; it did not reproduce the
fault. Then one pilot, 20 openings and 200 follow-up openings all passed
(221 total, 8104 reported frames). For every capture, the overlap tool's first
qualifying EN-low interval had zero CAN-RX-low samples. Thus this series has
no exposure to the specific selected overlap in the old failed capture; it is
not a controlled causal test or a fix. A clean 0x101 reference supports the
expected ECU-TX/gateway-ACK sequence, within 2 MHz fixed-phase limitations.
Local receipt: `hil/artifacts/ecu-txd-followup-20261031/run.md`. Next, design
a predeclared phase comparison with exposed/unexposed cases; a physical run
needs separately scoped preflight/authorization, not an automatic retry.

After operator power-off move of D4 to ECU6 D21/CTX, a 2-second passive
capture had 1,036 D4 edges, while D7 failure marker and D6 heartbeat were
continuously high under the declared mapping. One authorized schema3 first-fault
query returned CanAlert/Alerts `0x200`, device time 5,044,875 us, capture
epoch 0 and unavailable CAN status. This fault was recorded before a capture
session on the reported boot, not necessarily before physical USB port opening:
the opening might reset the board and the intended concurrent analyser trace
did not capture UART activity, so boot continuity is unknown. No watchdog
reset is established. Local raw evidence and limits:
`hil/artifacts/ecu-txd-passive-20261031/run.md`. No reflash or retry followed.

Offline screening of attempts1–54 using `hil/host/analyser_overlap.py` found
D3 high during the first sustained D5 EN-low interval in all 53 accepted
attempts and D3 low during 154 of 198 EN-low samples in failed attempt54.
This retrospective same-bench observation is not a causal or independent
probability claim; see [diagnosis](gateway-can-watchdog-diagnosis.md).

Independent offline decode of attempt54 identifies the affected frame as ID
0x101/DLC8 and a recessive ACK slot immediately followed by a dominant bit,
consistent with a sender's ACK-error flag; gateway TX follows one bit later.
ECU transmission and cause of missing ACK remain unproven: ECU TX was not
captured and decoder did not independently establish CRC validity. ESP32 v1.0
has documented RX errata; the saved sdkconfig enables relevant workarounds,
but the observed ACK anomaly does not establish their trigger. Next candidate:
separately preflight measuring ECU TX together with gateway TX/RX/EN; this
requires a powered-down analyser lead move and explicit HIL procedure.

The [ECU TXD capture plan](gateway-ecu-txd-capture.md) and host harness support
an explicitly selected D4 ECU-TXD role, with edge checks, role-labelled results
and unchanged default GPIO33 mapping. The mapping and overlap checks have
targeted review and focused tests; they do not prove physical probe identity.
Lead movement and a new opening require a powered-down wiring procedure and
fresh scoped HIL preflight; the current failed evidence remains preserved.

Read-only reanalysis of saved attempt54 found D2 (gateway GPIO21 TX) went low
one nominal 500 kbit/s bit after the decoded invalid D3 RX ACK delimiter, for
six nominal bit times. This is consistent with an active controller error
flag, not proof of the physical disturbance or EN causality. No firmware or
hardware changes were needed; exact samples and limits are in the diagnosis.

User requests separate, evidence-led CAN policy and watchdog investigation.
See [diagnosis](gateway-can-watchdog-diagnosis.md). In the saved attempt54,
GPIO32 asserted 73.195 ms before the first decoded host UART request byte;
the port-open/control-line timing remains unknown. Current firmware latches
BUS_ERROR and stops normal CAN capture/dispatch, but its diagnostic UART can
respond. A transient bus error does not prove bus-off; controller counters were
unavailable. Review policy and offline captures before proposing any further
physical experiment. No firmware policy change or hardware action in this slice.

## GPIO33 marker comparison — 2026-10-31

Authorized gateway-only source-bound `3af2457` flash verified all image hashes;
esptool warned about its 41.01 MHz UART-derived crystal estimate (normalized
40 MHz). One pilot passed, then campaign attempt54 stopped after 53 passes.
Same-owner first fault is CAN alert 0x204 (BUS_ERROR | RX_DATA), Alerts stage;
the firmware deliberately latches this and disables GPIO26. Offline D3 CAN RX
decode finds an invalid ACK delimiter near an EN digital dip, followed about
5 ms later by GPIO32 failure high; causality and analog voltages unknown. No
recognized UART watchdog text was decoded. Original evidence and precise
limits: `hil/artifacts/no-driver-marker-ab-3af2457-20261031/run.md`. This is a
concrete CAN-alert failure, not proof of the earlier watchdog's cause. Stop:
no additional serial opening, reset, flash or retry from this receipt.

User requests another single-variable diagnostic comparison and tracking
timing statistics. [Plan](gateway-driver-marker-comparison.md): restore full
RTC progress and disable GPIO33 driver-call toggles while preserving UART,
GPIO26 and GPIO32 checks. Offline preparation, a source-bound build and
explicitly scoped HIL preflight were completed. Focused host and
firmware tests, standalone clippy, development cross-build and sdkconfig
comparison and core check pass; targeted D4-high refusal finding was closed.
The latest physical result and installed image are recorded immediately above.

## RTC progress-write comparison — 2026-10-31

After fresh user confirmation and approval, source-bound `92c97ee` was
flashed to gateway0001 (expected MAC; three hashes verified). One receive-only
pilot passed; then the campaign reached 200/200 passes in 3381.90 s with 7304
observed frames and no detected marker or recognized reset signature. Servo
power was OFF; no motor command, ECU port access, cleanup or restoration.
The failure-only image remained installed until the later GPIO33 comparison.
Receipt and timing-count differences:
`hil/artifacts/failure-only-ab-92c97ee-20261031/run.md`. Both this and the
earlier console-on/full RTC 200-pass run do not establish root cause or a fix;
captures have gaps and missing routine RTC stages are intentional. A new HIL
experiment needs fresh preflight and authority.

User requested restoring the panic console and removing a different diagnostic
layer. [Comparison plan](gateway-failure-only-comparison.md) selects routine
RTC progress writes while retaining handled-failure writes and external pins.
Offline focused tests, targeted review, development cross-build, sdkconfig
comparison, standalone tests/clippy and core `cargo xtask check` pass. The
source-bound build and approved HIL run are recorded above; no historical
receipt implies current bench readiness.

## Console A/B preparation — 2026-10-31

Under fresh user authorization, the preserved console-off `35cb8f4` image was
flashed to gateway0001 with all three flash hashes verified. One receive-only
pilot passed, then the comparison reached 200/200 passes in 3382.71 s,
with 7333 observed frames and no recognized UART reset signature or failure
marker. Both profiles used the same host UART scan (`a0bdf53`). Servo power
was confirmed OFF; no motor command or ECU port access. Receipt and limits:
`hil/artifacts/console-off-ab-a0bdf53-20261031/run.md`. The console-off image
remained installed until the later GPIO33 comparison; no restoration or cleanup
was performed at that checkpoint. Neither 200-pass
run proves the fault is fixed or excludes instrumentation/timing effects;
capture has gaps. A new experiment requires its own preflight and authority.

User requested stepwise diagnostic removal, starting with only the UART panic
console. [Comparison plan](gateway-console-comparison.md): retain R6
GPIO/RTC diagnostics and watchdog settings; apply the same UART signature
scanner to both profiles. Offline host tests and targeted review passed; see
the plan and current Git for final gate and physical-run status. Image
`35cb8f4` is the preserved console-off candidate; `d86dacf` is the console-on
image with the 200-attempt prior run. No changes to either image or hardware
are authorized merely by the prepared plan. Obtain fresh bench confirmation
before any flash/open/capture and stop on detected failure.

## Panic-UART diagnostic preparation — 2026-10-31

The user authorized and confirmed the physical setup. Gateway0001 was flashed
with source-bound `d86dacf`, verified MAC and all flash hashes. One pilot
passed; the bounded receive-only campaign then reached its 200-attempt limit
with 200 passes over 3382.28 s (56 min 22 s), 7360 observed frames, complete
analyser segments and no recognized reset/panic signature. Servo supply was
confirmed off. No motor command or ECU port access. Original local receipt:
`hil/artifacts/panic-uart-hour-d86dacf-20261031/run.md`. Coverage is segmented;
unknown/unprinted panic, inter-segment failures, timing changes and historical
root cause remain unproven. No cleanup or post-campaign opening was performed.

User requested a non-JTAG crash-reporting profile followed by a bounded
one-hour campaign. [Preparation and limits](gateway-panic-uart-diagnostic.md):
separate UART0 panic-console build; source-bound validation and a fresh
single-shot pilot precede any hour-long run. A successful build is not HIL
acceptance. Fresh gateway/ECU roles, isolated CAN/shared ground/termination,
servo power OFF, analyser mapping and port ownership must be confirmed before
any physical operation. No historical evidence grants flash or run permission.

In the previous pilot the first EN low began at 2.176839 s and TG1 watchdog
boot text began at 3.0763595 s, about 899.5 ms later. This is consistent with,
but does not prove, the configured 300 ms + 600 ms interrupt-watchdog stages;
last watchdog feed and exact reset instant were not measured. GPIO32 and GPIO33
went high together immediately before the boot text, so neither level alone
proves a deliberate firmware failure marker. OpenOCD may suppress watchdogs
when halted; debugger runs cannot be substituted for normal watchdog evidence.

## Fault-latch image pilot — 2026-10-29

Explicitly approved one-shot gateway flash and receive-only analyser pilot used
source-bound `35cb8f4` on gateway MAC `08:3a:f2:b5:81:68`. The opening failed
with zero frames and no same-owner fault reply. Original paired UART evidence
contains two boot messages: `TG1WDT_SYS_RESET`, followed about 7.76 s later
by `RTCWDT_RTC_RESET`; GPIO26 resumed toggling later in the capture. Omitting
the optional CAN status call did not make the fault query succeed. Root cause
and the relationship to earlier incidents remain unknown. The full ignored
receipt is `hil/artifacts/fault-latch-pilot-35cb8f4-20261029/run.md`.
One separately approved schema3 query then returned current reset reason 7,
raw CPU0 16/CPU1 14, no current first fault, and a Valid retained breadcrumb
stage60 Entered, sequence40339, software time21797149 us. Stage60 precedes a
FreeRTOS delay; retained data can predate the immediately previous boot and
does not prove where either watchdog originated. No paired capture accompanied
the query; opening can itself disturb the target. No further query or reset is
authorized by these records.

## R6 fault and offline reporting repair — 2026-10-29

The source-bound R6 image was flashed under explicit approval. Its subsequent
one-shot receive-only attempt failed with no gateway frames or fault reply.
GPIO33 stopped high before GPIO32 asserted; both stayed high in later passive
captures. EN had a short digital-level dip, which does not establish cause.
Original evidence: `hil/artifacts/r6-rx-pilot-1793254244814/attempt-0001/`.
That failed state was later replaced by the authorized pilot above; don't reset,
re-open or flash without new physical preflight and authorization. Servo power
was OFF.

[Fault-latch repair](gateway-fault-latch-before-status.md) is an offline
checkpoint: avoid optional CAN status sampling on the handled-failure path,
which could otherwise prevent the first report from being latched. This does
not establish that status sampling caused the incident. Review, build and HIL
acceptance are separate; refer to the plan and current Git for completion.

## R6 diagnostic preparation — 2026-10-29

Campaign attempt74 stopped after73 passes. One approved R5 query returned
ESP_RST_WDT=7 with valid last instrumented boot matching attempt73, stage10
Entered; raw watchdog source and causal mechanism unknown. Complete waveform
shows GPIO33 HIGH about12.8s until capture end, and recovery in a later passive
capture. Evidence remains ignored in `hil/artifacts/r5-fault74-query-20261029-XZufdi/`.
The [R6 diagnostics](gateway-r6-uart-reset-diagnostics.md) add raw ROM reset
reasons and UART nonblocking/wait substage distinction. The offline feature,
schema3, CLI, campaign support, compatibility tests, review and source-bound
build completed before the explicitly approved pilot described above. Old R5
may reject new retained substage records after rollback.

## R5 first deployment and marker check — 2026-10-28

One initial flash attempt failed at download-mode sync. A later user-approved
gateway EN recovery produced a resumed GPIO26 heartbeat. One further explicitly
requested flash succeeded on gateway MAC `08:3a:f2:b5:81:68`; all three written
image hashes verified. The concurrent analyser capture ended early (13.23M of
90M samples). A subsequent five-second passive capture shows GPIO26 toggling,
GPIO33 activity on D4/blue, and GPIO32 low on D7/purple. The operator corrected
the previously reversed GPIO32/33 mapping. This does not test the GPIO32 fault
assertion, validate long captures or explain the failed flash/historical fault.
Servo supply OFF; ECU not accessed. Detailed local receipt and waveforms:
`hil/artifacts/r5-pin-check-20261028-qY2i9b/run.md` (ignored). The
[campaign preparation](gateway-r5-campaign.md) adds the R5 observer and bounded
segmented supervisor with offline composition, loss/heartbeat/first-failure
checks and targeted review. No campaign has run; a short separately approved
HIL pilot is needed before the hour-long run. GPIO-only failures found after
port closure cannot obtain a same-open diagnostic report.

## R5 diagnostics — offline verified 2026-10-28

User authorizes expanded diagnostics/offline tests after the paired opening.
Resume existing branch; [R5 scope and evidence](gateway-r5-diagnostic-breadcrumbs.md).
Same-owner runtime-failure retrieval, validated RTC retained breadcrumbs/reset
reason and opt-in GPIO32/33 markers are implemented and offline tested.
Core801, native112 plus JSON test, standalone52, frontend, review and guarded
diagnostic development cross-build pass. Hardware behavior and silence timeout
remain unproven. Source-bound build follows the verified commit; inspect its
local receipt. No flash/reset/opening,
campaign, control or HIL change. Installed R4 unchanged; ESPs/analyser remain
powered,servo OFF,ports released,owned app/server closed; user1420 server intact.
Latest paired run:40M/2MHz samples,48frames/cleanStop,UART112write/4422read bytes
exact-match; EN digital LOW39us without heartbeat interruption. Not a fault
reproducer or proof of cause. Ignored receipt:
`hil/artifacts/r4c-paired-opening-20261028-WcZF57/run.md`.

## Main reintegration and HIL setup — latest 2026-10-28

User explicitly requests latest main merged into this investigation before
resuming analyser/ESP setup. Fetch finds origin/main d4b88b0 (PR111); primary
main remains96e1ac5 with preserved user HIL edits. Merge into existing branch
from cd05e07,not a merge of this investigation into main. Only current-work
conflicts; retain both HIL and UI tracks. Incoming source is UI-only; Rust/
native/firmware/diagnostic source unchanged. Reference frontend clean install,
build/full aggregate and293 Markdown checks PASS. Exact source comparisons
confirm unchanged Rust/native/firmware and unaltered incoming UI. Reuse the
applicable798 core/111 native evidence; no new hardware proof or firmware build.

User freshly confirms at bench,servo OFF,both ESPs/analyser UNPLUGGED. Keep
power off while verifying ground/probe labels after the previous allHIGH
capture. No serial opening,flash/reset/control or acquisition authorized by
this handoff alone. Separate UI worktree server on1420 is user-owned; leave
it untouched and do not accidentally use its main-only frontend for HIL.

## Earlier HIL power-down checkpoint — 2026-10-28

User wires analyser while at bench and requests test. One analyser-only3s/2MHz
capture completes with6000000samples; all8channels steadyHIGH,zero transitions,
including intended GPIO26 (D6) and EN (D5). No heartbeat on another channel.
Contact/mapping versus firmware state remains UNKNOWN; do not call wiring
qualified or this a captured watchdog/CAN fault. No ESP serial opening,flash,
reset,Start/Arm/target or proposed opening campaign occurs. Local originals:
`hil/artifacts/rust-r4c-probe-check-20261028-FVO99S/run.md`.

User then confirms both ESPs and analyser UNPLUGGED and postpones HIL until
home. Servo supply OFF; app/server closed,no hardware owner. Prior boot/RAM
fault continuity ends with power removal. Resume only after fresh operator
preflight and passive probe/heartbeat qualification. No remote hardware run
authorized while absent. Earlier healthy native observations below are history.

Keep this HIL investigation on codex/rust-gateway-experiment. User proposes
independent UI work in another chat: use a separate worktree/branch from current
main,not this unmerged investigation. No fault fix/merge or UI change here.

## Latest controlled ECU restart observation — 2026-10-28

User confirms one ECU6 EN press/release,servo OFF,gateway untouched. One native
opening at unchanged host c3bbe0f remains healthy:74frames,6.196688s device-
software capture (nominal2s plus UI overhead),confirmedStop,zero faults/omissions/
commands. Same gateway boot6799747377836211139,epoch4→5. First ECU status target/
position0/0 is consistent with restart,not shaft feedback. Raw584events/6824bytes,
no truncation,exact Discover1/Start99/Stop100 only; no FaultQuery on healthy path.
Application reader reopens Finalized596records,Stopped summary. Local receipt:
`hil/artifacts/rust-r4c-ecu-restart-20261028-45JSMB/run.md`.

App/server closed,ports released,both ESPs powered,servo OFF; no extra reset,
flash,ECU serial access,Arm/target,retry or wiring/analyser change. Previous
neutral/PWM assumptions invalid after ECU reset. This single negative result
does not explain the intermittent fault. EN reset differs from ECU USB power
removal/reconnection,the earlier trigger context. Proposed next discriminating
test: one ECU-only USB power cycle,then one native opening,with gateway power
unchanged and servo OFF. Needs fresh approval; do not run from this handoff.

## Earlier R4c native baseline — 2026-10-28

User confirms Mac unlocked, unchanged HIL/servo OFF and preserving installed
firmware/boot. One original native opening at host c3bbe0f PASS:40 CAN frames,
3.318132s device-software capture,confirmedStop,zero command cycles/faults/
omissions. Same reported R4 boot6799747377836211139,epoch3→4. Original raw prefix
336events/3834bytes,no truncation; exact Discover1/Start99/Stop100 only. Healthy
startup correctly sends NO FaultQuery; first-fault.json is notRequested/exported,
not an answered fault query. Native historical display observed; application
reader reopens Finalized343records with originalStopped summary. Local receipt:
`hil/artifacts/rust-r4c-native-20261028-nQL5aA/run.md`.

App/server closed,ports released,both ESPs powered,servo OFF; no flash/reset/
ECU access/Arm/target/retry or wiring/analyser change. Hardware fault retrieval
and historical cause remain UNPROVEN. Do not repeat healthy openings as closure.
Then-proposed discriminating test: one operator-controlled ECU restart while
gateway stays powered,then one native opening/failure-query. This tests whether
an already-latched CAN alert is revealed,not caused,by the USB opening. Needs
new explicit approval/current preflight; no further physical action authorized.

## Active R4 override — 2026-10-27

### R4c — original desktop startup-failure attachment, offline

User approves local integration of current main96e1ac5 into the existing
`codex/rust-gateway-experiment` branch; merge6415c7e preserves both tracks.
Main and user HIL edits remain untouched. No push/merge-to-main authorized here.

Implemented explicit `CANSIM_RUST_FIRST_FAULT=1` startup-only collection through
the current desktop's original owned connection. Default behavior unchanged;
requires bounded serial diagnostics. Discovery/Start failure can query once
before port/lease release, then exports private first-fault.json and passive
DTO/UI state. Original failure/blocked controls remain unchanged; uncertain I/O,
malformed/wrong-ID/foreign-boot replies cannot be rescued by a later reply.
Healthy Stop, runtime close, Drop and panic paths do NOT query. Runtime
collection is deliberately deferred after review, not silently implemented.

Offline acceptance: production adapter6 tests; native111 tests; actual Rust
producer fixture and standalone47 tests; strict standalone/native lint/format;
reference frontend build/aggregate PASS. Targeted review findings closed.
Merged root final gate PASS:798 tests and289 Markdown checks; logs
`/tmp/cansim-r4c-*.log`. Verified slice committed locally after these gates;
inspect Git for its exact head. No push or integration to main in this slice.
Contract/usage: [R4c plan](rust-gateway-experiment.md#r4c--current-desktop-same-open-first-fault-attachment-offline)
and [native option](../../hil/firmware/rust-gateway/README.md#native-startup-diagnostics-opt-in).

No physical opening/flash/reset/control, app launch or wiring change in this
slice. Installed R4 image unchanged; both boards last powered, servo OFF,
analyser absent, app/server closed. Native rendering, hardware fault retrieval,
reproducer and root cause remain unproven. Next smallest step is one separately
agreed bounded original native opening with the option, servo OFF; no repeated
clean runs as root-cause closure. This handoff is not permission to run it.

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
Updated: 2026-10-30. Inspect Git before acting; this is not hardware permission.

## Active software batch

The user now prioritizes a convincing, intuitive servo demo and a searchable
matrix explorer, with physical movement as a later separately authorized
outcome and CAN FD/LIN after colleague approval. [PR130](https://github.com/floewald/cansim/pull/130)
merged at `d09864a`; the [plan](servo-matrix-explorer.md) records its review
and software gates. Native visual review is pending while the Mac is locked.
The next branch `codex/servo-matrix-named-values` starts at synchronized main
`d09864a`; its [plan](servo-matrix-named-values.md) extends the supported profile
with searchable named raw values and an owned servo example. Independent review
and core/native/frontend gates passed at `efa08db`; [PR131](https://github.com/floewald/cansim/pull/131)
merged at `cbc1cf6`. [PR132](https://github.com/floewald/cansim/pull/132)
merged at `49305ed` and provides the user's requested
[test walkthrough](../user-guide/servo-demo-user-test.md). The next branch
`codex/virtual-trace-named-values` starts at `49305ed`; its
[plan](virtual-trace-named-values.md) connects known matrix labels to virtual
trace values. Independent review and full core/native/frontend gates passed at
`417bcd0`; [PR133](https://github.com/floewald/cansim/pull/133) merged at
`0659294`. The user asked for another useful software improvement; branch
`codex/virtual-trace-id-filter` starts at that synchronized main. Its
[plan](virtual-trace-id-filter.md) adds a bounded passive raw-trace filter.
Independent review and the full frontend gate passed at `c803dd4`;
[PR134](https://github.com/floewald/cansim/pull/134) merged at `d6bd43a`.
The user approved continuing toward richer matrix information, a configurable
virtual rest bus, virtual CAN FD and a combined CAN/LIN example. The active
branch `codex/arxml-matrix-scaling` starts at synchronized `d6bd43a`; its
[plan](arxml-matrix-scaling.md) selects bounded units/scaling first. Independent
review and core/native/frontend gates passed on `4087a97`; [PR135](https://github.com/floewald/cansim/pull/135)
merged at `3d15ca8`. The next branch `codex/configurable-virtual-motor-project`
starts at synchronized main. Its [plan](configurable-virtual-motor-project.md)
adds explicit saved bindings and isolated execution on existing virtual CAN.
Independent review and core/native/frontend gates passed at `74c30e8` (native
and frontend at `eec79cd`, followed only by a format-only change). [PR136](https://github.com/floewald/cansim/pull/136)
merged at `7294778`. The active branch `codex/virtual-fd-arxml-trace` starts
from synchronized main and its [plan](virtual-fd-arxml-trace.md) connects an
owned 16-byte FD example to bounded ARXML interpretation. Independent review
and core/native/frontend gates passed at `fbb9e61`; [PR137](https://github.com/floewald/cansim/pull/137)
merged at `44a9694`. The active branch `codex/virtual-can-lin-timeline` starts
from synchronized main; its [plan](virtual-can-lin-timeline.md) coordinates
CAN and LIN on one bounded virtual timeline. Independent review and
core/native/frontend gates passed at `c02d8b8`; [PR138](https://github.com/floewald/cansim/pull/138)
merged at `6aaa883`. Active branch `codex/virtual-arxml-signal-watch` starts
from synchronized main; its [plan](virtual-arxml-signal-watch.md) connects a
passive signal watch to the selected run definition and trace. Independent
review and core/native/frontend gates passed at `de50d53`; [PR139](https://github.com/floewald/cansim/pull/139)
merged at `c40b457`. Active branch `codex/servo-demo-bench-hierarchy` starts
from synchronized main; its [plan](servo-demo-bench-hierarchy.md) improves the
servo-first presentation while preserving state and authority. Independent
review, synthetic browser rendering, and the frontend gate passed at `8fe354f`;
[PR140](https://github.com/floewald/cansim/pull/140) merged at `5643b8b`.
The user is reviewing UI over the weekend. Active branch
`codex/python-authoring-editor-support` starts at synchronized main; its
[plan](python-authoring-editor-support.md) covers static authoring help and a
separate debug/editor roadmap. Native UI review and user feedback remain pending. No physical action or gateway-worktree
access is authorized.

The Python editor-support and debugger-direction slice [PR141](https://github.com/floewald/cansim/pull/141)
merged at `85994b1`. Branch `codex/vscode-workspace-validation` starts at that
synchronized main; its [plan](vscode-workspace-validation.md) tests a deliberate
saved virtual-workspace validation command as an optional VS Code companion.
No debugger connection or physical action is authorized.

[PR142](https://github.com/floewald/cansim/pull/142) merged at `b1d4f48`; the
user prefers the VS Code companion now over building a full editor. The current
docs-only branch `codex/ecu-record-and-replay-direction` records the later
[long-running ECU evidence and replay direction](ecu-record-and-replay-direction.md).
UI review and fresh permission for any physical debugging remain pending.

The user selected the hardware-independent order ARXML → executable multi-ECU
CAN → virtual LIN → editors, while hardware/colleague feedback wait.
[PR126](https://github.com/floewald/cansim/pull/126) merged at `ac1a985`, and
main was synchronized. Its [plan](arxml-virtual-trace.md) records the bounded
ARXML profile, review, gates and bridge investigation. A reproduced macOS
accepted-socket race has a red-first regression and reviewed fix; controlled
experiments reproduce a plausible client-error chain but the original error's
OS code was not captured, so its exact cause remains unknown.

[PR127](https://github.com/floewald/cansim/pull/127) merged at `1f25910` and
main was synchronized. Its [deep-lane plan](virtual-multiecu-servo.md) delivers a bounded
shared-clock virtual example using real servo behaviors on separate CAN
networks, with desktop and API access. Independent review, focused tests, a
native walkthrough and all relevant gates pass; the plan records two earlier
core failures and their verified test repairs. [PR128](https://github.com/floewald/cansim/pull/128)
merged at `97472d8`; its [plan](virtual-lin-tracer.md) records the bounded
standalone LIN schedule, review, gates and guarded-test diagnosis. A separate
Mac review build exists but native visual inspection is pending because the
desktop locked.

[PR129](https://github.com/floewald/cansim/pull/129) merged at `a1527ae`.
Its [plan](servo-panel-authoring.md) selects a bounded saved servo-panel
template with shared API access. The user approved protecting a stopped unsaved
run and providing explicit discard, including for failed attempts. Shared-owner,
desktop and MCP implementation, independent review and full core/native/frontend
gates pass at code commit `8bf15c0`. Native Mac visual
inspection remains pending because the screen was locked. No physical action or
gateway-worktree access is authorized.

The user chose a first colleague presentation on their Mac and approved parking
the unfinished computer-use accessibility investigation unless an easy fix is
supported by evidence. Its independent local branch is
`codex/virtual-workspace-ax-investigation` at `46e7bf2`, based on `18aeea3`;
its diagnostics are not merged. The user explicitly selected the demo guide
while that branch remains open, an exception to the default sequential workflow.
The independent `codex/mac-virtual-demo-entry` branch started from synchronized
`main` `18aeea3`, had no dependency on the parked branch, and merged as PR125.
Its [plan](mac-virtual-demo-entry.md) covers the source-run Mac presenter route,
guide corrections and AI/API verification. Reconcile the parked branch before
returning to it. No physical action is authorized.

PR117 merged at `6410666`; its [virtual servo entry](servo-demo-entry.md) passed
a native macOS walkthrough. PR119 merged at `2ef494d`: the [status-history slice](virtual-servo-status-history.md)
exposes bounded observations in the chart and inspector, with software gates
and independent review passed; its two-point native visual check now passes
as described in the plan, including save/reopen.
The user asks for subagent-assisted autonomous progress toward a CANoe-like
tool. Two bounded reviewers checked engineering workflows and architecture;
`codex/servo-roadmap-review` records an outcome sequence under existing backlog
anchors and updates stale automation status. PR120 merged at `3b4450c`.
The active goal is a colleague-reviewable software-only servo demo. PR122
merged at `679b3bd`, clarifying the [saved chart time origin](saved-chart-time-origin.md).
The [accessibility diagnosis](virtual-workspace-accessibility-diagnosis.md)
reproduces the omission and narrows a hypothesis, without finding its cause.
PR123 merged at `57511b3`. The user requested a cohesive outcome rather than
rapid small PRs: the [virtual servo journey](virtual-servo-journey.md) on
`codex/virtual-servo-journey` has focused, full frontend, native virtual and
independent-review evidence and merged as PR124 at `18aeea3`. Real-user and
screen-reader evidence remain open; preserve workspace ownership and run state.
No serial, hardware or actuator action is authorized; the gateway experiment
worktree stays untouched.

## Previous recording slice

`codex/virtual-recording-catalog` starts from synchronized main `d4b88b0`
(PR111 merged). The user selected a restart-discoverable virtual recording
catalog in Analysis, with shared AI/API access and clear workspace separation.
The [slice plan](virtual-recording-catalog.md) records scope, acceptance and
evidence. The native example reached Save and, after restart, Analysis reopened
nine finalized facts without a workspace; no hardware access. Core, native and
reference frontend gates pass. The final frontend-only race fix has its own
regression and fresh frontend gate; Rust evidence is unchanged. The verified
local slice was reviewed independently at the user's request. Two review
findings were repaired with red-first regressions and the reviewer passed
closure. The user authorized push/PR/merge after review. Core, native and
reference frontend gates for the repair pass; the test-only root-collision
follow-up is covered by the final core gate. PR112 is merged as noted above.
Do not touch the separate Rust experiment worktree.

## Integrated milestone

[PR107](https://github.com/floewald/cansim/pull/107) merged the software-only
Python workspace/panel, shared desktop/MCP and managed background recording
milestone at `55d8d00178c4fc4359d65686522499597d5d5324`.
Local main and origin/main match; merge tree equals verified PR head `2e9dbb7`.
Core786 tests, native107 tests/strict lint, reference frontend aggregate/build
and the final native virtual recording walkthrough pass. Exact evidence and
known timeout caveats are in the [recording plan](modern-mcp-and-managed-virtual-recording.md).
No incident closure, physical-servo acceptance or hardware action is implied.

The virtual docking foundation is now merged as
[PR108](https://github.com/floewald/cansim/pull/108), merge
`d1d8af7e401c25eec9da3927b37134a3a5c85545`. Merge tree equals verified head
`e168941`; main was synchronized before branching. No branch deletion or
hardware action. Its final receipts and native limitations are in the
[docking plan](dockable-workbench.md#native-walkthrough-and-rendering-repair).

The beginner exercise/hints are merged in
[PR109](https://github.com/floewald/cansim/pull/109), merge `2cfd83f`, equal-tree
to verified head94a8a63. Its [plan](beginner-engineering-workflow.md) records
frontend/docs/native acceptance and nine finalized original facts. No HIL claim.

## UI integration and handoff

PR110 merged at `96e1ac5`; main was fetched and matched origin before starting
independent branch `codex/linked-workbench-focus`. The user found checkpoint
`bb8f95e` insufficient: controls still feel embedded in the working area.
The user approved the software-only UI checkpoint and explicitly requested its
PR and merge. The [implementation plan](linked-workbench-implementation.md)
records the fixture, frontend and earlier native evidence, and the revised
layout's still-pending native check. Inspect Git/PR state rather than assuming
integration occurred. This is software-only and grants no hardware permission.

The user corrected and approved the workspace responsibilities. Bench now
shows a read-only fixed virtual topology and setup, Operate holds the virtual
panel/chart/trace, and Analysis holds its saved-recording reader. Duplicate
browser navigation is removed. The [native virtual walkthrough](servo-demo-entry.md#native-virtual-walkthrough--2026-10-29)
now covers this arrangement for the bundled servo demo. Topology editing,
physical topology, other protocols and broader accessibility/platform coverage
remain open. Preserve AI access, active session ownership and status visibility.

After UI integration, the user intends to resume the separate embedded
investigation in another session. Its worktree and checkpoint below remain
intentionally unmerged. Do not merge main into that worktree or perform physical
work without an appropriate new instruction and the current HIL preflight.

## Preserved state and limits

User changes to
`hil/docs/bench-plan.md`, `hil/docs/hardware-inventory.md` and the untracked
`hil/config/pulseview/20261020-uart-can-en-gpio25.pvs` remain untouched/uncommitted.
The Rust gateway experiment worktree is separate and was not merged.
Incident86 remains unresolved; do not resume experiments or open serial ports
from historical evidence. The physical servo demonstration is a later acceptance step.

Earlier evidence, installed-image history and diagnostic handoffs are retained
in the [archived handoff](current-work-history-2026-10-27.md); load only when relevant.
