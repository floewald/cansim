> Historical snapshot retained on 2026-11-15. Status, ordering, branch names
> and permissions below describe earlier checkpoints, not current readiness.
> Resume from [backlog.md](backlog.md); no historical bench record grants hardware authority.
> Open backlog items are preserved, not implicitly completed or cancelled.

<!-- Preserved snapshot begins -->

# Cansim backlog

## Mac workbench delivery order — 2026-11-05

For the fresh Mac shell, prioritize workflows an engineer can finish without
hardware. Existing matrix inspection, multi-network simulation and CAN/LIN
examples provide the building blocks.

| Order | Work item | What an engineer should be able to verify |
| --- | --- | --- |
| 1 | [Add a node and check its CAN message](plans/bench-node-network-check.md) | Add two publishers and a listener on Bench, save/open, run an isolated virtual exchange and inspect original frames and per-node receipt counts. |
| 2 | Repair the eight-closed-attempt limit found during the Mac demo | Release an eligible closed attempt while retaining recording files. Eight closes followed by a ninth fake opening succeed, and stale handles still fail. |
| 3 | Open a portable project folder with its ARXML and panel definitions | Move the folder, reopen it, pick a named message and inspect its raw-linked signal. Store relative references plus source identity. Report missing or changed files; a failed import preserves the prior usable binding. |
| 4 | Run additional ECUs during a normal virtual measurement | Attach added nodes to the shared run clock. Configure a periodic status publication or an on-demand message explicitly. Stop cancels pending activity and the recording includes source, time and bytes. |
| 5 | Connect Python panels, trace and tests to those named signals | Bind a widget to a specific node/message/signal, inspect its original frame, then run a script that sends a request and awaits a matching response or timeout. Keep the same operations available to the UI and API. |

The C5 firmware reference and Windows Vector provider are separate tracks.
The current Mac node check uses Classic CAN; C5 board acceptance and Windows
driver retesting require their respective equipment.

The closed-attempt repair archives eligible joined attempts before releasing
their slots. Fault, writer and uncertain-command guards continue to apply.
The [configured measurement batch](plans/configured-measurement-preparation.md)
delivers the virtual node run, deadline/replay test and a bounded portable
project with a Python-generated panel and one ARXML signal. Next physical
work is an audited, one-use CAN FD session with bounded controller startup
and shutdown, and an independently verified LIN header/response engine for
the two ESPs. Desktop physical FD/LIN providers follow acceptance on isolated
boards. Full SecOC/OEM integration requires a selected real profile.
## Current priority clarification — 2026-11-14

Prioritize autonomously testable behavior, then other independent implementation,
then work needing shared hardware/accounts/company artifacts. Start with the owned
[LOCAL-001 ticket](plans/ticket-001-status-timeout.md): controlled missing telemetry,
known failing/correct models, exact-deadline and inconclusive regressions. The
[ticket workflow](plans/ticket-reproduction-workflow.md) owns the delivery order:
local scenario first, native ASC then BLF interchange, offline C5 UI/MCP integration
and bounded reports, optional Jira adapter, then joint external/HIL acceptance.
Jira is not required; ticket behavior and failure criteria are the input. All
supported workflows target UI/AI parity; physical permission is a separate gate.
The [interoperability profile](compatibility/vector-interoperability.md) targets
native reading and writing, including selective CANoe project discovery later.
The fixed [LOCAL-001 tracer](plans/local-ticket-timeout-implementation.md) now has
application, UI and MCP implementation; its final verification is tracked in the
plan. The [bounded batch comparison](plans/local-ticket-batch-comparison.md)
adds selected-case baseline/candidate results with full original reports through
native and MCP. General editable ticket/scenario execution remains a target;
the [Jira foundation](plans/jira-cloud-ticket-foundation.md) adds controlled
HTTP adapter tests and offline native/MCP import/drafts. **JIRA2** remains open:
real site/profile/authentication decisions, bounded live HTTP, authenticated
native/MCP import/comments and explicit publication with uncertainty handling.
No live Jira connection or external publication is implemented. The reworked
workbench exposes these functions in optional Bench → Tickets → Run navigation.
[Packaged AI workflows](user-guide/packaged-ai-workflows.md) provide embedded MCP
guidance, examples and capability-aware availability without a repository.
Installer registration and live Jira authentication remain separate work.

**UI-A11Y-TICKETS:** Native accessibility snapshots omit the dynamically shown
Jira controls although mouse interaction and rendering work. Reproduce and
repair the accessibility exposure, then verify keyboard/VoiceOver navigation
and retained drafts across tabs. The native walkthrough is visual/mouse evidence;
MCP has separate passing coverage and is not a substitute for accessibility.

## Firmware reference items — 2026-11-05

The separate [C5 reference plan](plans/c5-fd-reference.md) covers L1 and a
first portion of L4: implement the two-role wire contract, portable codec,
ECU build, gateway build, two-node host rehearsal and pinned cross-build.
Its [operator guide](../hil/firmware/c5-fd-reference/README.md) distinguishes
software exchange, inactive board images, and the optional listen-only build.

The [audited C5 bench profile](../hil/firmware/c5-fd-reference/bench/README.md)
now has one measured physical request/reply on the new Waveshare/Click pair,
with explicit role/ELF identity, durable one-shot authorization, controller
completion and independent decoded wire bytes. This is a bench reference, not
an installed Cansim Run provider. The private Python runner and offline verifier
provide script access; product UI/MCP parity remains the next named integration.

Product prerequisites now include merged [wire3 framing/evidence](architecture/gateway-packet-v3.md)
and [session-control codecs](architecture/gateway-session-payload-v3.md).
[Pure receive admission](plans/c5-fd-receive-admission.md) adds selected-profile,
identity/order checks and first-fault retention; it is not a connection owner.
The accepted order is telemetry/recording first, then explicit fixed request/reply.
The [finite receive owner and archive](plans/c5-fd-recorded-receive.md) add bounded
source ownership, dispatch/deadline fences and offline FD receipt persistence;
the [portable firmware owner](plans/c5-fd-receive-runtime.md) now composes with
that host path using runtime-produced FD64 and failed-state transcripts.
The [explicit SDK receive profile](plans/c5-wire3-sdk-receive.md) now binds the
runtime in a software-tested gateway image. The finite ECU fixture and shared
background owner are implemented offline. The [commissioning command](user-guide/c5-wire3-commissioning.md)
captures and strictly reopens finite receipts with full FD64 JSON inspection.
[One physical twenty-frame FD64 receipt](plans/c5-wire3-first-capture.md) now
passes through the gateway, shared host owner and saved archive. Native/MCP
finite capture composition is integrated; continuous recording remains open. The original sigrok
decoder has a demonstrated FD CRC-field alignment problem; retain its warning
and temporary offline experiment separately, with general decoder repair pending.

The [configured C5 receive provider](plans/c5-configured-receive-provider.md)
now preserves explicit nominal/data rates and resolves immutable selected intent
into the shared worker. The [native FD configuration](plans/c5-native-fd-configuration.md)
now retains both rates in the editor, strict DTO and saved setup; the legacy
Classic connection refuses C5. The [C5 capture workspace](plans/capture-workspace-integration.md) now provides
native settings and finite receive/evidence through shared native/MCP access.
Grant lifetime is selected by [workspace automation settings](architecture/workspace-automation-policy.md).
Saved policy does not restore live access; physical acceptance of this UI/API
composition remains separate from its completed software/native settings tests.

Still open: physical acceptance of native/UI/MCP C5 capture, Rust gateway parity,
continuous raw-linked FD capture/recording, a third-node passive-observer test,
and separately scheduled physical LIN publisher/responder firmware. The wider
Mac UI/editor ordering is recorded on the independent `codex/arxml-fd-matrix`
branch at `e48ae61`. The older Classic CAN incident remains unresolved.
This firmware work does not require the Windows Vector track.

## Previous ordering — 2026-10-29

**Demo success priority — 2026-10-30:** the user wants a convincing and
intuitive end-to-end servo engineering workflow that a colleague might actually
use: inspect definitions, understand the setup, command the servo, correlate
reported status with original traffic, and save/review the evidence. Physical
movement is an essential later demonstration outcome, not proven by the virtual
model. CAN FD, LIN and the colleague's industrial ECU follow a successful demo;
no claim of their readiness follows from it. Spend deliberate effort on usable
workbench design and actual colleague feedback, rather than feature count.

Ordered demo-oriented additions, within existing anchors:

1. **L2/F7/W3 — Matrix explorer:** browse and search supported message and
   signal definitions, identifiers and available defined values without a run;
   clearly distinguish missing definitions and unsupported ARXML semantics.
   Start with the owned servo example and a bounded named-value table; later
   extend real matrix compatibility, declared ranges, broader value tables,
   cross-file references and representative size.
2. **W3/L3a — Connected engineering workflow:** the
   [virtual trace label slice](plans/virtual-trace-named-values.md) links the
   selected ARXML's supported named raw values to original virtual frames.
   A [passive panel signal watch](plans/virtual-arxml-signal-watch.md) links
   the run-bound definition to retained raw evidence. Extend to durable panel
   bindings and setup while preserving provenance; derive usable interactions
   from an observed servo walkthrough.
3. **M4/M5 — Rest-bus setup:** reuse definitions to configure participants,
   directions and schedules; project-specific simulated behavior must be
   supplied or configured separately and is never invented from a matrix.
4. **W3/M1/M2 — Trace completion:** the
   [virtual CAN ID filter](plans/virtual-trace-id-filter.md) narrows the loaded
   raw window without changing evidence. Improve signal inspection, historical
   filtering, recording and representative-volume behavior with honest
   loss/limits; UI design and core capability both require acceptance.
5. **H2b/H2c — Physical demonstration:** only after fresh user permission,
   bench ownership and preflight, link the panel and trace to separately
   observed actual servo movement. Review the result with the colleague.

The [matrix explorer slice](plans/servo-matrix-explorer.md) is the first
software step; its [named-value follow-up](plans/servo-matrix-named-values.md)
adds a bounded text-table example and search. The [linear conversion slice](plans/arxml-matrix-scaling.md)
adds exact scaling and optional units to the supported profile. AI/API access
shares application semantics; no real ECU, CAN FD/LIN interface or physical
bench operation is authorized here.

**User-selected software order:** while colleague feedback and hardware are
unavailable, deliver a bounded ARXML CAN import/virtual trace, then an
executable multi-ECU CAN project, a virtual LIN tracer and editor work driven by
those workflows. SPI and debugging need a concrete later use case. The first
[ARXML plan](plans/arxml-virtual-trace.md) names the merged input profile,
evidence and API boundaries. The bounded [two-motor tracer](plans/virtual-multiecu-servo.md)
demonstrates real behaviors on separate virtual CAN networks; the
[configurable motor project](plans/configurable-virtual-motor-project.md) adds
explicit editable bindings and a reusable saved virtual setup. The bounded
[virtual FD ARXML tracer](plans/virtual-fd-arxml-trace.md) connects an owned
16-byte frame to its definition. The bounded [CAN/LIN timeline](plans/virtual-can-lin-timeline.md)
coordinates distinct protocol facts on one virtual scheduler. General project
execution, broader FD compatibility and CAN/LIN gateway behavior remain open.
CAN FD hardware selection and all physical work remain separately scoped.

**Editor and debugger direction — 2026-10-30:** the user wants to explore
VS Code assistance, optional Cansim editors and ESP-Prog debugging while the
servo UI is reviewed. The [editor/debugger direction](plans/editor-debugger-direction.md)
separates WT5 authoring assistance, a possible optional companion, and D8/L10
debugger work. Start with existing Espressif tools for any later separately
authorized hardware experiment; do not make an IDE fork or debugger a servo
demo prerequisite. The [static Python authoring slice](plans/python-authoring-editor-support.md)
adds static hints. The [VS Code companion tracer](plans/vscode-workspace-validation.md)
adds an explicit saved virtual-motor workspace validation command using the
existing CLI. JTAG may alter watchdog behavior and is not permission to touch
the paused bench.

**Intermittent-fault investigation direction — 2026-10-31:** the user wants
long-running bus and ECU-variable evidence and, where feasible, replay into a
simulation. The [record/replay direction](plans/ecu-record-and-replay-direction.md)
links existing R2L/M2a/T2 and D8/L10 rather than replacing them. Distinguish
reopening recorded observations, feeding selected inputs to a compatible model,
and deterministic re-execution; selected samples alone cannot promise the
last. Trigger windows, source/clock provenance, loss and resource limits need
explicit contracts. The servo demo and user UI review remain the priority.
The user prefers an optional VS Code companion now and may revisit a Cansim
integrated editor later.

