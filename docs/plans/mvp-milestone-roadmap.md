# From tracer bullets to a usable workbench

## Status and purpose — 2026-10-03

**2026-10-10 ordering update:** the user selected one
[shared live session](shared-live-session.md) for guarded control, receive,
passive views and recording. S1/S2 establish its foundation; S3/S4 deliver the
combined finite workflow. R2L then follows without waiting for UI styling or
servo hardware. Existing native H1 recording and H2 control still compete for
the single gateway lease; this target is not yet implemented. A real 48-hour
workload/soak is explicit later acceptance, not merely a larger finite cap.

**2026-10-09 ordering update:** milestone outcomes below remain the broader
direction. For current implemented status and the next software/decision/HIL
queue, use the [backlog triage](../backlog.md#next-slice-triage--2026-10-09).
The original "Next bounded slices" and resume note below are historical;
the shell and low-rate virtual engineering chart now exist. The shared chart's
H1/H2 receive integration is software-tested; next scope accepted chart controls
and separately perform native ESP acceptance, not another W2 design round.

This is a **proposed delivery roadmap**, not a new architecture decision or a
promise to reproduce CANoe. The [backlog](../backlog.md) remains the task index;
this document groups its items into user-visible milestones and identifies the
next decisions. Detailed slice plans own implementation checklists and evidence.

The goal is one understandable workbench where a user can configure a small
network, inspect raw traffic and decoded signals, record and reopen a run,
operate a panel, and simulate missing ECUs. Start virtually, then exercise the
same application boundaries against explicitly selected hardware.

No connected ESP is opened, flashed, armed or commanded by this planning work.
Connected hardware is an opportunity for an opt-in acceptance run, not a
prerequisite for ordinary development or permission to transmit.

**Ordering refinement:** the subsequent discussion prioritizes UI-independent
ESP/trace foundations before the W2 layout. Follow the
[passive trace foundation](passive-esp-trace-foundation.md) for the current
checkpoint and next services; the milestone outcomes below are unchanged, but
the original W2-first next-slice order is superseded. Layout names remain open.

## What we actually have

| Area | Implemented / evidenced | Important remaining gap |
| --- | --- | --- |
| CAN and virtual simulation | Classic/FD frame values, deterministic clock/scheduler/journal, virtual motor fixtures and tests. | No wire arbitration/timing model, general editable rest-bus network or live interactive project runtime. |
| Workbench foundation | W1 fixed application-owned virtual project read model. | W2 shell and W3 linked selection; W1 describes a completed preset, not a running device. |
| Definitions | Restricted embedded DBC import/catalog and signal projection. | No general definition workspace, ARXML profile or DBC decode of the virtual fixture's FD position. |
| Recording | Private durable virtual tracer, source-labelled physical snapshots, finite incremental ESP capture/reopen and bounded typed diagnostics. | Native start/stop, canonical recorder-health evidence and high-rate recording remain open. An artifact's structural completion is not source completeness. |
| Receive settings | Pure Classic-CAN desired-profile versus observed-capability assessment with explicit mismatch reasons and raw/scope evidence. | No discovery, applied configuration, saved project binding, FD data-rate negotiation or TX authority. |
| ESP hardware | Isolated Classic-CAN ping/pong, passive reception/reopen, guarded application → USB → CAN → ECU target/status → Disarm proof. | Updated native-window walkthrough, controlled recovery tests and saved complete run evidence. |
| Servo | Optional default-disabled mapping/PWM software, host tests and SDK compilation. | Verified external supply/wiring and observed movement. Reported plant position is not measured shaft angle; gateway Disarm is not an actuator stop. |
| Desktop / automation | Tauri/React tracer views and application services; H2 presentation regression tests. | Cohesive workbench, general panel authoring and external diagnostic/control API. |

The virtual `motor-v1` Classic-command/FD-status profile and the physical
Classic-only `motor-target-v1` profile remain explicitly distinct. See the
[architecture](../architecture/overview.md), [W1 evidence](workbench-foundation.md)
and [guarded HIL run](../../hil/fixtures/h2-guarded-target-2026-10-02.md).

## Parts to design, and their ownership

```text
Workbench UI / panels / future Python or AI client
                      ↓
Application: project, sessions, actions, policy, diagnostics, projections
                      ↓
Protocol domains: CAN now; separate LIN / other semantics later

Adapters implement inward-owned ports:
virtual transport | ESP serial gateway | future SocketCAN / vendor interface
                      ↓
Physical interface: controller + transceiver/PHY + wiring
```

| Part | Owns | Must not own |
| --- | --- | --- |
| UI | Navigation, selection, settings forms, trace/graphics/inspector, action feedback. | A second simulation, capture timing, permission decisions or fabricated node connectivity. |
| Project and setup | Named buses/nodes, imported definition references, scenario/configuration identity. | Vector `.cfg` semantics or the assertion that an observed CAN ID uniquely identifies a physical ECU. |
| Application runtime | Start/stop, bounded queries/actions, source bindings, authorization, audit and diagnostic run context. | Serial framing, vendor handles or protocol meaning invented by a presentation component. |
| Recording / analysis | Raw typed facts, time provenance, loss/health, raw-linked signal views and historical inspection. | Treating a decimated chart or a controller-success result as complete physical evidence. |
| Simulation / rest bus | Deterministic node rules, periodic and receive-triggered work, explicit faults. | Automatic physical transmission or claims of electrical fidelity. |
| Protocol-specific adapter | Capability negotiation, supported configuration, capture, scoped TX outcomes, time/loss translation. | Motor semantics, panels, DBC/ARXML interpretation or application policy. |
| Firmware / physical interface | USB device protocol, controller operations and supported board configuration. | A universal bus implementation: the controller and transceiver/PHY constrain what is physically possible. |

An **interface/gateway** is the laptop's access to a bus; an **ECU/node** is a
participant being tested or simulated. A **controller** handles protocol work;
a **transceiver/PHY** handles the electrical interface. Software controls the
controller through an adapter; changing a transceiver alone does not make the
original ESP32 controller CAN-FD-capable. These are separate from the future
local automation API. See the [glossary](../learning/glossary.md).

## Milestones and exit evidence

These are milestone labels, not replacements for W/H/M/L backlog IDs. They
describe bounded outcomes; the whole milestone is never one implementation slice.

| Milestone | Backlog anchors | Observable exit | Hardware needed? |
| --- | --- | --- | --- |
| R0 — close the bench feedback loop | H2c, H3, H3a; H2b separately | Native H2 UI shows capability/readiness, Arm → target → controller result → later ECU status → confirmed Disarm; failures have retained context and a documented recovery path. | Yes for the walkthrough/recovery proof. Regression tests and diagnostic read models are software-only. Servo movement is a separate optional check. |
| R1 — understandable virtual workbench | W1 done; W2 → W3, M3 subset | Application-owned project/navigation, setup/topology, trace, graphics and inspector; one selected raw fact links its supported decoded values and chart point. Unsupported decode and missing data are explicit. | No. Existing guarded HIL panel remains separate until a later explicit integration slice. |
| R2 — useful recorded run | M2, H2d, F3, T2.2/T2.3 | Start/stop a selected supported capture, see recorder health, save/reopen it, and correlate raw facts and supported signal plots; injected writer failure exposes an honest gap or verified prefix. | Virtual path first; repeat live recording/reopen on the ESP bench before claiming physical capture. |
| R2L — long-running recording | M2a, T2, D3, H2d/H3 | Recording continues until explicit stop or a reported resource/failure limit, with bounded working memory, chunk/index growth, range reopen and visible loss/health. Sustained/burst and long-soak evidence use a selected workload. | Virtual/fake first; a long real-adapter run is needed before physical long-duration claims. |
| R3 — configurable virtual CAN and rest bus | F4, W4 → W5, M1/M4/M6 | Small versioned project with named messages/signals, validated one-off/cyclic virtual sends, periodic/receive-triggered nodes, and deterministic silence/fault tests. | No for virtual functionality. Real ECU rest-bus use needs R4 and its own HIL run. |
| R4 — reusable physical CAN interface | A1 → A2, H2a, L4 | Capability-aware interface configuration/binding plus separately approved generic CAN TX policy; a second adapter is demonstrated against shared CAN contract tests without changing UI/domain meanings. | ESP acceptance first; second-adapter receive proof needs that exact device/OS/driver. Generic physical TX needs an explicit isolated-bench run. |
| R5 — reusable panels and automation | L3a/L3b/L3c/L3j, M5, F5 | A declarative panel and bounded diagnostic API use the same application services; evaluate a scripting extension only against complex behavior not clearly covered by rules. Python remains a candidate, not a requirement for panels or common rest-bus behavior. | Virtual first; any physical action retains its own explicit authorization and audit. |
| R6 — one new protocol/profile at a time | L1/L2/L5–L8 | Selected profile has typed semantics, simulation/contract tests, clear unsupported cases, useful UI projection and a separate physical acceptance run. | Suitable hardware per profile; current ESP bench proves only Classic CAN. |

Dependencies are not a demand to finish every row before doing anything useful.
R0 can be checked while developing R1; R2's virtual recorder work does not wait
for a new adapter. R4 contract discovery can precede full R3, but physical TX
and a physical rest-bus scheduler cannot bypass their own policy/evidence gates.
R5's read-only diagnostic export may be brought forward under H3a; it does not
require an embedded chat or a new scripting language.

**First coherent MVP checkpoint:** R1 plus a bounded R2 workflow and R0's
native guarded ESP demonstration. This is still a fixed-fixture workbench,
not generic transmission or general rest-bus simulation. **Configurable CAN
workbench checkpoint:** add R3/R4 and a small R5 panel/API workflow before
starting broad protocol expansion. Servo power must not block the software MVP.

## Next bounded slices

### Long-running recording milestone R2L

The user explicitly requested long-running ("indefinite") recording as a
milestone. This means no predetermined short duration/fact count, not infinite
disk space or a losslessness promise. It is separate from chart follow controls
and from R2's first bounded start/stop workflow. Current physical-stream-v1 is
still capped at 4096 facts and is not this implementation.

Before implementation, select chunk/index growth, queue/memory bounds, disk
budget/full policy, slow-writer/backpressure behavior, explicit stop/drain and
recovery semantics. No silent rolling deletion by default. Prove range queries
and display windows do not load the full recording; chart reduction cannot
discard canonical evidence. Use deterministic storage/overflow/recovery tests,
then D3's sustained/burst profile and a documented long soak (for example a
48-hour target after agreeing rates/storage budget). Hardware verification is
separate. A detailed recording plan is still required; this milestone does not
choose a new container or filesystem architecture.

