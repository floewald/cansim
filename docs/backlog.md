# Cansim backlog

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

## Foundation contracts

| ID | Outcome | Depends on | Done when |
| --- | --- | --- | --- |
| F0 | [ADR 0003: protocol-family boundary](adr/0003-protocol-family-boundary.md). | D1/D5 inform later protocol acceptance profiles. | Shared session/recording/clock concerns are separated from CAN and LIN protocol semantics. We avoid a misleading generic `Frame` type. |
| F1 | ADRs: CAN frame/event contract. | F0, D4 | F1a is decided by [ADR 0004](adr/0004-tagged-can-session-journal.md): a tagged session journal keeps raw frames, observations, transmit lifecycle, controller/loss, and audit facts distinct. F1b.1 is decided by [ADR 0005](adr/0005-v1-can-frame-forms-and-extension-seam.md): Classic data, Classic remote, and CAN FD data are the closed v1 frame forms. F1b.2a is decided and implemented by [ADR 0007](adr/0007-virtual-can-journal-and-logical-transport.md): a virtual-only lifecycle, provenance, in-memory journal, and single monitor observation. F1b.2b still defines physical capture/TX echo, adapter capabilities/results, controller/loss facts, and explicit unsupported cases. |
| F2 | ADR: time, simulation, and replay. | F1 | F2a is decided and implemented by [ADR 0008](adr/0008-initial-discrete-virtual-time.md): session-relative integer virtual time and monotonic manual advance. F2b.1 is decided and implemented by [ADR 0009](adr/0009-session-owned-virtual-scheduler.md): session-owned wake-up scheduling, phase/tie-break order, no-drift periodic work, and no-skip time movement. F2b.2 still defines seeds, replay modes, and virtual-versus-hardware time semantics. |
| F3 | [ADR 0010: recording truth](adr/0010-recording-truth-and-projection-boundary.md). | F1, D3 | The virtual-first truth/projection boundary, bounded admission, gap/health semantics, and durable lifecycle are decided. T2.2/T2.3 implement private durable virtual storage and read-only inspection. Continuous physical capture and representative workload evidence remain open; physical snapshots are not a live recorder. |
| F4 | ADR: workspace and simulation configuration. | D1 | Owned file format, schema/migrations, path rules, imported artifact policy, and fixture provenance are defined. |
| F5 | ADR: automation, privacy, and physical-bus safety. | F1, D6 | Virtual versus hardware capabilities, arming/disarm, session expiry, rate/ID limits, audit record, local API access, script boundaries, workspace trust, and data-sharing rules are defined. |
| F6 | Toolchain and local-validation contract. | D3 | F6a is decided and implemented by [ADR 0006](adr/0006-rust-core-bootstrap-and-local-quality-gate.md): pinned Rust, Cargo workspace, `cargo xtask`, deterministic tests, and offline docs checks for the Rust core. F6b still selects UI/Node tooling, coverage tooling when required, desktop tests, and later hardware/CI integration. |
| F7 | DBC and ASC compatibility profiles. | D1, F1 | Supported semantics, import/export failure behavior, round-trip meaning, and licensed fixture rules are published. |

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
| T4b | Desktop recording-analysis tracer. | T2.3, T3 | A user opens one finalized/private virtual recording through an application-owned read-only inspection, sees finalization/health/provenance, and can inspect raw typed facts plus definition-based signal views. It does not replay a fixture, transmit, repair an artifact, or claim physical source completeness. |
| T5 | Local automation API probe. | T1, F5 | A structured external client can safely inspect and control a virtual session with audited capabilities. |

## MVP — virtual workbench

The workbench foundation is the next product increment. It deliberately uses
the current deterministic motor fixture to make the real engine understandable
before adding a generic sender, rest-bus configuration, or a panel designer.
See [the workbench-foundation plan](plans/workbench-foundation.md).

