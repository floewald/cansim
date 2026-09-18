# Architecture decision exploration

## Status

This is a discussion document. It makes options and evaluation criteria visible;
it does **not** select an implementation architecture.

## Constraints already agreed

- The simulator is the default development/test environment; ESP32 is opt-in
  hardware-in-the-loop validation.
- The Rust engine must not depend on Tauri, React, or UI timing.
- Physical transmission is explicit, scoped, and auditable.
- Vector artifacts are imported inputs; they are not Cansim workspace state.
- UI calls application services; the domain owns ports; adapters implement them.

## Candidate shape

```text
React/Tauri presentation
  typed commands, queries, bounded subscriptions
                ↓
Application: workspace, sessions, permissions/arming, orchestration
                ↓
Domain: canonical events, clocks, filtering, simulation, recording, replay,
        decoding; owns the port contracts
                ↑
Adapters: virtual bus, files, ESP32 serial, SocketCAN, vendor hardware
```

Important ownership rules:

- The recorder consumes canonical events before UI rendering; a slow or closed
  UI cannot decide whether capture is complete.
- The application layer, not the UI or adapter, owns a physical session's armed
  state and its audit trail.
- The virtual bus is a real adapter to the same contracts—not a test-only mock.
- Domain code has no OS, serial, Tauri, React, or vendor SDK imports.

## Options to evaluate

| Concern | Option A | Option B | Option C | Current lean, not a decision |
| --- | --- | --- | --- | --- |
| Engine form | In-process Rust library | Rust engine process with local API | Remote-first daemon | In-process first, preserving a versioned local API boundary. |
| Desktop shell | Tauri + React | Electron + React | Qt/QML client | Tauri, pending the measured trace bullet. |
| Trace delivery | Event per UI call | Bounded batches/pagination | UI queries a trace store only | Record all events; use bounded subscriptions plus queries. |
| Capture storage | Direct interchange-file write | Internal append-only capture then export | Database-first capture | Internal crash-resilient capture, then export. |
| Workspace config | YAML | JSON with schema | Project bundle/database | Readable files with validation and explicit migrations. |
| Simulation extension | Declarative only | Declarative plus Python | WASM/plugin host | Declarative first; choose scripts after safety/API decisions. |
| Automation | UI automation | Local HTTP/RPC API | Local MCP-style server | Structured capability API, virtual-safe by default. |
| Plugins | General SDK now | Narrow extension points later | No plugins | No general plugins early. |

## Questions that shape the decision

1. Is Windows required as a first-class platform from the beginning?
2. Does the long-term CANoe-replacement ambition prioritize high-rate live
   capture, diagnostics, simulation, or panels first?
3. Must a workspace remain an ordinary Git-reviewable folder, or may it include
   a small generated cache/database?
4. Should scripts target simulated ECUs/tests only, or end-user workflows too?
5. Must the whole tool, including AI integration, work fully offline/local?
6. What are the typical recording duration, bus count, rate, and CAN FD usage?
7. Are GPL dependencies, third-party binaries, or sample artifacts constrained
   by company policy?

## First tracer bullet after the foundation

```text
deterministic two-ECU virtual fixture
  → canonical events in Rust
  → short recorder session
  → paged/batched trace query
  → desktop rendering
  → replay with the same event order and timestamps
```

It deliberately excludes DBC import, Python, real CAN hardware, panels, and a
production interchange format. Its acceptance criteria are:

1. Repeated domain runs produce identical event content and ordering.
2. Recorder completeness does not change if UI delivery is slowed or stopped.
3. The UI shows a useful initial slice and filters without turning the whole
   capture into DOM rows.
4. Recordings state virtual provenance, fixture/version, and clock mode.
5. An adapter disconnect produces a typed event without ending the application.