Settings must expose trace-segment size and stop/linked-next-trace policy,
separately from total run disk budget. Rotation preserves run/source identity
and exact boundaries, needs finalization overhead and cannot resolve disk-full.
The [ownership/stress plan](connection-ownership-foundation.md) records this
approved direction; defaults, byte accounting, persistence and controls still
need L1 implementation. Rolling deletion remains a separate explicit policy.

### Historical initial slice order

1. **Discuss W2 navigation and selection before coding.** Proposed areas:
   `Setup`, `Trace`, `Graphics`, `Panels`, `Recordings`, with a shared inspector
   and session/health strip. Decide whether hardware settings live under Setup
   and how the source/mode remains visible. These names are a proposal; the
   existing plan uses Network for the first area. Do not silently lock either.
2. **W2a: thin DTO plus read-only virtual shell.** Reuse W1, completed presets
   and existing trace pages. No editable manifest, continuously running
   simulation, hardware action, docking framework or fake enabled controls.
3. **H2c: explicit native walkthrough while hardware is available.** No
   concurrent serial readers. Confirm exact current board roles/profile and
   leave the servo disabled. Record capability/readiness, target lifecycle,
   status and confirmed Disarm separately. A failure goes into the smallest
   reproducing regression before repeating, not into a broad UI rewrite.
