# Architecture overview

## Goal

Keep CAN behavior deterministic, testable without a desktop UI, and independent
of a particular physical interface. The UI should be excellent at exploration;
it must not own capture, timing, or protocol truth.

## Ownership and dependency direction

```text
Desktop UI / local automation clients
                ↓
Application services and workspace state
                ↓
CAN domain: events, clocks, filters, scheduling, recording, decoding

Adapters implement ports owned inward:
virtual bus | ESP32 serial | SocketCAN | vendor interfaces
```

- The UI requests commands and renders presentation data. It receives batched
  trace updates; it is never the recording pipeline.
- Application services own sessions, user intent, safety state, and workspace
  persistence.
- The domain owns canonical frame/timestamp semantics, deterministic simulation,
  recording/replay, and decoding.
- The domain owns the contracts (ports); adapters depend on those contracts and
  translate external systems into them. In Rust crate dependencies this points
  inward: adapters must not cause the domain to import serial or vendor details.

The eventual Rust engine is independent of Tauri and React. Tauri is the
provisional desktop shell, not an architectural dependency of the core.

## Protocol-family boundary

The domain has a small shared coordination layer for session lifecycle, virtual
clock ownership, event provenance, recording/audit integration, and passive
subscriptions. Protocol modules own their own semantics and adapter ports:

```text
shared session / clock / recording / audit coordination
             ├── CAN module: Classic CAN, CAN FD, CAN adapters
             └── future LIN module: LIN schedules, responses, LIN adapters
```

The shared layer does not define a universal frame, generic send API, or
protocol-neutral physical-transmit permission. It can carry a typed event's
operational metadata; CAN and future LIN retain their own frame/event models.
The UI may derive common trace rows for display without replacing canonical
typed data. See [ADR 0003](../adr/0003-protocol-family-boundary.md).

## Early guardrails

- Keep transports replaceable at coarse boundaries; do not create an interface
  per small type.
- Capture losslessly in the engine and render a controlled view of that stream.
- Treat imported DBC/ARXML and Cansim workspace configuration as distinct.
- Add a new external protocol only with a named acceptance contract and tests.
