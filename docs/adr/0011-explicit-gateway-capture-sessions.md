# ADR 0011: Explicit gateway capture sessions

## Status

Accepted target direction on 2026-10-15; partially implemented in opt-in
codecs/runtime and the [finite RX CLI/profile](../plans/session-v2-rx-cli.md).
The selected bench gateway has separate opt-in RX-v2 HIL evidence; default
desktop/guarded host entrypoints still use wire v1. Finite post-close RX
archives do not yet provide live recording or guarded audit persistence.
Detailed lifecycle rules and delivery gates
are in the [v2 session contract](../architecture/gateway-session-v2.md).

## Context

An active gateway preserves evidence ordering by sending older queued events
before a refreshed capability. A fresh host requires correlated capability
before admitting events. Both rules have passing component tests, but their
combination lacks an unambiguous fresh-attachment boundary. Actual portable-C
output through the real Rust consumers reproduces the mismatch. A paired
capture also shows that not every warm attachment fails; older malformed-byte
incidents remain a separate unresolved question.

## Decision

Introduce an explicitly selected, incompatible v2 gateway protocol with passive
discovery and distinct Start → Ready and Stop → Stopped operations. Identify a
capture session separately from gateway boot, configuration and per-boot event
sequence. Start establishes capture ownership, not recording or CAN TX authority.
Ready means a correlated ordered boundary, not proof the peer remains alive.

Preserve v1 only as an explicit legacy choice, without silent fallback or mixed
versions on one connection. Preserve old-session evidence and uncertain TX
outcomes; neither Start nor Stop clears a host fault latch. New authority always
requires a separately eligible, deliberate Arm. No per-frame ACK is introduced.

## Consequences

- Rust/C codecs, firmware runtime and host owners must implement the same
  lifecycle, including stale traffic, duplicate requests and partial writes.
  Test actual producer output through the consumer before HIL.
- Fresh sessions use a checked per-boot capture epoch plus host attempt nonce;
  they do not reset boot/configuration or fabricate a new sequence origin.
- Pre-Ready/old-session evidence remains distinguishable from current CAN facts.
  Persistent support needs an explicit lifecycle/evidence format revision;
  existing recording formats must not silently discard new facts.
- This does not make UART an authenticated interface, replace application
  reservations, add generic TX, or prove actuator shutdown. Loss of the host
  cannot be detected merely because serial writes still succeed.
- Stage delivery: reviewed contract; pure wire codecs; portable runtime and
  composition; host ownership/storage; platform integration; separately
  authorized HIL. Do not deploy a half-migrated pair or claim this ADR fixes v1.

## Revisit trigger

Revisit if a concrete adapter cannot preserve the boundary with bounded queues,
or if representative load/reconnect evidence requires another flow-control or
peer-liveness mechanism. Do not generalize this private serial protocol into a
universal CAN/LIN/other-protocol frame or permission model.