4. **W3: raw-linked trace/graphics inspection.** Keep profile/definition
   limitations visible rather than labelling fixture-decoded position ARXML/DBC.
5. **Plan R2's recording slice.** Select capture boundaries, bounded admission,
   artifact identity, writer-failure behaviour and reopen evidence before
   implementing continuous physical recording. Reuse existing private storage
   only where its supported semantics actually fit.

Generic physical CAN TX has a named place (H2a/R4); it is not forgotten and it
is not smuggled into W2. Before it starts, discuss frame versus named-signal
intent, allowed channel/configuration, capability/flag validation, rate/queue
limits, cancellation/Disarm, request correlation and controller-versus-ECU
evidence. A cyclic physical sender must never inherit virtual clock guarantees.

## Decisions to take just in time

| Decision | Needed by | Starting proposal / trade-off |
| --- | --- | --- |
| UI navigation and selection | W2 | Fixed regions and one inspector first: fast to learn/test; less flexible than saved docking layouts. Discuss before implementing. |
| Saved project and import references | R3, F4 | Small owned versioned manifest separate from DBC/ARXML: repeatable runs, but requires path/trust/migration rules. W1 is not this format. |
| Running virtual sessions and cancellation | W4/W5 | Application-owned runtime around the deterministic scheduler; define start/pause/step/stop and bounded work. Completed presets cannot be relabelled live. |
| Adapter capability/configuration contract | A1/A2, H2a | CAN-specific ports with explicit supported profiles: less speculative than a universal plugin/frame API, but each future protocol needs its own contract. |
| Capture and historical inspection | R2 | Independent recorder feeding read-only projections: UI load cannot silently discard recording facts; finite storage/ingress still needs explicit loss/failure policy. |
| Panels and approachable scripting | R5 | Declarative bindings first, Python later if useful; no own language/compiler without a demonstrated need. Both go through application policy. |
| First additional protocol | R6 | CAN FD hardware or LIN are candidates, not parallel commitments. LIN needs schedule/response/LDF decisions; Ethernet needs an explicit capture/use-case profile; SPI/I²C need transaction semantics. |

