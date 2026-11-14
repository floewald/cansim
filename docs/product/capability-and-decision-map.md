# Cansim capability and decision map

## Purpose

This is an overview for deciding what makes Cansim valuable. It is deliberately
not an implementation plan or a promise to reproduce all of CANoe. The goal is
a working simulator-first workbench that is useful for learning and eventually
for selected real engineering workflows.

## The product in one picture

```text
Messages and signal definitions
          ↓
Virtual network and simulated ECUs ──→ trace / recording / replay
          ↓                                      ↓
Panels, tests, and local automation            imported/exported artifacts
          ↓
Optional physical adapters and HIL
```

A useful workbench does not need wire-level electrical fidelity everywhere. It
must be honest about what each layer proves.

## Capability map

| Capability | User value | Technical background | Status / decision point |
| --- | --- | --- | --- |
| Raw CAN/CAN FD frames | Send, inspect, filter, and replay real message bytes. | A frame has an identifier, legal CAN form/flags, and payload; DBC/ARXML decoding is a separate layer. | The Rust core validates the three v1 forms and implements virtual intent/observation/completion facts. Physical adapter capability/capture details remain F1b.2b. |
| Deterministic virtual network | Learn and test without wiring or waiting in real time. | Virtual time and fixed scheduling make the same inputs yield the same trace and ECU state. | Session clock, scheduler, logical virtual transport, motor ECU fixture, local CLI tracer, and read-only visual report are implemented. |
| Trace, recording, and replay | See what happened and reproduce it later. | Recorder health and provenance must be independent from the UI. | F1a journal shape is decided; recording truth/performance remains F3. |
| ECU/rest-bus simulation | Let absent ECUs behave predictably around a real or virtual component. | State models generate new frames over virtual time; they do not mutate history. | Nominal virtual motor is implemented; declarative network definitions later (M4). |
| Controlled virtual faults | Test missing, late, wrong, or offline behavior repeatably. | Faults target a named layer and create/suppress/newly derive events with provenance. | Planned after nominal simulation (M6). |
| Panels and tests | Build a useful operator/test interface without CAPL expertise. | Declarative layouts and scenario rules should use the same engine contract as the UI. | Python-defined fixed motor panels and bounded virtual execution are implemented. General rules, editors and models remain later work; no CAPL clone. |
| Local automation | Let scripts or compatible AI clients inspect/control virtual scenarios safely. | Application-owned virtual API and local MCP adapter; bounded facts, read-only default and explicit virtual-control permission. | Standalone has a separate memory-only session; an explicitly enabled desktop attachment shares the displayed owner and supports bounded managed recording and original-fact inspection. Broader authoring remains open; a separate [finite C5 capture profile](../user-guide/c5-capture-workspace.md) provides operator-granted native/MCP receive and archive export, with physical acceptance pending. See the [client guide](../user-guide/virtual-ai-automation.md). Embedded chat remains later. |
| Physical CAN/HIL | Prove the electrical/controller/adapter parts that a simulator cannot. | Adapter-specific capabilities, arming, timestamp quality, and audit are required. | Original ESP32 Classic-CAN lane; the separate C5 pair has [one measured FD request/reply](../../hil/firmware/c5-fd-reference/bench/README.md). [Wire3 codecs, finite receive owner and offline archive](../plans/c5-fd-recorded-receive.md) and the [portable firmware owner](../plans/c5-fd-receive-runtime.md) are software foundations; the [finite ECU telemetry fixture](../../hil/firmware/c5-fd-reference/telemetry/README.md) has offline firmware/authorization evidence. One [physical twenty-frame FD64 receipt](../plans/c5-wire3-first-capture.md) now matches the ECU audit through strict host archive reopen. The finite C5 desktop/MCP composition is implemented and tested offline; its physical acceptance and continuous recording remain pending. |
| Vector interoperability | Use selected real artifacts alongside Cansim-owned projects. | DBC/ASC, then other formats, each need an explicit compatibility profile. | Discovery and F7; no arbitrary CANoe project compatibility promise. |

## Fidelity is a ladder, not a switch

| Level | What it gives us | Main limitation | When it is worth building |
| --- | --- | --- | --- |
| 1. Nominal deterministic simulation | ECUs, periodic frames, panels later, tests, rest-bus behavior, exact deterministic reruns. | Not electrical CAN or bus-load truth. | Implemented first proof: the virtual motor tracer. |
| 2. Controlled virtual faults | Missing/late/wrong signals, stuck plant state, offline controllers, reproducible timeout tests. | Must state whether the fault is plant, ECU, receiver, or logical transport. | Next high-value simulation layer. |
| 3. Bus-aware logical simulation | Contention, identifier arbitration, queues, approximate frame duration and load. | Requires documented assumptions; still does not prove a controller/transceiver. | Only if a real load/latency use case needs it. |
| 4. Wire/controller fidelity and HIL | Adapter behavior, ACK/retry/error state, physical wiring, controller recovery, and adapter-provided timestamp quality. | Expensive and hardware-specific; hardware timestamps require an adapter that actually supports them, and the original ESP32 bench cannot validate CAN FD; the separate C5 reference has only bounded exchange evidence. | Opt-in HIL and later professional hardware. |

