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

Status reconciled against main `99ae425`, 2026-11-15. Implemented means the
stated profile and evidence, not general compatibility. Priorities belong only
in the [backlog](../backlog.md); exact checks remain in linked slice plans.

| Capability | Implemented / evidenced | Remaining boundary |
| --- | --- | --- |
| CAN and deterministic simulation | Typed Classic/FD frames, journal, shared virtual clock and scheduler; motor, configured Classic-CAN nodes, and separate bounded FD/LIN examples. | Logical simulation is not electrical/arbitration truth; general cross-protocol projects remain open. |
| Engineering workbench | Default Tauri/React Bench → Tickets (optional) → Run, movable/dockable views, node/panel editing and portable Door project. [Guide](../user-guide/workbench-reset.md). | Real-user/platform/accessibility acceptance; C5 finite capture now has a default Run route with read-only native acceptance; physical acceptance remains pending. ASC/BLF file tools still use the legacy shell (UI-TOOLS). |
| Definitions and panels | Python-generated bounded definitions/panels, configured-node behavior and portable ARXML-bound signal views. | Arbitrary ECU behavior, general runtime scripting, broad AUTOSAR support and CAPL execution are not implemented. |
| Recording and analysis | Shared motor recording jobs, configured stopped-run snapshots with frozen definitions, saved-recording discovery/reopen, guarded segmented recording and finite C5 archives exist as distinct profiles. | Configured snapshots require explicit Stop/Save; live crash recovery, continuous C5 FD and representative performance/soak remain open. Reopening facts is not deterministic model replay. |
| Controlled faults and tests | Authored configured stimulus/count scenarios plus LOCAL-001 missing/invalid/deadline/evidence-gap cases and faulty/corrected profile comparisons through UI/MCP. [Guide](../user-guide/local-ticket.md). | Broader behavior/fault assertions, arbitrary ticket execution and historical-build comparisons remain open. |
| AI/API | Local MCP supports explicit shared motor and configured-run attachment, isolated virtual operations and separately granted finite C5 capture. Built-in workflow guide/examples work outside the repository. [Packaged guide](../user-guide/packaged-ai-workflows.md). | Attached configured tools control the live configured run; the older finite check stays isolated. Configured archive save/open/jobs and historical row pages/source-ID-time queries are covered; installer registration remains open. |
| Jira | Offline issue-response import and authored result drafts in Tickets and MCP; adapter tests use controlled HTTP fixtures. [Guide](../user-guide/jira-ticket.md). | No production HTTP/auth, real-site import or external publication tool. Ticket prose never runs a test by itself. |
| C5 physical CAN FD | One audited request/reply and one [twenty-frame FD64 capture/reopen](../plans/c5-wire3-first-capture.md); finite native/MCP owner composition has software acceptance. | Physical acceptance of that UI/API composition, continuous reception, third-node observation and active operation remain separately gated. |
| Classic CAN bench | Guarded control/recording and historical servo demonstrations with retained diagnostics. | [Incident86](https://github.com/floewald/cansim/issues/86) remains unresolved; clean runs do not establish root cause or recovery. |
| Interchange | Bounded DBC/ARXML import, native ASC/BLF read/write and offline inspection. [Supported profiles](../compatibility/vector-interoperability.md). | Larger/full format variants, broader exports, MF4/LDF/ODX and CANoe project/panel migration need selected profiles and acceptance. |
| Other providers and distribution | Adapter boundaries and source-run Mac examples exist. | Vector XL/Windows and other providers need discovery/acceptance; clean-machine installer, signing/version compatibility and colleague use remain open. |

## Fidelity is a ladder, not a switch

| Level | What it gives us | Main limitation | When it is worth building |
| --- | --- | --- | --- |
| 1. Nominal deterministic simulation | ECUs, periodic frames, panels later, tests, rest-bus behavior, exact deterministic reruns. | Not electrical CAN or bus-load truth. | Implemented first proof: the virtual motor tracer. |
| 2. Controlled virtual faults | Missing/late/wrong signals, stuck plant state, offline controllers, reproducible timeout tests. | Must state whether the fault is plant, ECU, receiver, or logical transport. | Bounded owned timeout/fault cases exist; general scenario authoring is next. |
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
- Python definition generation and bounded native panels are implemented. The
  user controls explicit generation/import; imported files do not run arbitrary
  callbacks. See the [panel guide](../user-guide/python-panel-quickstart.md).
- Tauri/React is the implemented workbench; a new shell/framework is not a
  prerequisite for the next useful engineering workflow.

## Remaining choices and product route

The [feature-decision dashboard](../plans/open-fundamental-decisions.md) owns
open choices: scenario limits, selected workloads, live Jira auth, distribution,
representative external artifacts, professional adapters and any deeper fidelity.
Do not treat the historical first-tracer questions as unresolved prerequisites.

The [milestones](../plans/mvp-milestone-roadmap.md) describe the next useful
outcome: a reusable project with one shared UI/AI measurement, saved original
evidence and repeatable regression scenarios. Hardware and account integrations
extend that path under their own acceptance; they do not block virtual delivery.