CAN XL, LIN, Ethernet, FlexRay and device-local SPI/I²C/UART must not become
variants of a universal CAN frame or share a generic physical-send permission.
Share only narrow session/provenance/recording coordination where justified.
Ordinary Ethernet and automotive Ethernet require distinct physical profiles.
Choose actual vendor support only after exact hardware, supported OS, driver
and licence discovery; do not promise Vector support on macOS from this plan.

## Verification and constraints throughout

- Use the [harness](../engineering/harness.md): small acceptance criteria,
  lowest-layer TDD, focused checkpoint checks, one relevant final gate and
  interruption handoff. No new testing framework or full suite per doc edit.
- A plan for a risky slice names one independent review risk and stop condition;
  this roadmap does not initiate implementation or multiple review agents.
- Preserve Linux/macOS/Windows as targets. F6b must name platform build/native
  checks and adapter-driver limitations; a macOS success does not prove all
  three. Local checks remain first; no paid/hosted CI requirement is added.
- D3/T4 representative workload evidence is still required: bounded UI queries,
  chart reduction, memory, capture loss and latency. Display reduction must be
  labelled and never mistaken for complete recording or an event-by-event plot.
- Hardware evidence records profile/build, source/channel, boot/configuration,
  time provenance, observed lifecycle and limitations. Keep a small diagnostic
  summary and future saved trace; never claim a complete trace from a few copied
  rows. See the [trace corpus policy](../engineering/trace-corpus-policy.md).

Planning acceptance: status agrees with W1/HIL evidence; every milestone maps
to backlog IDs; hardware-dependent claims remain marked; next implementation
is narrow and decision-gated. Validate links with `cargo xtask docs` and inspect
the documentation diff. This does not validate software changes or hardware.

### Planning checkpoint

Branch: `codex/mvp-milestone-roadmap`. W1 and the two 2026-10-02 HIL evidence
records were inspected against the backlog; stale F3/H1/documentation-index
summaries were corrected without marking broader features complete.
`cargo xtask docs` passed for 94 Markdown files, and `git diff --check` passed.
No code, firmware, serial connection or hardware state changed.

Resume at the W2 navigation/selection discussion, not a new architecture
discovery round. After that decision, select W2a and define its focused backend
mapping/component checks plus frontend build. Do not run a full Rust/HIL suite
just to validate this documentation-only checkpoint.