See [simulation faults and fidelity](../learning/simulation-faults-and-fidelity.md)
for the technical background and realistic fault examples.

## Decisions already made

- Simulator-first development; hardware is opt-in.
- Virtual Classic CAN and CAN FD support from the start; the original ESP32 bench is
  Classic CAN only ([ADR 0002](../adr/0002-classic-can-and-can-fd-virtual-scope.md)).
- CAN and future LIN have separate protocol semantics but share narrow
  session/recording/clock coordination ([ADR 0003](../adr/0003-protocol-family-boundary.md)).
- A completed/observed frame is immutable evidence. ECU/plant/fault state is
  mutable and generates new events; it never rewrites history.
- The session journal keeps transmit intent, adapter outcomes, frame
  observations, controller/lifecycle/loss facts, and audit facts distinct;
  signals/charts are raw-linked derived views ([ADR 0004](../adr/0004-tagged-can-session-journal.md)).
- V1 CAN frames are a closed set—Classic data, Classic remote, and CAN FD
  data—with a narrow, explicit adapter-evidence seam rather than a generic
  fallback ([ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md)).
- Virtual sessions now use one explicit clock and in-memory journal across
  registered buses; accepted logical delivery creates exactly one monitor
  observation ([ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md)).
- Virtual time is session-relative integer nanoseconds and moves only through
  explicit calls ([ADR 0008](../adr/0008-initial-discrete-virtual-time.md)).
- The session owns a deterministic wake-up queue with phase ordering and
  no-drift periodic timing ([ADR 0009](../adr/0009-session-owned-virtual-scheduler.md)).
- No early CAPL clone, general plugin framework, embedded chat, or physical
  transmission by default.
- Python definition/code generation is the selected first authoring tracer;
  WT1 now implements the finite virtual CLI checkpoint on the local demo branch:
  generated, validated target-motor definitions execute through Rust without
  runtime Python callbacks. General authoring, desktop panel and physical-servo
  support are not proved by that checkpoint. See the [workspace tracer](../plans/python-defined-motor-workspace.md)
  and WT1–WT6 in the [backlog](../backlog.md).

## Decisions still genuinely open

| Decision | Viable choices | Why your choice matters |
| --- | --- | --- |
| Physical adapter semantics (F1b.2b) | Different capture/echo, capability, timestamp, and diagnostic vocabularies. | Determines what future adapters can claim honestly without changing the virtual transport truth. |
| Replay semantics (F2b.2) | Deterministic re-run, analysis replay, seed policy, and hardware-clock correlation. | Determines what a replay means without weakening the implemented scheduler order. |
| Simulation fidelity | Stop at controlled logical faults; add bus-aware load/arbitration; pursue wire/controller fidelity. | Controls effort, realism, and what the tool may truthfully claim. |
| CAPL extension path beyond the selected definition generator | Extend supported native building blocks; later evaluate a native-model or runtime-scripting SDK against unmet behavior. | Python generation is the initial authoring target; live scripting, C/Rust ABI and any own DSL remain unselected. |
| UI shell | Tauri/React; Electron/React; Qt/QML. | Affects desktop integration and trace performance; the tracer bullet must measure it. |
| Artifact priorities | DBC/ASC first; ARXML; BLF/MF4; LDF/LIN later. | Controls which real workflows become useful earliest. |
| Hardware path | ESP32 learning bench; SocketCAN; professional CAN/CAN FD interfaces. | Controls physical proof, timestamp quality, and cost. |

The [decision walkthrough](../plans/decision-walkthrough.md) keeps these choices
in a deliberate order. A recommendation is never a hidden commitment: an item
becomes an ADR only after we discuss it and decide it.

## A pragmatic route to a valuable product

```text
Foundation contracts
    → motor simulation with a trace
    → recording/replay and DBC signal views
    → declarative ECU/panel/test scenarios
    → controlled virtual faults and local automation
    → optional ESP32 / professional-adapter HIL
```

That route gives a usable virtual workbench early. It leaves room to deepen
fidelity where it pays off, rather than trying to build an entire CANoe clone
before anyone can use the tool.