| ID | Outcome | Depends on | Done when |
| --- | --- | --- | --- |
| W1 | **Implemented fixed application read model:** saved/editable project-manifest decision remains later. | Read-side F4 scope, T1 | The application exposes the existing `motor-v1` logical bus, simulated actors, command-only DBC, selected completed preset, source labels and stable identities without a UI-owned duplicate model. Tests prove unknown selections and passive reads for both presets. Classic commands/FD status are distinct from the Classic-only ESP `motor-target-v1` fixture and no physical bitrate is claimed. |
| W2 | Basic virtual workbench shell. | W1, T4 | **First presentation checkpoint implemented:** Hardware / Bench / Operate / Analysis navigation, contextual toolbar and System / Dark / Light themes around existing fixture views. On-demand top-row Settings replaces the permanent left rail. Hardware/Bench remain placeholders, and the full W1-backed topology/trace/inspector/health composition is open. Physical controls remain separate and explicitly guarded in Operate; navigation does not grant authority or unmount visited tools. Chart, frames and control panel together in the main workbench remain an integration slice, not a mutually exclusive tab design. See the [shell plan](plans/workbench-window-shell.md). |
| W2a | Selected detachable views and source-aware multi-monitor layouts. | W2, W3 | Recording/graphics/trace and live-node or bench views can run in independent OS windows, re-dock and restore layouts. Each view identifies its live session or recording; cursor linking is optional and source-compatible. Closing a view must not silently stop capture, recording or change authority. |
| W3 | Linked engineering trace views. | W2, T1.4, T3 | Separate the live message monitor (latest payload/signals, counts and last-received age per scoped CAN identity) from the ordered raw trace (bounded pages/visible rows, pause-follow, time/ID filters). A selected canonical trace fact links raw row, decoded-signal projection, graphics cursor, and inspector, while loss/controller facts retain their distinct meaning. Display row numbers are optional, not the primary identity or a requirement to load all history. |
| W3a | Engineering chart tracer bullet and signal presentation settings. | W2, T1.4; representative load uses D3 | Stacked signal lanes, shared time cursor, step/linear rendering, explicit loss breaks, light/dark themes and configurable signal colour/scaling/display precision. Mark observed samples including unchanged values; optional frame-arrival lanes distinguish raw frame receipt from successful signal decoding. Connections between samples are explicit display assumptions. Dense views label aggregation/counts and preserve extrema/gaps; exact markers/raw links return on zoom. Keep source data unchanged; measure representative traffic before selecting a renderer or claiming high-rate support. |
| W4 | Controlled named virtual actions. | W1, M1 | A user can issue one-off and later cyclic virtual actions through named message/signal intent and application policy, without giving the UI generic physical-frame authority. |
| W5 | Declarative rest-bus simulation v0. | W1, W4, M4 | Periodic and receive-triggered simulated nodes run deterministically on virtual time, publish typed evidence, and can surround a connected virtual ECU model. |