**AI bridge reliability follow-up:** a macOS server request-read race was
reproduced and repaired. Controlled loopback experiments show how that race
can lead to the observed client timeout-setup symptom; the historical client
error's OS code was not captured, so its exact cause remains unproved. Bounded,
sanitized OS error and timing details are available if it recurs. A connection
to separate recording deadlines is not established. See the
[ARXML verification evidence](plans/arxml-virtual-trace.md#implementation-evidence-and-current-status).

**Demo priority, 2026-10-29:** present the software-only virtual servo on the
user's Mac first. The [Mac demo entry](plans/mac-virtual-demo-entry.md) brings
the launch, Bench → Operate → Analysis and shared AI route together. A clean
colleague-machine install, colleague acceptance and distribution remain open.
The user chose to park the unresolved computer-use accessibility snapshot
investigation on `codex/virtual-workspace-ax-investigation` at `46e7bf2` unless
an easy evidence-supported fix appears. Its omission is not established as a
VoiceOver defect; preserve equivalent shared-owner API/MCP access.

**User-selected integration/order, 2026-10-27:** software workspace milestone
[PR107](https://github.com/floewald/cansim/pull/107) was followed by **W2a**
dockable/source-aware workbench views and UI improvement, beginning with the
[virtual pane/graphics tracer](plans/dockable-workbench.md). The current next
step is the Mac virtual demo entry above. The real servo demonstration requires
separate physical preflight and acceptance; incident86 remains unresolved.

W2a's first virtual pane/Graphics-window implementation is merged in
[PR108](https://github.com/floewald/cansim/pull/108), with software gates and a
native two-window walkthrough. Native drag remains unproven; native Move
controls work. Full multi-monitor/physical-pane acceptance is not claimed.

**Next user-selected workflow tracer:** use a beginner end-to-end exercise as
the usability benchmark, rather than expanding UI features in isolation. The
[bounded plan](plans/beginner-engineering-workflow.md) adds contextual next-step
guidance and a complete Python-panel→run→observe→save/read exercise, with AI
equivalents. That exercise is merged in [PR109](https://github.com/floewald/cansim/pull/109).
The [compact workbench slice](plans/compact-workbench.md) is merged in PR110;
it reduces routine setup/status chrome and adds passive guarded placement/Restore.
The independent [workbench design concept](plans/workbench-design-concept.md)
records the accepted command-area and light/dark direction. The independent
[virtual implementation](plans/linked-workbench-implementation.md) has native
virtual rendering and workflow evidence, with the later journey in PR124.
Physical servo demonstration still requires fresh HIL preflight. Later jobs:
linked trace selection and authoring assistance. The bounded virtual restart
recording catalog is merged in [PR112](https://github.com/floewald/cansim/pull/112);
see the [Analysis slice](plans/virtual-recording-catalog.md). The subsequent
[Analysis source separation](plans/analysis-source-separation.md) keeps saved
recordings and examples distinct. Broader catalog/search, trusted-root hardening against hostile
concurrent filesystem changes and physical recording discovery remain open.

**Priority update, 2026-10-26:** client-independent AI connectivity is important
product work, not an optional embedded-chat feature. After the bounded WT4
virtual tracer below, take the first **T5/M5/L3c automation** slice before
editor/docking polish or broader model support. Reuse application services:

- A versioned local API exposes bounded workspace/schema discovery, validation,
  session state, raw-linked trace/signal pages and recording results.
- An MCP adapter lets compatible AI clients use that API without GUI clicking
  or a provider-specific runtime. Other scripts/clients use the same services.
- Start with read-only inspection, then explicit virtual Start/action/Advance/
  Stop and recording inspection. Test equal UI/API sequences for equal evidence,
  stale owner tokens, invalid arguments, bounded responses and cancellation.
- Physical operations remain separately scoped and explicitly authorized, with
  the same ownership, preflight, audit and fault latches. No arbitrary shell,
  Python execution, filesystem access, automatic Arm or reset/flash endpoint.
  Local access/trust and sensitive-data export policy precede transport exposure.

Status: **first bounded virtual API/MCP tracer implemented**, see the
[slice plan](plans/virtual-automation-mcp.md) and
[client guide](user-guide/virtual-ai-automation.md). Read-only by default;
operator launch permission enables explicit virtual controls through the same
application engine as Bench. Shared-desktop attachment is software-verified in
the [shared-owner slice](plans/shared-desktop-mcp-session.md), with one owner,
explicit access/revocation and revision guards; standalone remains separate.
Desktop-owned recording inspection/save/reopen is now implemented through the
same background owner; richer catalogues and public/MCP HTTP remain pending.
Compatible MCP clients only, not a claim that every AI supports it.
No embedded chat, RAG, runtime Python, physical tools or cloud upload dependency.
The user selects this slice before WT4b managed virtual recording. Shared SDK,
native composition/walkthrough and final gates pass; package-scoped subprocess
startup timeouts are a retained verification caveat in that plan, not a resolved
runtime fault. WT4b's current acceptance is tracked below.

Compatibility checkpoint2026-10-27: dual-era MCP2026-07-28 discovery/per-request
metadata plus legacy2025-11-25 initialization pass the current official
TypeScript client2.4.0 in standalone and exact shared-owner modes. Required
cache metadata is regression-covered; client metadata never widens permission.
See the [recording continuation plan](plans/modern-mcp-and-managed-virtual-recording.md).
The WT4b lower-level recording foundation routes real fixture emissions through
managed admission, persists its fixture profile and separates Stop/Save/failure.
The user-approved background extension now wires Bench/MCP to one application
facade: Start records by default, storage jobs expose progress, Stop is distinct
from Save, and owned reader jobs return original typed pages. Blocked-worker,
failure/quarantine, actual native-producer/React-consumer and official SDK
composition have focused evidence; final gate/visual receipts belong in the
plan. The4.3s maximum-rate drain is not hidden by a larger client deadline.
Finite limits remain:8 attempts,16 job results,4 inspections,256 facts/page.
Close/forget handles, arbitrary import and representative long-history
storage/reader load remain future work, not permission to delete old artifacts.

**Cross-cutting requirement, 2026-10-26:** AI operation is a core product pillar,
not an optional endpoint added after GUI work. Every new slice applies the
[AI/API impact check](engineering/harness.md#aiapi-impact-check), with maintained
contracts/docs/examples and boundary tests. Default: expose supported user intent
through the same application service in the same slice; explicitly scope/link
any deferral. Pure visual gestures need no separate tool.

Coverage gaps under **T5/M5/L3c** include structured configuration/panel
authoring, measurement lifecycle, recording/
analysis and test/report workflows. Grow these with their owning feature slices,
after shared-desktop acceptance, starting with WT4b recording; do not build a
parallel AI engine or reader.
Existing operations are not declared API-complete by this requirement. Physical
tools still need separately selected scope, authorization, audit and HIL evidence.

The user parks the gateway investigation after10/10 successful warm reconnects
and requests cleanup/return to implementation. Root cause remains unknown;
incident#86 stays open, with no further trial/instrumentation/rewrite implied.
The unmerged diagnostic branch and all original evidence are preserved; product
delivery resumes from synchronized `main`, not a merge of experimental tooling.
Exact source/image state and the next action are in the
[current-work handoff](plans/current-work.md).

User clarification: the ESP bench should work; a packaged company demo is not
the next prerequisite. Approved near-term order, using the existing anchors:

1. One bounded normal-firmware ESP/analyser check, then stop physical trials.
2. CAPL/panel discussion and three-role adversarial review are complete for the
   first direction: **F4/M4, W4/W5, L3a/L3i/L3j**. Python defines/generates
   inert workspace material; the Rust engine executes supported behavior.
3. Implement one small rest-bus/panel vertical slice in the existing engine;
   panel rendering/bindings before a full editor. Python definition generation
   is selected; runtime extension language/ABI and an own DSL remain unselected.
4. Complete continuous-recording acceptance: **M2a/R2L, L1/L2**. Growing storage
   and Settings-bound size limits already exist; finish Stop/limit/failure/reopen,
   bounded-memory and representative duration/load evidence, not another rewrite.
5. CAN FD and LIN retain their separate typed/hardware scopes. Physical FD needs
   suitable hardware; packaging and broad platform rollout are deferred, not
   hidden gates before CAPL/panel discussion.

The separately requested single post-flash check now
[passes](../hil/fixtures/main-gateway-check-2026-10-24.md); no further hardware
action, gateway rewrite or scripting-language choice follows from that result.

### Workspace-to-servo tracer bullets — direction and checkpoint status

**2026-10-29 demo direction:** make the virtual servo workflow presentable and
easy to try, then separately diagnose/verify the real servo bench with fresh
user authority. A colleague can assess the UI before any corporate data or
equipment is needed. After a useful servo demo, select suitable CAN FD hardware
and a concrete physical interface workflow; later pursue the colleague's ECU,
ARXML and LIN as availability permits. Do not imply that the existing ESP or
the virtual probe verifies physical FD, LIN, measured shaft position or the
paused watchdog incident. The first software step is the
[virtual servo demo entry](plans/servo-demo-entry.md).

Public `cantools` examples can inform ARXML and Python authoring exploration.
Imported message/signal descriptions are distinct from Cansim-owned setup, panel
and simulated ECU behavior. The first importer has a narrowly defined profile;
it neither adds a `cantools` runtime dependency nor implies arbitrary-format
compatibility.

The bundled servo entry has a passing native virtual walkthrough, with
[presentation and accessibility observations](plans/servo-demo-entry.md#native-virtual-walkthrough--2026-10-29).
The [status-history slice](plans/virtual-servo-status-history.md) now projects
bounded received samples for the one-shot chart; software checks and the
two-point native visual check pass. The saved chart identifies its page-relative
time origin in the legend and marker descriptions. The default window requires scrolling,
and virtual content was absent from the computer-use accessibility tree after
workspace navigation. The last cause and actual screen-reader impact remain
unverified; a [bounded diagnosis](plans/virtual-workspace-accessibility-diagnosis.md)
records the native reproduction and a minimal WebKit comparison.

#### Servo-to-workbench outcome sequence

This is a view of existing backlog anchors, not a second queue or a promise
that all CANoe capabilities are implemented. The user wants a compelling servo
demo first and a flexible engineering workbench that can grow from real use.
Keep a useful visible workflow at each checkpoint; a virtual result is not
physical, CAN FD, LIN or general automotive compatibility evidence.

| Order / existing anchors | User-visible outcome and next evidence | Boundary or decision |
| --- | --- | --- |
| 1 — WT2, W3, L3c | Make the servo walkthrough understandable: the [virtual journey](plans/virtual-servo-journey.md) improves Bench entry, Operate status and explicit saved-evidence review. Obtain real colleague feedback, investigate the accessibility-tree omission and check native keyboard/VoiceOver use. Preserve equivalent shared-owner AI inspection. | Virtual and manually stepped; two-point chart, older-point raw selection and save/reopen passed in the native window. Saved chart time origin is labelled; screen-reader and user acceptance remain open. |
| 2 — W3b, H2c, H2b | When the user makes the bench available and authorizes it, prove a bounded physical servo workflow: selected source, command/controller outcome, later ECU status, separately observed movement, confirmed Disarm and recording where supported. | Watchdog investigation is paused; fresh role/port/wiring/ownership, independent power-off, preflight and explicit permission precede hardware access. Model feedback is not measured shaft position; Disarm is not actuator-stop proof. |
| 3 — A1, L1, L4 | After a useful servo demo, select suitable CAN FD hardware and one interface/OS profile, then demonstrate capability-aware configuration and received, raw-linked traffic; plan physical transmission separately. | Device, drivers, licensing, timing provenance and actual FD capability are unconfirmed. Classic-only ESP evidence is not FD evidence. |
| 4 — M4, M5, W3 | The [two-motor example](plans/virtual-multiecu-servo.md) executes two fixture behaviors on separate virtual CAN networks and exposes original observations in desktop and API. Extend from this bounded example toward editable, reusable multi-ECU projects. | The example is not a general ECU behavior engine or topology editor. Freeze run configuration and retain source identity. |
| 5 — L2/F7, L5 | The [ARXML CAN profile](plans/arxml-virtual-trace.md) supports bounded raw-linked signal analysis, and the independent [virtual LIN tracer](plans/virtual-lin-tracer.md) exercises a schedule, headers, responses and checksums. Expand based on real inputs and workflows. | Import compatibility is sample/profile-specific. The LIN example has a separate clock, no LDF and no physical interface; broader AUTOSAR and mixed-protocol timing need separate acceptance. |

The [servo-panel authoring slice](plans/servo-panel-authoring.md) adds a bounded
two-preset template, validated virtual preview, create-new save and shared API
output. A native Mac visual walkthrough remains pending. A file picker, general
panel designer, editable topology and broader widget/binding model are later
work, not implied by this template.

The architecture keeps imported definitions, Cansim-owned setup, ECU behavior,
protocol-specific data, raw observations and UI projections distinct. Shared
session/clock/evidence coordination does not imply a universal CAN/LIN frame or
permission. See the [multi-network plan](plans/multi-network-workspace-architecture.md)
and [protocol boundary](adr/0003-protocol-family-boundary.md).

For an authorized multi-slice batch, bounded subagent reviews can challenge the
next outcome from an engineering-user perspective and the relevant protocol/
architecture risk. Reconcile findings with existing anchors, implement one
verified slice at a time, and ask the user when a choice changes the product or
requires hardware. An AI persona is a review aid, not evidence of actual user
acceptance. Learn from established tools, but make and record Cansim's own
decisions against its users' workflows and architectural constraints. Keep the
named reviewer, tested head and resumable handoff under the
existing [Git workflow](engineering/git-workflow.md).

**2026-10-25 workflow clarification:** continue on the private laptop with the
ESP bench first. Vector integration and testing on the Windows work PC are
later, after confidence in the small workflow. The user can later make a
workplace four-slot interface available, believed to contain two CAN piggies
and one LIN piggy; exact interface/model, population and capabilities remain
unconfirmed. This is availability planning, not permission to access a company
bus or install/use its SDK now.

ARXML support is explicitly required for the later work workflow, including
CAN network/message/signal definitions and their supported trace/chart
analysis. Prioritize a narrowly specified ARXML CAN import profile under L2/F7,
independently of the Vector adapter. Select supported AUTOSAR release/content,
reference handling and unsupported-feature diagnostics against an approved
anonymized or Cansim-owned toy example before implementation. Imported data
remains separate from owned workspace definitions and raw recordings. This is
not full AUTOSAR-project execution/code generation, arbitrary ARXML support,
or a prerequisite for the first servo demo. BLF/MF4 remain separate profiles.

The subsequent authoring discussion selects Python for **definition and code
generation**, not live Python control or Python-to-Rust translation. Files can
be authored in any editor. A small Cansim-owned, versioned definition is the
native execution boundary; generation/loading grants no physical permission.
Rust remains the engine; later custom C/Rust models do not own another clock.
The [first workspace tracer plan](plans/python-defined-motor-workspace.md)
records the concrete acceptance scope. The user subsequently requests one local
`codex/servo-workspace-demo` branch carrying the closeout checkpoint, with main
integration deferred until demo-ready; this supersedes closeout-first merging.
Review its actual
boundary/tests once during delivery; another broad language review is not needed.

The user accepts the concrete intuitive-Python panel slice. See
[Python-defined servo panel](plans/python-defined-servo-panel.md): retain the
existing workspace/actions, add a small `Panel` builder and versioned inert
button/value/indicator definitions, virtual renderer first and separately
guarded binding second. **P1 virtual implementation:** separate `config/` and
`panels/` entrypoints, no-import authoring, action/source object references,
strict version2 input and native-backed Bench widgets; version1 stays supported.
**P2 guarded implementation:** optional custom layout is copied onto the same
pre-first-Arm attempt, sharing the renderer and existing named-action guards.
Retained staged intent and exact received status carry original provenance,
separate from authority; physical/native-window acceptance remains pending. Existing
host lifecycle/preflight/neutral/authority controls remain outside the layout;
no callbacks, runtime Python, designer or new scheduler. This continues
L3a/L3i/L3j against the same demo, not general signal/model support under WT4.

| Item / existing anchors | Bounded outcome and acceptance | Dependency / intentional limit |
| --- | --- | --- |
| WT1 — F4/M4, W4/W5, L3i/L3j | **Implemented local checkpoint:** Python-defined **virtual** target-motor workspace: generate a versioned saved definition, validate it, invoke one named target action, advance virtual time and inspect raw-linked status. Reuses `motor-target-v1` sampled 10 ms semantics; configurable native status period, strict invalid-input rejection. Focused 24 tests and actual generation/run pass. | Local unmerged demo branch. Technical finite CLI tracer, not desktop/servo proof. Full core gate now passes at the P1 panel checkpoint; full demo/servo acceptance remains pending. No runtime Python callbacks. |
| WT2 — L3a, W4/W5 | **Implemented local checkpoint:** Bench loads saved/bundled virtual workspace; fixed-target buttons separate requested/reported position and raw-linked status. Explicit Start/Advance100 ms/Stop/New run; reads/navigation never advance time. Bounded60 s/256 commands, last64 display and explicit passive recovery after lost replies. | WT1; focused tests/build/aggregate/review plus bounded macOS native visual walkthrough pass. Settings-return accessibility-tree omission remains a follow-up; physical/other-OS/load acceptance pending. Manual stepping, not host pacing. No designer or broad UI overhaul. |
| WT3 — H2b/H2c, A2, L3a | **WT3a software implemented:** copied named targets bound before first Arm, native resolution and numeric-bypass refusal. **WT3b2:** growing required audit on one continuous connection, bounded live command history/ACK state and full-prefix paged reopening; fresh grant/audit boundary per move, current-cycle Disarm/settled outcome before re-arm. Native64 MiB budget reserves a whole cycle; capacity refusal leaves capture connected. **WT3b3/b4:** opt-in host/native neutral500→400..600 policy, explicit saved operator preflight, canonical neutral button and generated reduced-range presets. Default disconnected and virtual profiles stay separate. Next: representative long-run/native visual acceptance and separately authorized servo verification. | WT2 plus fresh hardware identity/ownership and [servo preflight](../hil/docs/servo-actuator-preflight.md), verified power/pinout/GPIO/image and independent power-off. No hardware action, auto-arm or motion authorized here. Reported model position is not shaft feedback. |
| WT4 — L3i/L3j, M4 | **WT4a implemented:** [one cyclic virtual motor workspace](plans/python-cyclic-motor-workspace.md), split Python signal/message/panel definitions, strict version3 JSON, native periodic execution and raw-linked chart. Versions1/2 remain one-shot; physical copying refuses cyclic input. Later shared-owner core acceptance supersedes the old interrupted gate. **WT4b implemented, final acceptance tracked in plan:** managed background virtual recording/Save/owned reopen in Bench and MCP, not display-row export. Later expand only against concrete receive rules/native scaffolding. | Only exact standard Classic0x100/DLC3 target-u16 layout, manual virtual time60s/256 input actions. No arbitrary Python expression compiler, live Python runtime, generic codec, physical cyclic sender or second scheduler. Broader timing/rule semantics need their own bounded contract. |
| WT5 — L3a/L3j | Authoring convenience: the [Python editor-support tracer](plans/python-authoring-editor-support.md) adds static hints for the bundled examples. An initial [VS Code companion](plans/vscode-workspace-validation.md) validates saved virtual-motor workspaces via the existing CLI; later consider richer help, panel building and an optional integrated editor against a real workflow. All target the same supported definitions. | Static checking is not runtime validation or full completion for dynamic action IDs. Interactive VS Code acceptance remains open; no arbitrary Python-source round-trip or editor/framework prerequisite for WT1/WT2. |
| WT6 — L3b, M4/M5 | Later custom native-model tracer: typed inputs/outputs, parameters, initialization/reset and explicit step timing; prove one C or Rust model before selecting an ABI/loader. Keep architectural awareness of external/generated models such as MATLAB models. | A concrete behavior not covered by built-ins. No C/Rust plugin parity, MATLAB importer, model compiler or hard-real-time guarantee selected now. |

After the first useful virtual workspace/panel, return to continuous-recording
acceptance (**M2a/R2L**) rather than making WT4–WT6 prerequisites. WT3 physical
preparation can proceed only within its own safety/authority gates. Physical
CAN FD/LIN retain their separate existing scopes; a Classic-only motor example
does not narrow the core's CAN-FD support or flatten future LIN semantics.

### Previous ordering — 2026-10-19 (historical)

Current user decision: merge verified diagnostic tooling and synthetic fault
coverage as a software-only outcome; keep [physical incident #86 OPEN](https://github.com/floewald/cansim/issues/86).
Latest EN-only native run saved166frames/clean Stop/finalized1325records, but
did not reproduce or fix the intermittent silence. GPIO0 cannot be securely
gripped; further physical root-cause work waits for a new discriminator or
natural recurrence. The [fresh FTA and signature composition](plans/native-handshake-diagnostics.md#fresh-context-fault-tree-review--2026-10-19)
separate observer-only failure, pre-request interruption and explicit Failed.
No speculative reset/watchdog/timeout repair. Verified tooling is delivered via
[PR #87](https://github.com/floewald/cansim/pull/87); merge/main sync precede a new
bounded UI slice. User-reported BME280 module is deferred; no
sensor firmware, wiring or I2C/SPI feature is added now.

### Earlier investigation checkpoints (historical ordering)

Latest: native same-boot receive/Stop and finalized296-frame recording pass;
intermittent cause remains open. Operator is away from HIL; GPIO0/BOOT probe
verification waits for their return, with no automatic hardware retry. A
[local support-report slice](plans/local-support-report.md) now implements
closed-attempt sanitized export and explicitly opted-in bounded diagnostics.
It is not persistent crash collection, automatic upload or a fault repair.
Keep related work on the unmerged investigation branch.

The subsequent native Connect reproduced handshake silence. The
[reopened investigation](plans/native-handshake-diagnostics.md) supersedes the
operational closure below: one coordinated analyser/native measurement captured
all48 request bytes at RX0, no observable TX0 reply; offline gateway analysis
next, without speculative repair. That requested local report now has the
bounded implementation above; serial diagnostics are not a general crash reporter.
One subsequently authorized CLI comparison received62 frames after an observed
ROM `TG0WDT_SYS_RESET`; preserve the [reset evidence](../hil/fixtures/native-handshake-paired-2026-10-18.md#separately-authorized-cli-comparison).
Do not call it a UI-only defect or same-state recovery; watchdog analysis next.
Runtime diagnostic preparation is now software-verified at4409bb5: separate
normal guarded GPIO25 progress profile,29 host checks, unchanged watchdog
configuration, actual isolated images/manifests and core gate PASS. No flash
or root-cause repair; [bounded diagnostic HIL](../hil/docs/gateway-runtime-progress.md)
is next after its named approval/preflight and selected-revision build check.
That [first diagnostic HIL step](../hil/fixtures/runtime-progress-2026-10-18.md)
now passes deployment/61-frame receive/runtime-progress observation, but does
not reproduce the watchdog. Diagnostic firmware remains installed; normal
restoration or a same-boot condition experiment is the next scoped decision.

The gateway investigation is operationally closed at the user's request as
suspected wiring/connection-related, with exact historical cause unconfirmed.
[Recorded evidence](../hil/fixtures/gpio25-observer-2026-10-18.md) now covers
instrumented startup/Failed discovery and normal guarded restoration: 60 CAN
frames, clean Stop and independent reopen of 453 records. Normal e5606f4 gateway
firmware remains installed; ECU unchanged, servo absent. No native UI acceptance
or causal wiring regression is claimed.

Next outcome: user starts the actual Tauri app and we verify the existing
guarded-v2 receive/chart/optional finite recording/reopen workflow. Inspect
explicit source/setup first; a new native Connect needs its scoped bench/
ownership preflight. No Arm/target/servo in this first walkthrough. Preserve
the existing fake/source-independent tests and repair observed defects with
regressions; do not reimplement the already-bound native path or repeat the
completed CLI proof. UI polish, docking, long-running recording and panel/
rest-bus authoring remain separate outcomes.

## Previous checkpoint — 2026-10-17

The [first native receive attempt](../hil/fixtures/native-guarded-v2-startup-2026-10-17.md)
failed before Ready, with three locally accepted Discover writes and no positive
reads. Cause remains unknown. The [small native diagnostics slice](plans/native-guarded-v2-diagnostics.md)
adds opt-in bounded original I/O capture/export without changing handshake or
permission. Next physical gate is one explicitly approved diagnostic Connect
with paired UART evidence, not a timeout workaround or another routine retry.

The approved prototype is integrated (PR #69); the
[actual Tauri entry composition](plans/native-workbench-composition.md) now
uses existing Rust virtual data for chart/messages/selected frame/example
summary, with a left searchable signal table and compact chart tools. Native
window walkthrough remains pending; docking/floating, trace overview navigator,
layered charts and configured node grouping are follow-ups, not implemented
by this layout. The [first guarded-v2 native binding](plans/native-guarded-v2-monitor.md)
adds explicit setup, passive bounded observations and separate capture Stop,
resource join and command-audit finish. The [recorded command binding](plans/native-guarded-v2-control-recording.md)
adds explicit selection-bound Arm/target/Disarm/cancel, optional whole-attempt
trace and independent finalizers. The [same-source chart binding](plans/native-guarded-v2-chart.md)
adds strict motor-status projection, stable capture-relative time and linked
received markers/raw rows. Combined native HIL acceptance is next; no new
physical attempt is implied.

Headless guarded-v2 now has one freshly approved
[physical recorded-cycle pass](../hil/fixtures/session-v2-guarded-2026-10-17.md):
gateway-only flash, target 725, controller success and later ECU status target
725/actual 13, clean Stop, independently reopened 11-entry audit and 90-record
trace with 5 CAN frames. Gateway remains guarded-v2; ECU unchanged, servo
absent. This supersedes earlier pending headless/deployment wording below, not
native/UI acceptance or servo-motion proof. Native monitor setup is now
software-bound, including controls/optional trace and same-source chart. Native
visual/physical acceptance remains separate.

The [current roadmap](plans/mvp-milestone-roadmap.md#current-delivery-order--2026-10-15)
supersedes the historical triage order below. RX-v2 has two bounded HIL passes;
baseline SDK packaging is repaired. Finite V2.4 archive/reopen and bounded
storage are implemented; [whole-attempt background RX attachment](plans/session-v2-recorded-owner.md)
has software composition evidence; native recording acceptance remains open.
Its [CLI composition](plans/session-v2-recording-cli.md) now records the synthetic
demo and provides a finite receive/store/reopen command. One freshly authorized
[HIL recording run](../hil/fixtures/session-v2-recording-2026-10-16.md) passes:
61 real frames, 465 acknowledged/reopened records and clean Stop. Long-running
hardware acceptance remains open. The [growing application/native path](plans/native-growing-recording.md)
now has software evidence for bounded live handoff, producer-bound finalization,
Settings-bound size/linked-trace budgets and owned page inspection alongside
independent required audit. [Unrecorded native monitoring](plans/bounded-unrecorded-monitor.md)
also drains settled batches into bounded display without a hidden raw journal;
legacy finite CLI APIs remain intact. Indexed ranges and
representative load/soak remain separate next work; no long-duration HIL claim.
The [headless load checkpoint](plans/recording-load-probe.md) measures bounded
disk-independent bursts, delayed storage and sequential page scans before any
index-contract change. It is not physical load or real-duration soak acceptance.
PRs #49/#50 generalize provider–consumer checks and add bounded offline RX-v2
record pages (542-test software gate; no new HIL). The
[demo delivery checkpoint](plans/demo-delivery-checkpoint.md) fixes the remaining
bounded TX/RX/recording demo scope and effort ranges. The accepted
[measurement-run direction](architecture/measurement-run-policy.md) distinguishes
normal Start/Stop measurement, explicit physical scope, optional trace recording
and required command audit. Current wire/bench guards are unchanged; the next
guarded host slice must apply this distinction, not a universal recorder fault.
The [explicit guarded-result observer](plans/session-v2-guarded-observer.md)
is the first host checkpoint: same v2 intake, typed RX/TX result evidence and
immediate fault propagation, with RX-only defaults unchanged. It has no command
dispatch API; pending intent/required audit and platform/native work remain.
The [single-command correlator](plans/session-v2-command-correlation.md) now
matches exact prepared/settled writes to scoped result evidence, with sticky
uncertainty and no send method. It composes actual C results with the existing
owner/archive consumers. The separate fixed owner below composes persisted
intent and the acknowledgement/revalidation barrier with dispatch; no complete
native/physical guarded demo is implied. User-selected H2 UI vocabulary is
Arm/Disarm, with permission help and unchanged one-use guards.
The [required-audit storage proposal](plans/required-command-audit-contract.md)
selects the user-approved compact companion (option A), independently of the
optional full trace. The [finite audit writer/reader](plans/guarded-audit-companion.md)
preserves intent, dispatch uncertainty, linked evidence and typed decisions;
the [asynchronous worker](plans/guarded-audit-worker.md) now supplies bounded
FIFO admission and exact writer/run/index/content persistence ACKs. Real
C-produced results survive worker → writer → reopen → historical correlation.
The [fixed guarded owner](plans/guarded-v2-owner.md) composes exact ACK with
intake-first, post-ACK policy revalidation and a reserved finite command cycle.
Audit failure preserves original in-flight results and explicit valid Disarm
with unsaved-gap reporting. Actual C/real writer/reopen contracts cover it;
the separate [guarded ESP profile](plans/guarded-v2-esp-profile.md) now supplies
the software-tested controller seam and isolated build/manifest identity.
Explicit host deployment selection, native and fresh HIL attachment
remain pending. A historical ACK never grants permission on a new connection.
The [background guarded worker](plans/guarded-v2-background.md) now consumes
that existing owner with passive views and a bounded revision-checked mailbox.
It performs no setup/open/discovery itself and does not migrate native controls.
Its [optional full trace](plans/guarded-v2-full-trace.md) now records original
whole-attempt evidence independently of required audit and display eviction.
Explicit trace admission close leaves an unfinalized prefix; interval recording
and indefinite capture remain open. A separately named
[guarded serial transport](plans/guarded-v2-serial-binding.md) now forwards only
the existing typed capture/fixed-TX grammar; the RX adapter still refuses TX.
Next is explicit application setup/native binding and its fresh HIL acceptance,
not another command-policy implementation or implicit firmware negotiation.
User-facing Arm/Disarm wording is restored without changing permission semantics.
It keeps long-running recording and panel/rest-bus authoring separate rather
than continually expanding the first demo. Paging is still a sequential finite
scan, not a long-running disk index.
Hardware/Bench setup and UI remain discussion gates, explicitly left
open by the user; later move the motor demo into an explicit example project,
retaining fixtures for tests/offline use. Guarded TX, long-running recording, configurable rest
bus and second adapters remain staged milestones, not completed UI features.

This is the product backlog while the project is small. It is intentionally
**decision-gated**: no item below implies that we have already chosen the
underlying architecture. When an item is selected, turn it into a small plan or
GitHub issue with the same acceptance checks.

Current evidence is tracked separately in
[discovery findings](discovery/workflow-findings.md). Items remain open until
we have enough non-confidential examples and workflow knowledge to make the
corresponding decision.

For the broader goal, current evidence, milestone exits and hardware feedback
points, use the [MVP milestone roadmap](plans/mvp-milestone-roadmap.md). Its R0–R6
labels group these existing items; they are not a second implementation backlog
or newly accepted architecture decisions.

## Next-slice triage — 2026-10-09

**2026-10-10 user-selected return point:** prioritize the
[shared live session](plans/shared-live-session.md): one connection owner for
guarded commands, receive observations, passive chart queries and recording.
S1's bounded passive live-feed component is now implemented with deterministic
tests, not native integration; PR #9 integrated it. The integrated foundation
is [S2a ownership and stress cases](plans/connection-ownership-foundation.md):
distinct resolved resources, fail-closed fallback and bounded shared reservations.
S2a is integrated at `2d0ee65`; [S2b incremental H2 state](plans/incremental-h2-state.md)
separates lifecycle/diagnostics from bounded display history before concurrency.
The [S2 background duplex component](plans/background-duplex-owner.md) now
implements autonomous supplied-port intake, a guarded bounded mailbox and
passive views with scripted transport tests. The
[ESP binding and bounded terminal bench](plans/esp-h2-duplex-binding.md) now
connect the real codec; [early HIL acceptance](../hil/docs/h2-duplex-verification.md)
is the immediate checkpoint, not deferred until the complete demo. The first
background HIL receive run demonstrated real traffic but failed clean acceptance
on a latched startup framing fault. Prioritize
[H3b evidence readiness](plans/startup-evidence-readiness.md): bounded original
ingress/request capture and deterministic attachment scenarios before a repair
claim or further diagnostic repeat. Attachment scenarios are integrated in PR #15;
[opt-in diagnostic capture](plans/bounded-serial-diagnostics.md) is implemented
in software. One [original-byte run](plans/startup-capture-findings.md) now
reproduces two startup rejections followed by valid traffic; clean acceptance
failed, byte origin still unknown. Next promote a tiny approved regression and
decide startup readiness/correlation semantics before a demonstrated repair.
Do not suppress the fault; original cause
is unknown and TX additionally needs the verified H2 firmware profile. Native
binding and multi-device maps/resolution remain open, then S3/S4's finite
recorded/native guarded loop. Those integrations remain planned, not delivered.
The current separate H1 recorder/H2 controls remain mutually exclusive; do not
remove the lease or open a second reader. H1 recording UI-only work is deferred.
Then deliver **M2a/R2L** before further visual polish: no preset duration/fact
limit, bounded memory/queue, chunk/index storage and range reopen, explicit
resource failure. A selected real 48-hour soak remains separate acceptance,
not a promise made by deterministic timestamp simulation. The plan owns the
checkpoint order; the existing backlog IDs remain the product anchors.

M2a also requires recording Settings for maximum trace-segment size and
explicit stop-versus-next-linked-trace policy, separate from total run budget.
Rotation is not a disk-full remedy; default history is never silently deleted.
Byte accounting, finalization reserve, segment linking and failure tests belong
to L1. These settings are approved direction, not implemented controls.

This orders existing items, not a second backlog. "Ready" means ready to write
a small implementation plan, with harness checks/review still required. This
planning work opens no ports, flashes no boards and grants no transmission.

### Software-first queue

| Order / anchor | Outcome | Acceptance / boundary |
| --- | --- | --- |
| 1 — W3a | Migrate existing H1/H2 receive views to the shared engineering chart. | Fake receive updates move markers/values; unchanged samples remain visible; explicit loss, scope changes and time resets break connectors; selection links retained raw facts. Empty data is not zero. Preserve physical source labels and authority controls. No new TX, recorder or ARXML claim; native ESP rendering still needs W3b/H2c. |
| 2 — W3a | Implement accepted chart interaction controls; optional overlay is a separate checkpoint. | [Follow window](plans/chart-follow-window.md) supports sample-driven following, pause/resume and fit-history. [Time navigation](plans/chart-time-navigation.md) adds bounded button/keyboard pan/zoom, reset and help. [Pointer navigation](plans/chart-pointer-navigation.md) adds background drag, anchored wheel and click-versus-drag guards; [stacked readability](plans/chart-stacked-readability.md) preserves minimum lane height with bounded plot/legend scrolling. Transforms preserve source values/raw links and do not change capture/freshness. Native gesture/load acceptance and layered value axes remain later. See the [accepted direction](plans/browser-engineering-chart.md#accepted-follow-up-direction). Docking is separate. |
| 3 — W3 | Implement a bounded latest-message monitor alongside ordered trace/graphics. | [Virtual foundation and desktop table](plans/latest-message-monitor.md) implemented: latest raw frame and exact observed count in one complete supplied journal, explicit excluded observations and virtual-time age per typed CAN identity. Raw selection links trace/chart without fetching unloaded pages. Physical retention/count invalidation and freshness still need a separate plan; no inferred ECU identity, physical whole-history count or automatic hardware action. |

Select one row at a time. Row 1 was the first checkpoint; D3/T4 workload measurements
follow the selected rendering path; low-rate tests cannot prove high-rate or
two-day capture. The third row's reviewed semantic plan and application
foundation and completed-session desktop table are implemented, not its physical
monitor or live freshness.

Row 1's software presentation checkpoint is now implemented and fake-polling
tested; see the [live receive-chart evidence](plans/live-receive-engineering-chart.md).
Native ESP acceptance remains open. Row 2's first follow-window checkpoint is
also implemented. The user returned to chart work for its button/keyboard
time-navigation and pointer-gesture checkpoints; native gesture acceptance and
value-axis interactions stay queued. **The user-selected
H3c fault-verification detour passed its two bounded HIL checks**, tracked in the
[bounded fault-bench plan](plans/hil-fault-bench.md); H3b startup causes remain open.
After separately approved main integration, the return point is
R2/M2/H2d recording controls/health and analysis, then R2L long-running capture;
this does not mark the remaining chart/latest-monitor work complete.

The user deferred the
[chart toolbar/ribbon design discussion](plans/chart-time-navigation.md#requested-design-checkpoint-after-mousetrackpad-navigation)
to continue independent software work. Minimum stacked heights/scrolling are
now implemented, as is row 3's completed virtual desktop projection. The
[finite recorder application checkpoint](plans/finite-recording-controls.md)
adds explicit Stop and typed health without UI/hardware changes. The user chose
an app-managed recording directory with a persistent Settings override; the
[storage checkpoint](plans/recording-storage-settings.md) implements that
preference, not capture. The
[finite workspace checkpoint](plans/finite-recording-workspace.md) now implements
application-owned handles/destinations, Stop/finalize/health/reopen and bounded
retention through fake-event/real-file tests. The
[native fake-source controls](plans/native-finite-recording-controls.md) now
wire dedicated worker ownership, Start/manual Advance/Stop/Finalize,
health/reopen and metadata-only Forget to a small Analysis view. Native
window/OS acceptance and live ESP intake are next; persistent catalog and
long-running capture are not included. No live source is opened by this workspace;
physical/latest freshness is a separate contract. The current
equal-weight buttons remain provisional; agree on grouping, action versus mode
styling and accessible state feedback before redesigning them.

Before returning to live intake, the known
[H2 read-batch evidence loss](plans/h2-read-batch-evidence.md) is repaired in
software: valid surrounding observations/results survive an item error, and
new Arm/Apply remains fault-latched. Native/HIL acceptance, durable fault export
and H3b startup causes are not established by this repair.

The [source-failure prerequisite](plans/recording-source-failure.md) now lets
capture/workspace owners fail interrupted input without finalization, fabricated
CAN facts or overwriting earlier writer uncertainty. The passive CLI maps
open/handshake/read errors to it. The
[background finite owner](plans/background-recording-owner.md) now implements
independent intake, a retained source lease, Stop/join-before-finalize and
first-cause failure handling with channel-driven sources and real-file tests.
The [native H1 binding](plans/native-h1-recording-binding.md) adds the receive-only
adapter source and native background recording commands, plus conservative
app-instance gateway exclusivity shared with H1/H2. Frontend recording
controls, shared live-view integration and explicit ESP acceptance were the
previous return point; the shared-session plan above now comes first. Do not feed
the recorder from UI polling or open a second reader for its chart. Source health
is process-local, not a durable fault export. The existing CLI baseline does
not prove the new native binding. No new hardware evidence is claimed.

### Decision-gated work already in the backlog

| Anchor | Useful next planning work | Needed before implementation / physical proof |
| --- | --- | --- |
| M2/H2d | Native recording start/stop, health and offline reopen. | Finite first capture profile, storage/admission bounds, stop/drain/failure semantics and supported evidence export. Long-duration capture is separate; physical recording needs an ESP run. |
| F4/M4, W4/W5 | Minimal saved virtual project and one periodic/receive-triggered rest-bus example. | Schema/import references, runtime start/pause/step/stop, supported rules, deterministic ordering and validation. Physical rest-bus TX stays outside this virtual slice. |
| L3a/L3i | One reusable panel: target input/action, observed position and status; WT1/WT2 above. | Versioned widget/binding format, command versus observed feedback, validation and virtual preview. Python definition generation is the selected first authoring tracer; live scripting/native plugins and a DSL remain unselected. Renderer before designer. |
| H3a/L3c/L3j | Small read-only diagnostic export; curated authoring docs/examples. | Bounded schema and private/unavailable-data handling; API/MCP access policy before external transport. Panel authoring docs need neither Python nor embedded chat. Generated content grants no authority. |
| A1/A2/H2a/L4 | Generic CAN sender and one second-adapter acceptance profile. | Intent, capabilities, rate/queue limits, cancellation, authority/audit and controller-versus-ECU evidence. Vector needs exact device/SDK/licence/OS discovery; no macOS support assumption. Generic physical TX requires separate HIL. |
| D8/L10 | Original-ESP32 debugger experiment: matching symbols and ESP-Prog-2/OpenOCD/GDB candidate. | Purchased probe/firmware, wiring, tools, debug eligibility, watchdog/halt effects. Standalone debugging first; Cansim read-only backend before breakpoint controls. Product integration remains after usable CAN workbench/initial LIN. |
| D5/L5 | Minimal virtual LIN profile after CAN workbench acceptance. | Master/schedule, response/checksum and LDF scope. Physical proof requires a LIN interface, not the current CAN transceiver. |
| H2b/L8 | Actuator and later sensor preflight. | Servo supply/connector/GPIO/independent power-off; identify any current/voltage/position sensor and its evidence schema. Simulated position is not shaft feedback. |

### Hardware checkpoints, not software blockers

- W3b/H2c: native ESP receive/chart walkthrough, then the separate guarded
  target/status/Disarm lifecycle. Reconfirm roles/profile, avoid concurrent
  serial readers, save bounded evidence and regress unexpected behaviour.
- M2/H2d/H3: selected physical recording/recovery acceptance; software tests
  prepare it but do not prove physical completeness.
- H2b and later L10: independent servo/debugger preflight and movement/debug
  evidence. Supply availability and a probe purchase do not block row 1.

Use the [bench inventory](../hil/docs/hardware-inventory.md) for availability
and uncertainty. Broader protocols, full debugger controls, drag-and-drop,
AI chat/RAG infrastructure and custom hardware are outside row 1.

## Discovery — do now

| ID | Outcome | Done when |
| --- | --- | --- |
| D1 | Inventory real workflows and non-confidential artifacts. | We know which DBC/ARXML/ASC/BLF samples, bus types, tools, panels, CAPL uses, diagnostics, and CAN FD use cases are must-have, later, or out of scope. |
| D2 | Study the open-source landscape. | First-pass findings are documented in [open-source landscape](discovery/open-source-landscape.md). Revisit before selecting any dependency, copying code/assets, or promising a compatibility profile. |
| D3 | Define a representative workload. | An initial deterministic mixed CAN/CAN-FD virtual profile is recorded in the [D3 workload plan](plans/d3-representative-virtual-workload.md): channels, rates, duration, burst, trace experience, and non-claims. Real non-confidential data may revise it before a release performance commitment. |
| D4 | Inventory the ESP32 bench. | Exact boards, CAN controllers, transceivers, pinout, power, termination parts, and possible CAN FD support are recorded. |
| D5 | Discover LIN use and hardware. | We know whether LIN is needed for tracing, rest-bus simulation, diagnostics, or testing; identify LDF use, master/schedule-table requirements, and the colleague's actual Vector interface/piggies. |
| D6 | Classify CAPL and AI/privacy needs. | We know which CAPL responsibilities are panels, simple simulation, complex behavior, diagnostics, tests, or analysis; establish whether Python is allowed and which model/data-sharing constraints apply. |
| D7 | Define the trace corpus and retention policy. | Small Cansim-owned virtual golden traces, anonymised physical-bench evidence, generated/local artifacts, metadata/provenance, expected outcomes, and repository/privacy rules are documented. |
| D8 | Discover ECU internal-variable inspection/debugging needs, inspired by winIDEA. | Identify target MCU/toolchain, available debug probe/interface, symbol/build artifacts and permitted backend/OS/licence use. Clarify whether synchronization means aligned variable/bus timelines, source navigation from runtime evidence, or trigger-driven debugger control. Distinguish live variable measurement from halted debugging, and read-only inspection from variable writes, breakpoints or stepping. Select one concrete bench use case before choosing an integration. |

## Foundation contracts

| ID | Outcome | Depends on | Done when |
| --- | --- | --- | --- |
| F0 | [ADR 0003: protocol-family boundary](adr/0003-protocol-family-boundary.md). | D1/D5 inform later protocol acceptance profiles. | Shared session/recording/clock concerns are separated from CAN and LIN protocol semantics. We avoid a misleading generic `Frame` type. |
| F1 | ADRs: CAN frame/event contract. | F0, D4 | F1a is decided by [ADR 0004](adr/0004-tagged-can-session-journal.md): a tagged session journal keeps raw frames, observations, transmit lifecycle, controller/loss, and audit facts distinct. F1b.1 is decided by [ADR 0005](adr/0005-v1-can-frame-forms-and-extension-seam.md): Classic data, Classic remote, and CAN FD data are the closed v1 frame forms. F1b.2a is decided and implemented by [ADR 0007](adr/0007-virtual-can-journal-and-logical-transport.md): a virtual-only lifecycle, provenance, in-memory journal, and single monitor observation. F1b.2b still defines physical capture/TX echo, adapter capabilities/results, controller/loss facts, and explicit unsupported cases. |
| F2 | ADR: time, simulation, and replay. | F1 | F2a is decided and implemented by [ADR 0008](adr/0008-initial-discrete-virtual-time.md): session-relative integer virtual time and monotonic manual advance. F2b.1 is decided and implemented by [ADR 0009](adr/0009-session-owned-virtual-scheduler.md): session-owned wake-up scheduling, phase/tie-break order, no-drift periodic work, and no-skip time movement. F2b.2 still defines seeds, replay modes, and virtual-versus-hardware time semantics. |
| F3 | [ADR 0010: recording truth](adr/0010-recording-truth-and-projection-boundary.md). | F1, D3 | The virtual-first truth/projection boundary, bounded admission, gap/health semantics, and durable lifecycle are decided. T2.2/T2.3 implement private durable virtual storage and read-only inspection. Continuous physical capture and representative workload evidence remain open; physical snapshots are not a live recorder. |
| F4 | ADR: workspace and simulation configuration. | D1 | Owned file format, schema/migrations, path rules, imported artifact policy, and fixture provenance are defined. |
| F5 | ADR: automation, privacy, and physical-bus safety. | F1, D6 | Virtual versus hardware capabilities, arming/disarm, session expiry, rate/ID limits, audit record, local API access, script boundaries, workspace trust, and data-sharing rules are defined. |
| F6 | Toolchain and local-validation contract. | D3 | F6a is decided and implemented by [ADR 0006](adr/0006-rust-core-bootstrap-and-local-quality-gate.md): pinned Rust, Cargo workspace, `cargo xtask`, deterministic tests, and offline docs checks for the Rust core. **F6b subset implemented:** verified Node 24.21.0/npm 11.19.0 reference, lockfile installs, complete browserless frontend gate and statically validated optional PR/main CI mirror, deliberately disabled to preserve free minutes. See the [DevOps checkpoint](plans/devops-local-gates.md). Native/platform/load acceptance, coverage when justified and later opt-in hardware integration remain open; no hosted pass is claimed. |
| F6d | Dependency advisory triage, separate from reproducible tooling. | F6b | **Local demo-branch checkpoint,2026-10-25:** update only source-map-js1.2.1->1.2.2 and Vite7.3.6->7.3.7, with red/green real-consumer regression, reference clean install/build/full frontend suite and zero known findings in fresh full/production audits. [Receipt and exposure limits](plans/python-defined-motor-workspace.md#related-desktop-dependency-repair--2026-10-25). Unmerged; not a security-completeness guarantee. Future audits and Dependabot remain separate from reproducible tooling; no automatic audit fix or repository-setting change. |
| F6c | Draft version/release identity — deferred. | First shareable testable draft; F6b | Before distributing the draft, agree product pre-release naming, tags/changelog, platform artifacts and firmware/protocol/schema compatibility reporting. Until then use exact commit/dirty provenance, not new release branches or version automation. See the [Git workflow](engineering/git-workflow.md#versioning--deferred-until-the-first-shareable-draft). |
| F7 | DBC and ASC compatibility profiles. | D1, F1 | Supported semantics, import/export failure behavior, round-trip meaning, and licensed fixture rules are published. |
| F6e | Local error/support-report export; later crash/error persistence. | Existing bounded diagnostics; privacy/corpus policy | **Requested, not implemented.** Export build/process identity, structured attempt errors and explicit evidence limits; missing firmware identity stays unknown. Local create-new bounded output, sanitized metadata by default, explicit raw attachments/sharing, no automatic upload or hardware side effects. Tests cover limits, missing artifacts, privacy and storage failures. Hard-kill/OS crash collection is separate. See the [bounded proposal](plans/native-handshake-diagnostics.md#requested-follow-up--not-implemented). |

## Tracer bullets — prove the risky assumptions

| ID | Outcome | Depends on | Done when |
| --- | --- | --- | --- |
| T1 | Deterministic virtual motor network. | F1b.2a, F2b.1, F6a | A bounded motor ECU fixture proves Classic-CAN command/status behavior, a CAN-FD event path, exact event order, periodic traffic, and a clean extension seam for later controlled faults—without wall-clock waits. See the [tracer-bullet plan](plans/motor-virtual-ecu-tracer-bullet.md). |
| T1.4 | Virtual trace-query probe. | T1 | A fixture-scoped application query exposes bounded, cursor-paged raw observations from the canonical journal without changing simulation state. It prepares T2/T4; it is not recording, replay, an audit export, a desktop UI, or the full M1 trace workflow. See the [trace-query plan](plans/virtual-trace-query-probe.md). |
| T2 | Recording/replay load probe. | F1–F3, D3 | The representative workload measures gaps/loss, memory, disk behavior, and replay correctness against F3. A later explicitly planned long-duration profile tests bounded working memory, chunk/index growth, disk exhaustion and range reopen; current bounded prototypes do not support two-day capture. |
| T2.1a | Bounded virtual pre-admission reference. | T2.0 | A new-session-only coordinator reserves the complete transport effect before one declared virtual operation mutates its source, exposes only coordinator-local health, and drains complete typed facts in canonical order. It makes no recording identity, canonical health/gap/error, durable, replay, UI, or hardware claim. |
| T2.1b | Recording identity and canonical health facts. | T2.1a | **Implemented virtual reference:** application-supplied recording identity, protected typed start/backpressure/write-failure/confirmed-persistence-gap evidence, and healthy/degraded/failed/unclean status before durable storage. No final marker, durable commit, replay, or physical-source-fidelity claim. |
| T2.2 | Durable virtual-recorder tracer bullet. | T2.1b | **Implemented private local adapter:** a newly-created directory can retain one managed virtual Classic/CAN-FD attempt as integrity-protected typed chunks and report either a local `file-sync-all-succeeded` finalization or an unclean verified contiguous prefix. It is not replay, a public/interchange format, a universal power-loss guarantee, physical capture, or workload evidence. See the [T2.2 plan](plans/t2-durable-virtual-recorder-tracer-bullet.md). |
| T2.3 | Read-only analysis replay. | T2.2 | **Implemented private local inspection:** the adapter validates and returns bounded immutable typed historical-fact pages from a finalized artifact or verified unclean prefix; the application owns opaque in-process cursors and the CLI renders one page. It neither re-runs a fixture nor transmits, writes, repairs, indexes, decodes signals, or wires a desktop UI. See the [T2.3 plan](plans/t2-read-only-analysis-replay.md). |
| T3 | DBC/ASC semantics probe. | F1, F7 | Licensed sample fixtures decode and round-trip according to the documented semantic profile. |
| T4 | Desktop trace-rendering probe. | T1, D3 | The initial low-rate fixed-preset Tauri tracer renders raw trace rows, latest motor state, and a raw-linked chart. It still needs D3's representative workload to prove bounded/paged delivery and rendering without changing the virtual journal or simulation. Record a reproducible native baseline for host-receipt-to-view latency, input/zoom latency, render cost, CPU/memory, page-query time and visible loss; rerun for affected performance-sensitive changes, not every cosmetic edit. See the [measurement proposal](plans/d3-representative-virtual-workload.md#measurement-proposal-for-t2t4). |
| T4b | Desktop recording-analysis tracer. | T2.3, T3 | The [saved virtual recording slice](plans/saved-recording-signal-analysis.md) shows page-bounded original facts and raw-linked motor-target-v1 status samples using the same application projection as MCP. General definition-based signal views, full-history queries and other profiles remain open. No replay, physical capture or completeness claim. |
| T5 | Local automation API probe. | T1, F5 | A structured external client can safely inspect and control a virtual session with audited capabilities. |

## MVP — virtual workbench

The workbench foundation is the next product increment. It deliberately uses
the current deterministic motor fixture to make the real engine understandable
before adding a generic sender, rest-bus configuration, or a panel designer.
See [the workbench-foundation plan](plans/workbench-foundation.md).

User review of the [fresh UI trial](plans/servo-workbench-cycle.md) on
2026-11-01 selects Bench for setup and Run for controls/live data, with panel
editing inside Run and persistent project operations. The motor profile is an
example, not the general application model. Follow-up under M4/W5/L3a: add
participants, explicit physical/simulated roles per participant, multiple
network bindings, and diagnostic rest-bus behavior. Message trees must scope
identity by network and node before showing message/signals; a disconnected
physical node must not silently acquire a simulated replacement. These runtime
capabilities remain open; the trial currently shows only its known command/status
bindings. The bounded Python-to-bench round-trip now previews/applies generated
version-2 setup/panel JSON, with the same inert composition through the read-only
API. Original Python editing stays external; rich widgets, cyclic imports and a
persistent source-folder link remain later work.

| ID | Outcome | Depends on | Done when |
| --- | --- | --- | --- |
| W1 | **Implemented fixed application read model:** saved/editable project-manifest decision remains later. | Read-side F4 scope, T1 | The application exposes the existing `motor-v1` logical bus, simulated actors, command-only DBC, selected completed preset, source labels and stable identities without a UI-owned duplicate model. Tests prove unknown selections and passive reads for both presets. Classic commands/FD status are distinct from the Classic-only ESP `motor-target-v1` fixture and no physical bitrate is claimed. |
| W2 | Basic virtual workbench shell. | W1, T4 | **First presentation checkpoint implemented:** Hardware / Bench / Operate / Analysis navigation, contextual toolbar and System / Dark / Light themes around existing fixture views. The narrow left activity-bar trial puts on-demand full-width Settings at its bottom; no wide sidebar opens by default. The header View disclosure toggles existing charts/raw traces without unmounting visited tools; live node monitoring remains W3 work. Hardware/Bench remain placeholders, and the full W1-backed topology/trace/inspector/health composition is open. Physical controls remain separate and explicitly guarded in Operate; navigation does not grant authority. Chart, frames and control panel together in the main workbench remain an integration slice, not a mutually exclusive tab design. See the [shell plan](plans/workbench-window-shell.md). |
| W2a | Selected detachable views and source-aware multi-monitor layouts. | W2, W3 | Recording/graphics/trace and live-node or bench views can run in independent OS windows, re-dock and restore layouts. Each view identifies its live session or recording; cursor linking is optional and source-compatible. Closing a view must not silently stop capture, recording or change authority. |
| W3 | Linked engineering trace views. | W2, T1.4, T3 | Separate the live message monitor (latest payload/signals, counts and last-received age per scoped CAN identity) from the ordered raw trace (bounded pages/visible rows, pause-follow, time/ID filters). A selected canonical trace fact links raw row, decoded-signal projection, graphics cursor, and inspector, while loss/controller facts retain their distinct meaning. Display row numbers are optional, not the primary identity or a requirement to load all history. |
| W3b | First live ESP tracking walkthrough. | Existing H2 receive path, W2 | **Receive-evidence presentation checkpoint implemented:** distinguish serial open, capability, retained CAN frames and fixture-decoded motor status; regression drives chart/status updates through polling without issuing controls. Both boards reconnected: a five-second passive CLI run received 60 CAN frames and its snapshot reopened. Still verify the native window receives `0x101`/`0x102` before testing Arm/target separately. Initial USB absence is resolved; native UI operation remains open. Current frame count has no freshness, complete-capture or long-duration guarantee. See the [tracking checkpoint](plans/live-esp-tracking-checkpoint.md). |
| W3a | Engineering chart tracer bullet and signal presentation settings. | W2, T1.4; representative load uses D3 | **Low-rate virtual and H1/H2 presentation checkpoints implemented:** shared stacked chart, raw cursor, unchanged-value received markers, grid, right legend and light/dark rendering. Virtual Rust snapshots preview with hardware calls refused. H1/H2 use separate continuity segments with relative device time, original timestamp/raw links and retained-evidence labels; fake polling/selection and authority regressions pass. Native ESP rendering, colour/scaling/precision settings, frame-arrival lanes, zoom/aggregation and representative-load measurements remain open. **Requested follow-up (2026-10-19):** support selecting multiple signals simultaneously; selected curves use a visibly thicker stroke while retaining their signal colours/received markers. Selection is distinct from show/hide and raw-frame/cursor selection; it must not change captured data or acquisition. This is backlog scope, not implemented highlighting. No high-rate claim. See the [browser/chart plan](plans/browser-engineering-chart.md) and [live receive-chart plan](plans/live-receive-engineering-chart.md). |
| W4 | Controlled named virtual actions. | W1, M1 | A user can issue one-off and later cyclic virtual actions through named message/signal intent and application policy, without giving the UI generic physical-frame authority. |
| W5 | Declarative rest-bus simulation v0, implemented in the existing Rust engine. | W1, W4, M4 | Periodic and receive-triggered simulated nodes run deterministically on virtual time, publish typed evidence, and can surround a connected virtual ECU model. C-authored behavior remains a later integration decision, not a parallel scheduler/runtime. |

| ID | Outcome | Depends on |
| --- | --- | --- |
| M1 | Virtual Classic-CAN and CAN-FD session: trace, one-off/cyclic transmit, ID/direction filter. | T1, T4 |
| M2 | Recording/replay with explicit recorder health and failures. | T2, M1 |
| M2a | Long-running recording until operator stop or an explicit resource/failure limit: bounded working memory and queues, chunk rotation/indexing, time-range reopen, visible recorder health and exact/unknown loss semantics. Disk budget/full/slow-write and interruption recovery need selected policies and deterministic tests; representative sustained/burst and long-soak evidence follow T2/D3. Do not silently overwrite history or equate a finite finalized chunk with complete bus capture. This is a separate [R2L milestone](plans/mvp-milestone-roadmap.md#long-running-recording-milestone-r2l), not merely raising the current 4096-fact bound or scrolling the chart. | M2/H2d, F3, T2, D3 |
| M3 | DBC workspace views with clear unsupported-feature diagnostics. | T3, M1 |
| M4 | Versioned declarative network/ECU definitions. The [multi-network checkpoint](plans/multi-network-workspace-architecture.md#selected-delivery--2026-10-29) validates a bounded virtual CAN topology; the [isolated probe](plans/virtual-project-probe.md) exercises bus delivery. The [two-motor tracer](plans/virtual-multiecu-servo.md) composes real behaviors on a shared clock in a finite bundled example. The [configurable motor project](plans/configurable-virtual-motor-project.md) adds saved virtual topology and explicit fixture bindings, with inline AI validation and isolated execution. General project execution, generic behavior authoring, LIN and physical bindings remain open. | F4, T1 |
| M5 | Versioned automation API for the virtual MVP workflows. | T5, M1–M4 |
| M6 | Deterministic virtual fault scenarios across plant, ECU, receiver/logical transport, and controller-state layers, with explicit provenance and deterministic re-run behavior. | M1, M2, M4 |

## Hardware and later expansion

The guarded H1/H2 application/USB/CAN/ECU loop is proved; the next physical
focus is its native UI walkthrough, recovery and recorded-run evidence. The later lanes below are architecture
reminders, **not** parallel work; select one only after the demo and its first
use are stable enough to reveal a concrete need.

| ID | Outcome | Depends on |
| --- | --- | --- |
| H0 | **Completed:** bench-only two-ESP Classic-CAN ping/pong electrical tracer. The fixed low-rate three-ping run proved the isolated wiring/ACK path without claiming Cansim gateway behavior. The separated ESP-IDF project and portable host tests remain the bench artifact; do not grow it into gateway firmware. See [H0 plan](../hil/docs/bringup-pingpong.md). | D4 |
| H1 | **Foundation implemented; isolated H2 loop proved:** typed device/channel/boot/configuration scope, separate device/host time, capability, frame/TX/controller/loss/protocol/health facts, scoped admission, COBS/CRC framing, ESP32 TWAI/UART wrappers, explicit-port host adapter and desktop tracers exist. Passive reception/reopen and the narrow guarded H2 target loop have HIL evidence. Native UI walkthrough, durable continuous physical recording, recovery and generic physical TX remain open. See the [event-contract plan](plans/h1-physical-adapter-events.md) and [lease policy](plans/h1-bench-lease-policy.md). | F1b.2b, physical-time part of F2b.2, F5, D4 |
| H1.1a | **Rust codec and shared-vector document implemented:** bounded COBS delimiter framing, CRC32C, protocol version/type/length limits, request correlation, and recovery at the next delimiter. The portable C implementation and host-vector execution remain H1.1c. Bad or fragmented USB bytes have no CAN effect at this envelope boundary. | H1 |
| H1.1b | **Implemented contract-test seam:** deterministic fake gateway and host integration use the v1 COBS/CRC envelope to exercise fixed Classic-CAN capabilities, ordered facts, byte fragmentation/concatenation, stream gaps, corrupt data, disconnect/reboot, unknown TX outcome, and lease invalidation without serial or ESP32 hardware. See the [fake-gateway plan](plans/h1-fake-gateway.md). It is not firmware payload specification, serial I/O, controller queue, TX, recording, or HIL evidence. | H1.1a |
| H1.1b-P3 | Decide duplicate gateway `TxAccepted` correlation semantics (protocol fault versus explicit retry/attempt identity) and add loss-quantity exact/unknown boundary tests. Do not silently collapse repeated TX acceptance in the fake gateway. | H1.1b |
| H1.1c | **Implemented portable C foundation:** separate bounded v1 gateway-envelope/classification core and exact `motor-target-v1` ECU codec/plant/status/heartbeat core, with standalone CMake host tests against the Rust packet golden vector and documented motor bytes. The gateway boots application-TX-disarmed and has no arbitrary arm API; motor outputs are frame intents, not a controller send. No ESP-IDF, USB, TWAI, serial, queue, physical TX, flash, or HIL claim. | H1.1a, target-position fixture |
| H1.1d | **Implemented guarded firmware wrapper foundation:** separate ESP-IDF gateway and motor-ECU projects wrap the portable C cores; safe images leave TWAI disabled; physical profiles are fixed to 500-kbit/s Classic CAN and require a verified exact board role/port plus `--isolated-bench` for flash/monitor. The receive-only gateway has no TX path. A separate H2-only gateway profile is manifest-bound and can enqueue only the grant-gated fixed motor-target command. The isolated guarded target/status/Disarm loop has been proved; native UI operation and optional servo movement remain separate checks. The motor can publish only fixed fixture status/heartbeat. | H1.1b, H1.1c, isolated H0 bench |
| H1.2 | Source-aware physical session and recording integration. **H1.2a/H1.2b are implemented host-only tracers:** bounded inspection/projection supports separately labelled fake and receive-only ESP32 sources, while a separately discriminated private snapshot save/reopen path preserves that provenance, source-exhaustion, and unclean-prefix truth. It must not weaken virtual recording claims, imply HIL, or implement physical replay. See the [H1.2a plan](plans/h1-physical-session-tracer.md) and [H1.2b plan](plans/h1-physical-snapshot-recording.md). | H1.1b, F3, F5 |
| H1.3 | **Implemented fake-source UI tracer:** the desktop's fixed Motor Bench opens a host-generated, private H1.2b snapshot and visibly labels it `Fake gateway test — not live hardware`; it shows the fixed Classic profile, snapshot/retention state, typed raw facts, explicit loss, and a raw-event-linked target-versus-actual chart that breaks at loss. Its fixture remains non-live; a separate H1.4a panel accepts an explicit port for receive-only live facts. Arm/disarm, Apply/Stop, recording control, and transmit remain unavailable. See the [H1.3 plan](plans/h1-3-motor-bench-ui.md). | H1.2, T4 |
| H1.4 | **Bridge and guarded command loop HIL proved; native UI check open:** the [payload contract](plans/h1-4a-receive-payload-contract.md) separates capability/event ingress from scoped arm/grant/audit commands. Explicit-port H2 serial framing and its manifest-bound gateway profile allow only arm → one validated target → terminal → disarm. Active capability refresh permits host reopen without reboot or authority reset. The isolated application/USB/CAN/ECU loop has been recorded; durable live recording and native-window operation remain open. | H1.1d, H1.2a, F5 |
| H2 | **Guarded physical loop proved; desktop walkthrough open:** capabilities, one target 500, controller success, received fixture position progression to 500, and confirmed Disarm passed on the isolated two-ESP 500-kbit/s Classic-CAN bench. See the [run evidence](../hil/fixtures/h2-guarded-target-2026-10-02.md). Next repeat through the UI, exercise fault recovery, and implement durable live recording/chart correlation. This remains a narrow fixture demonstration with no generic physical sender. | H1.2b, H1.3, H1.4 |
| H2a | Generic physical CAN transmitter after H2: separately design an adapter-capability-aware frame composer, cyclic scheduler, protocol-specific policies, allowlists, arming/audit UX, and HIL acceptance suite. It must not be inferred from the one-command motor tracer bullet. | H2, explicit product/safety decision |
| H2b | **Software prepared; servo HIL open:** optional SpringRC `SM-S2309S` servo behind the fixed motor-ECU fixture. Portable mapping and default-disabled ESP-IDF PWM adapter are implemented, host-tested, SDK-compiled and reviewed. Explicit physical configuration is required; neutral target 500 first, initial actuator range 400–600. CAN bytes and inferred plant status remain unchanged. Next verify the supply/connector/GPIO, build a real bench image, and record separate movement evidence. Gateway Disarm is not a servo stop. See the [servo checklist](plans/h2b-servo-demo.md) and [servo preflight](../hil/docs/servo-actuator-preflight.md). | H2, confirmed physical lead pinout, adequate external supply, explicit GPIO/power preflight |
| H2c | Native guarded H2 walkthrough and readiness/recovery acceptance: exact capability/profile, explicit source, Arm → target → distinct controller result/later ECU status → confirmed Disarm; blocked actions explain why. Retain run evidence and reproduce any new defect at its lowest testable layer. Do not infer this proof from the application-only run. | H2, current isolated bench/profile confirmation |
| H2d | **Finite incremental passive capture implemented and ESP reopen proved:** capability-only CLI intake now persists up to 4096 facts during reception through the inward-owned coordinator/private stream sink, with explicit stop/finish and offline application analysis. Admission or storage failure forbids finalization; unclean tails retain verified samples without a latest value, and unknown source retention stays explicit. Snapshot-v1 remains unchanged. A [five-second ESP run](../hil/fixtures/passive-stream-2026-10-03.md) retained 54 CAN frames, one capability and seven startup faults; offline fixture values were 500/500. Next add operator recording control and durable health evidence. No high-rate losslessness, universal power-loss durability, native live recorder or command-audit export is claimed yet. See the [passive foundation](plans/passive-esp-trace-foundation.md), [lifecycle](plans/physical-recording-lifecycle.md), [incremental writer](plans/incremental-physical-recording.md) and [stream integration](plans/passive-stream-capture.md) plans. | F3, M2 recording slice; native UI recording acceptance also needs H2c |
| H3 | Opt-in ESP32 fault-observation and diagnostic-run procedures: controlled board reset/power-cycle or USB/session disconnect, malformed serial traffic, pre-bus capability rejection, bounded backpressure with `DataLoss`/overflow/sequence-gap evidence, retained run context, and documented manual/supervised recovery experiments. Each unexpected physical observation becomes a deterministic lowest-layer regression where feasible before a repeat bench run. | H2, F5 |
| H3c | **Selected two-scenario HIL acceptance passed:** default-off fault-bench images proved one gateway serial framing defect with explicit gap/recovery and bounded ECU status silence with continuing heartbeat. Both normal images restored; final baseline had 60 CAN frames and zero concerns. Original-byte recording regression retains diagnostic provenance and segmented recovery. See [run evidence](../hil/fixtures/fault-bench-2026-10-09.md) and [return point](plans/hil-fault-bench.md). Startup concerns remain under H3b. Not all-fault, electrical-error, native UI/H2 recovery or automatic stale-value coverage. | H3, isolated bench confirmation |
| H3a | **Recording read-model subset implemented:** stream/snapshot analysis share full-artifact frame/TX/capability counts, typed first-16 concerns with raw references and omission counts, structural/retention state, historical versus verified-tail capability, and explicit unavailable firmware-build/full-authority-audit context. Stream CLI consumes this model; inspection grants no port open or TX. See the [pre-UI plan](plans/pre-ui-diagnostics-and-bindings.md). Canonical recording-health records, complete command/audit export and versioned external diagnostics remain open; a future MCP/API reuses the application model rather than scraping UI text. | H3, F5 read-only scope; external API transport remains L3c |
| H3b | **Startup diagnostic classification implemented:** valid pre-capability traffic, envelope damage and session/payload rejection have distinct host reasons retained through snapshot/stream reopen; historical `CorruptPacket` stays opaque. See the [analysis/checkpoint plan](plans/gateway-startup-diagnostics.md). The [original Oct9 run](../hil/fixtures/esp-stream-2026-10-09-basic.md) had eight early faults and one retry; the [diagnostic check](../hil/fixtures/esp-stream-2026-10-09-diagnostics.md) had 60 CAN frames, zero faults and no retry—not proof the intermittent cause is fixed. **Remaining:** bounded raw serial ingress plus capability-write/retry context, then deterministic replay; reproduce H2 mixed-valid/error read-batch evidence loss before repairing it without weakening the control fault latch. Missing-first-reply root cause remains open; retries are mitigation. | H3, passive snapshot checkpoint |
| A1 | Reusable physical CAN adapter acceptance profile: inward-owned CAN ports and explicit channel/configuration, Classic/FD capabilities, supported flags/bitrates, timestamp provenance, capture/echo/controller outcomes, loss and lifecycle invalidation. Reuse the existing physical contracts; generalize only against a selected second adapter, not a universal bus plugin. | F1b.2b, F5, H2, selected L4 discovery |
| A2 | **Receive-intent assessment and local setup implemented:** desired adapter/channel/nonzero nominal bitrate stay separate from observed capability; missing/wrong evidence has typed results. A historical match grants no live readiness or TX. [CAN setup](plans/provider-neutral-hardware-setup.md) adds revision-guarded network/provider/endpoint/channel bindings, a Hardware editor and explicit Operate selection through the existing fixed ESP guarded profile. [Explicit local Save/Load](plans/saved-can-bindings.md) retains one validated setup across restarts without automatic load or connection; it is not a portable full-project format. A simulated non-USB provider verifies independence; Vector/custom backends remain unavailable. Full projects, discovered identity, device reconfiguration, concurrent physical adapters and FD negotiation remain open. Settings/import/reconnect never auto-arm. | A1, F4, W2; generic TX remains H2a |
| A2a | **Read-only candidate inventory and Hardware list implemented:** application-owned discovery port, serial OS metadata provider, `devices serial` CLI and manual desktop Refresh/inspection. Missing/duplicate USB serial numbers stay explicit; empty, failed, ambiguous and oversized results are distinct. Refresh clears previous selection; stale replies cannot restore it. No automatic probe, role/capability inference, connection or TX. macOS CLI listing checked; native walkthrough, Windows/Linux enumeration, real-board identity and general provider binding remain open. The separate A2 process-local binding editor does not infer targets from discovery. See the [discovery checkpoint](plans/read-only-device-discovery.md) and [Hardware slice](plans/hardware-device-list.md). | A2 discovery subset; professional providers remain L4 |
| L1 | Physical CAN FD, then CAN XL, adapter and HIL validation—one explicit capability profile at a time, only with suitable controller/transceiver hardware. | M1, a suitable FD/XL-capable interface/bench |
| L2 | **Bounded ARXML import and virtual analysis implemented:** reference validation, named values, scaling/units, matrix inspection and limited FD support. See the [importer profile](plans/arxml-virtual-trace.md) and its extensions. Broader company-matrix compatibility and export remain explicit follow-ups; no general AUTOSAR claim. A bounded BLF read/write profile is implemented; broader BLF and MF4 remain planned. | D1, F7; existing importer supports owned ticket examples |
| L3a | Declarative panels and declarative ECU/scenario rules. Start with a small versioned Cansim-owned panel definition and typed signal/action bindings; later add a drag-and-drop editor with explicit wiring. Keep the editor and running panel separate from the rest-bus engine. Panel actions use application commands and existing authority/audit policy, never direct adapter access. | M4, M5 |
| L3b | Later runtime scripting/custom-model extension evaluation, separate from WT1's selected Python definition generator. Common panels/periodic/receive rules execute natively and saved generated definitions run without Python. Choose an extension against one concrete unmet behavior; no live Python runtime or native ABI selected. | F5, M5, L3i, WT6 |
| L3i | CAPL-replacement authoring experience: WT1–WT4 use Python as a definition/generation frontend and Rust as the behavior engine. No Python-to-native translator; no user async requirement for basic definitions or panels. Validate the small generated definition and native semantics through one virtual tracer before expanding its vocabulary. | D6, L3a; see WT1–WT6 above. |
| L3c | MCP-style local AI diagnostic and artifact review/preview workflow. | F5, M5 | A model can query typed, bounded Cansim facts—workspace configuration, adapter capabilities, command/audit state, recording health, trace ranges, and diagnostic run summaries—without scraping the GUI or treating console logs as protocol truth. Virtual actions remain separate from explicitly authorized physical actions. |
| L3k | Workspace-driven ticket reproduction: supported ARXML identities plus explicit scenario stimuli/timing/assertions, virtual-first execution, original-evidence reports and a saved regression test. Human and MCP clients use the same owner and verdict semantics. Workspace-selectable physical capture policy does not authorize scenario TX or external ticket updates. [Workflow and acceptance](plans/ticket-reproduction-workflow.md). | L2 supported importer profile, L3a/L3c/L3i, M2/M4/M5; physical stimulus separately scoped |
| L3d | Optional embedded AI chat dock, only if external clients prove insufficient. | L3c and an explicit privacy/provider decision |
| L3e | Diagnostics/UDS deep-lane plan. | M4, M5 |
| L3f | Optional CAN arbitration/load/timing model with documented assumptions and a concrete latency/load use case. | M6, D3 |
| L3g | Optional actuator-plant fidelity profile (for example, brushed-DC commutation/ripple when motor type and a concrete control/learning use case justify it). | Stable `motor-v1`, parameter/reference data, and a selected sampling/filtering model |
| L3h | Optional offline ML analysis/plant-identification lane: anomaly detection, trace clustering, or parameter fitting over immutable recordings, with outputs linked to recording ranges, model/version/configuration, and evaluation evidence; no direct physical control. PyTorch is a possible implementation, not a dependency. | M2, D6, explicit data/privacy/evaluation criteria |
| L3j | AI-assisted panel/scenario authoring context: versioned schema/API documentation, small examples, signal/action catalogues and validation diagnostics usable by external clients such as Claude or OpenAI. Manual editing, drag-and-drop and generated artifacts should target the same validated definitions. Begin with curated Markdown/examples; add retrieval only when the corpus warrants it. Require offline validation and deterministic virtual preview before physical use; generated content grants no authority. Embedded chat and a provider-specific runtime are not prerequisites. | L3a, L3i; selected authoring format/API. External tool access is L3c; scripted examples additionally need L3b. |
| L4 | SocketCAN and professional adapters, including a Vector XL adapter spike: select exact hardware/SDK/OS support, then reuse the application discovery port for SDK inventory; capability/channel discovery and receive-only capture/recording first, separately approved armed TX later. Keep vendor drivers at the adapter edge. No macOS support promise. | F5, H2, A2a, exact device/driver/licence/OS discovery |
| L5 | **Virtual LIN:** the [standalone LIN tracer](plans/virtual-lin-tracer.md) selects a bounded unconditional-frame schedule, header, response and enhanced-checksum profile with virtual evidence. A shared CAN/LIN session clock, LDF import, diagnostics, broader LIN support and physical LIN interface/HIL validation remain separate work. | Usable CAN workflow, UI direction accepted, D5, F0, concrete mixed-protocol and LDF requirements |
| L6 | Automotive Ethernet as its own typed transport, followed only by justified higher-layer profiles such as DoIP or SOME/IP. | A concrete workflow and Ethernet-capable interface |
| L7 | FlexRay, MOST, and K-Line discovery/acceptance profiles. Implement only after a concrete supported workflow and hardware decision; none is a CAN-frame variant. | D1, a concrete workflow and suitable interface |
| L8 | Optional device-local instrument capabilities such as GPIO, analog I/O, SPI, I²C, or UART. Keep them separate from network protocol modules and do not model their transactions as CAN frames. | A bench/test-instrument use case and safety contract |
| L9 | Optional mobile/browser remote companion, after the desktop workbench is stable. Responsive preview is not a mobile product. Start with read-only session health, live values and bounded trace inspection through application APIs; separately decide authentication, network exposure, subscriptions and remote control/audit policy. No implicit hardware authority or second frontend-owned engine. | Stable W2/W3, M5, explicit network/security decision; physical remote control needs its own safety/HIL acceptance |
| L10 | Optional ECU internal-variable watch/debugging integration, inspired by winIDEA: import symbol/type/source-location metadata from the matching firmware build (for example ELF/DWARF), then inspect observed C-variable values alongside bus traces/charts. Build metadata describes code but does not record execution or live values. Begin with a small read-only fake-backend tracer bullet, then one supported physical target. Select debugger/probe access versus firmware-provided telemetry/measurement; do not assume ordinary CAN reception exposes target memory. Preserve symbol/build identity, observation time/provenance and unavailable/stale values; make bus/debug clock-correlation limits, sampling gaps and optimized-out variables explicit. Link runtime evidence to source where supported; do not infer full program execution or causality from symbols and CAN traffic alone. Call-stack/thread/source inspection is a later read-side extension; variable writes, halt/resume, breakpoints and stepping require separate scope, authority and HIL checks because they can change ECU timing/behavior. No full debugger replacement or winIDEA compatibility promise. | Stable CAN workbench, initial LIN slice, D8, W3, F5, selected backend/probe/target and symbol-access profile |
| L11 | Later-phase CANoe comparison: validate a small Cansim CAN/DBC scenario against explicit expected results and CANoe, with optional independent sigrok measurements. See the [comparison acceptance scope](#l11--canoe-comparison-acceptance-scope). | Usable CAN workbench, M1–M3, F7; lawful CANoe/version/licence access and supported host. Physical comparison additionally needs a suitable interface and separately authorized isolated bench. Not a blocker for virtual development. |

The current priority is **UI-independent foundations first**: passive trace
capture/reopen and finite incremental capture (**M2/H2d**), then the bounded
diagnostic and receive-assessment subsets (**H3a/A2**). These checkpoints now
support the **W2 UI design discussion → thin shell → W3 linked views**; see
the [pre-UI plan](plans/pre-ui-diagnostics-and-bindings.md). **W1 is complete**.
Continuous/native recording controls, canonical health and generic hardware
configuration remain separately scoped, not hidden prerequisites to designing
the first read-only shell. The separate opt-in
**H2c** native walkthrough remains open. W4/W5,
project persistence and **A1/A2 → H2a** follow as separately planned slices.
Discovery is revisited only for the selected feature's concrete decisions, not
as a reason to restart all research. Generic physical TX (**H2a**) still needs
its own product/safety decision and HIL acceptance; the guarded H2 command is
not a generic sender. **T1** is implemented: the compiled motor fixture
has deterministic Classic-CAN command handling, CAN-FD status publication,
virtual-time tests, and a small local CLI demonstration. **T1.4** is also
implemented as a bounded, read-only observation-query probe; it deliberately
does not satisfy recording, replay, or audit-export claims. **T4** has a
low-rate desktop tracer slice only; representative-load evidence is still open.
F0, F1b.1, F1b.2a, F2a, F2b.1, F3's truth boundary, and F6a are decided.
F4/F5/F7 and the remaining physical/time/recording acceptance profiles stay
explicit gates for workspace, automation/safety and interchange features.
**H0 is completed** as a separate electrical
bring-up exception after D4: it proves only the isolated bench wiring and must
not grow into production gateway code. **L1 and later lanes are intentionally
deferred** until the H2 demo and first usage reveal which additional protocol or
hardware capability has the highest value.

### L11 — CANoe comparison acceptance scope

Deferred validation item, not a CANoe compatibility or feature-parity claim.
Start with one Cansim-owned synthetic Classic-CAN scenario and a small DBC;
no customer ECU project or proprietary CANoe configuration is required.

- Record the selected CANoe version, licence/features, supported host and
  available offline/virtual workflow before choosing the comparison method.
  CANoe access is currently unavailable; no purchase, installation or macOS
  support is implied. A physical follow-on additionally selects exact interface,
  driver and firmware versions under the existing safety/HIL procedure.
- Define expected frame identities, payloads, order and decoded values
  independently of both tools. Include a meaningful near miss, such as standard
  versus extended identifiers with the same numeric value, within the selected
  supported profile. Use equivalent inputs and DBC definitions in both tools.
- Compare raw frames and decoded signals separately. Define clock origin,
  timestamp provenance and timing tolerances before comparing cyclic traffic or
  replay; virtual time, wire time, device time and host receipt time are distinct.
  Physical CAN or UART sigrok captures provide evidence only for the observed
  layer; UART agreement alone does not prove CAN delivery or ECU action.
- Retain a reproducible comparison report with inputs, configurations, original
  outputs, expected-versus-observed results and explained or open discrepancies.
  Keep imported Vector artifacts separate from Cansim-owned fixtures under the
  corpus/privacy policy. Promote demonstrated Cansim defects to focused
  regressions in separately scoped repairs. Completion covers only the selected
  scenario and semantics, not general CANoe equivalence or HIL acceptance.

### C5 finite telemetry fixture — 2026-11-14

[Finite fixture](plans/c5-finite-ecu-telemetry.md): separate ECU profile and
durable exact-payload authorization helper. Software checks and cross-build do
not establish physical acceptance. Next: shared background wire3 capture, archive
result/status and equivalent desktop/API access. Product activation remains
explicit and virtual remains default; no general ECU transmit automation added.

### C5 shared background receive — 2026-11-14

[Shared application operations](architecture/gateway-background-receive-v3.md)
provide asynchronous source lifecycle, passive bounded pages and separate finite
archive jobs. Next acceptance: native provider and equivalent UI/MCP operations
using this owner, with selected target/fresh nonce and shared registry. No second
receive engine, automatic physical connection or live-journal claim.


### Native trace interchange checkpoint — 2026-11-14

ASC first bounded profile implemented through shared UI/MCP services: 64
Classic/FD frames, native read/write, source-line provenance and explicit
metadata-loss receipts. Independent owned fixture and malformed input checks;
see [profile](user-guide/asc-interchange.md). Pending: large traces, additional
ASC variants, `.csrs` journal export/loss mapping and native save integration.
Next eligible interchange slice: native bounded BLF read/write. Actual CANoe
acceptance requires the selected version and remains a separate joint check.


### BLF first profile and TRACE-BLF-UI — 2026-11-14

Native one-container BLF import/export and read-only MCP/CLI are implemented;
[profile](user-guide/blf-interchange.md) states exact object/version and bounds.
Next immediate autonomous slice TRACE-BLF-UI: binary file selection and shared
trace inspection in the desktop, plus an explicit native export-save workflow
for ASC/BLF with cancellation, stale-selection and no-overwrite tests. Existing
MCP returns bytes for client-managed saving. More objects/multi-container and
large traces follow separately; actual CANoe acceptance still needs joint access.

### TRACE-BLF-UI implemented — 2026-11-14

[Offline trace files](user-guide/offline-trace-files.md) now opens binary BLF
and ASC, shows shared native inspection, and saves a new normalized file with
explicit metadata loss acceptance. Cancellation and no-overwrite publication
are tested; the MCP client retains responsibility for saving returned bytes.
Larger/multi-container BLF and independent CANoe-version acceptance remain open.
Next approved software slice: C5 workspace receive owner and shared UI/MCP policy.

### C5 capture definition implemented — 2026-11-14

The [inert workspace definition](user-guide/capture-workspace-definition.md)
roundtrips target and saved physical-capture policy with strict validation and
shared read-only MCP/CLI inspection. It never installs a workspace or grants
hardware access. Next C5-CAPTURE-OWNER supplies native settings, shared runtime
grant lifetime/revocation and finite source lifecycle under the approved policy;
virtual tests precede any separately authorized physical acceptance.

### C5 capture runtime owner implemented — 2026-11-14

The [shared owner](architecture/capture-workspace-owner.md) enforces reviewed
workspace/target scope, one-use/repeated explicit grants, revocation, fault review
and bounded receipt release. Actual SDK fixture bytes cross the C5 provider and
existing background worker through saved archive reopen. Public native settings
and MCP physical actions are the next C5-CAPTURE-INTEGRATION slice; no UI or
physical acceptance is implied by the offline owner tests.

### C5-CAPTURE-INTEGRATION software implementation — 2026-11-14

The [finite capture workspace](user-guide/c5-capture-workspace.md) now supplies
native definition/load/create-new save, operator approval, common UI/MCP status,
Start/Stop, raw evidence pages, archive jobs and explicit receipt release. The
authenticated optional capture bridge cannot self-enable or widen scope; queued
revocation has deterministic actual-bridge coverage. See the
[integration receipt](plans/capture-workspace-integration.md) for final checks.
Physical integrated-route acceptance, live charts, growing capture and capture
archive catalogue/reopen remain pending; no TX or incident closure is claimed.
Next eligible agreed software work: scenario/report batches and fixture-first
native Jira import. Real Jira authentication, CANoe-version acceptance and HIL
remain joint checks; do not invent missing credentials or customer fixtures.
