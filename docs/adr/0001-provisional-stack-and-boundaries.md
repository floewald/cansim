# ADR 0001: Provisional desktop stack and engine boundary

## Context

Cansim needs a high-throughput CAN engine, a sophisticated desktop UI, and an
architecture that can outlive a first UI choice.

## Decision

Use Rust for the engine and treat it as independent of the desktop shell. The
provisional shell is Tauri with a React/TypeScript frontend. The core does not
depend on Tauri, React, or UI timing semantics.

## Consequences

Rust owns capture, recording, simulation, timestamp behavior, transport
adaptation, and protocol services. The UI owns workspace interaction and
presentation. Electron, Qt, or another client could be evaluated later without
rewriting the engine.

## Revisit trigger

Revisit after a trace-rendering tracer bullet has measured a representative
high-rate fixture, or if a concrete operating-system integration requirement
cannot be met by Tauri.