| ID | Outcome | Depends on |
| --- | --- | --- |
| M1 | Virtual Classic-CAN and CAN-FD session: trace, one-off/cyclic transmit, ID/direction filter. | T1, T4 |
| M2 | Recording/replay with explicit recorder health and failures. | T2, M1 |
| M3 | DBC workspace views with clear unsupported-feature diagnostics. | T3, M1 |
| M4 | Versioned declarative network/ECU definitions. | F4, T1 |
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
| H3a | **Recording read-model subset implemented:** stream/snapshot analysis share full-artifact frame/TX/capability counts, typed first-16 concerns with raw references and omission counts, structural/retention state, historical versus verified-tail capability, and explicit unavailable firmware-build/full-authority-audit context. Stream CLI consumes this model; inspection grants no port open or TX. See the [pre-UI plan](plans/pre-ui-diagnostics-and-bindings.md). Canonical recording-health records, complete command/audit export and versioned external diagnostics remain open; a future MCP/API reuses the application model rather than scraping UI text. | H3, F5 read-only scope; external API transport remains L3c |
| H3b | Investigate intermittent missing capability reply on host reopen: compare the retained failed/successful passive snapshots and incremental capture, distinguish pre-handshake protocol faults from byte corruption, and reproduce the actual boundary before claiming a root cause. Bounded capability-only retries are mitigation, not proof that the observed cause is fixed; the [stream run](../hil/fixtures/passive-stream-2026-10-03.md) exercised one retry with seven early faults. See also the [snapshot run summary](../hil/fixtures/passive-snapshot-2026-10-03.md). | H3, passive snapshot checkpoint |
| A1 | Reusable physical CAN adapter acceptance profile: inward-owned CAN ports and explicit channel/configuration, Classic/FD capabilities, supported flags/bitrates, timestamp provenance, capture/echo/controller outcomes, loss and lifecycle invalidation. Reuse the existing physical contracts; generalize only against a selected second adapter, not a universal bus plugin. | F1b.2b, F5, H2, selected L4 discovery |
| A2 | **Pure receive-intent assessment subset implemented:** desired adapter/channel/nonzero nominal bitrate stay separate from observed capabilities; missing continuous evidence, wrong adapter/channel, Classic unsupported and bitrate mismatch have typed results. A historical match retains scope/raw reference but grants no live readiness, port open, configuration or TX. See the [pre-UI plan](plans/pre-ui-diagnostics-and-bindings.md). Saved project bindings, discovered device identity, generic settings/application and FD data-rate negotiation remain open. Preserve the fixed H2 control profile; settings/import/reconnect never auto-arm. | A1, F4, W2; generic TX remains H2a |
| L1 | Physical CAN FD, then CAN XL, adapter and HIL validation—one explicit capability profile at a time, only with suitable controller/transceiver hardware. | M1, a suitable FD/XL-capable interface/bench |
| L2 | ARXML, BLF, or MF4—one format at a time with its own profile. | D1, F7 |
| L3a | Declarative panels and declarative ECU/scenario rules. | M4, M5 |
| L3b | Python SDK and deterministic scripting tracer bullet. | F5, M5 |
| L3i | CAPL-replacement authoring experience. | D6, L3a, L3b | Define the smallest approachable model for event, periodic, panel, simulation and test behavior: declarative rules/panels first, then a documented Python SDK with deterministic virtual tests. Consider a constrained Cansim DSL only if repeated Python patterns prove a stable syntax and safety benefit; do not create an own language merely to imitate CAPL. |
| L3c | MCP-style local AI diagnostic and artifact review/preview workflow. | F5, M5 | A model can query typed, bounded Cansim facts—workspace configuration, adapter capabilities, command/audit state, recording health, trace ranges, and diagnostic run summaries—without scraping the GUI or treating console logs as protocol truth. Virtual actions remain separate from explicitly authorized physical actions. |
| L3d | Optional embedded AI chat dock, only if external clients prove insufficient. | L3c and an explicit privacy/provider decision |
| L3e | Diagnostics/UDS deep-lane plan. | M4, M5 |
| L3f | Optional CAN arbitration/load/timing model with documented assumptions and a concrete latency/load use case. | M6, D3 |
| L3g | Optional actuator-plant fidelity profile (for example, brushed-DC commutation/ripple when motor type and a concrete control/learning use case justify it). | Stable `motor-v1`, parameter/reference data, and a selected sampling/filtering model |
| L3h | Optional offline ML analysis/plant-identification lane: anomaly detection, trace clustering, or parameter fitting over immutable recordings, with outputs linked to recording ranges, model/version/configuration, and evaluation evidence; no direct physical control. PyTorch is a possible implementation, not a dependency. | M2, D6, explicit data/privacy/evaluation criteria |
| L4 | SocketCAN and professional adapters, including a Vector XL adapter spike: capability/channel discovery and receive-only capture/recording first; separately approved armed TX later. Keep vendor drivers at the adapter edge. | F5, H2, exact device/driver/licence/OS discovery |
| L5 | LIN virtual bus, LDF support, and physical LIN interface/HIL validation. | D5, F0, a selected LIN support profile |
| L6 | Automotive Ethernet as its own typed transport, followed only by justified higher-layer profiles such as DoIP or SOME/IP. | A concrete workflow and Ethernet-capable interface |
| L7 | FlexRay, MOST, and K-Line discovery/acceptance profiles. Implement only after a concrete supported workflow and hardware decision; none is a CAN-frame variant. | D1, a concrete workflow and suitable interface |
| L8 | Optional device-local instrument capabilities such as GPIO, analog I/O, SPI, I²C, or UART. Keep them separate from network protocol modules and do not model their transactions as CAN frames. | A bench/test-instrument use case and safety contract |
| L9 | Optional mobile/browser remote companion, after the desktop workbench is stable. Responsive preview is not a mobile product. Start with read-only session health, live values and bounded trace inspection through application APIs; separately decide authentication, network exposure, subscriptions and remote control/audit policy. No implicit hardware authority or second frontend-owned engine. | Stable W2/W3, M5, explicit network/security decision; physical remote control needs its own safety/HIL acceptance |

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
