# C5 portable wire3 receive runtime

Base: synchronized main `d1f98f4` (PR151), branch
`codex/c5-fd-receive-runtime`. Continue the approved telemetry/recording-first
batch. This outcome composes a production portable C receive state machine with
the real Rust owner and offline archive. No SDK binding, flash or physical run.

## Boundary and acceptance

One serialized firmware owner retains boot/epoch/sequence history, an immutable
selected profile, four queued observations and one control reply. No allocation,
CAN transmit callback, automatic reconnect, active takeover or fault recovery.
Start is accepted only from Idle/Stopped (or exact immutable duplicate); Ready
fully accepted by the local writer gates capture. Stop fences new observations,
drains the accepted prefix, then emits its exact boundary. Full FD64 survives.
Clock regression, sequence exhaustion, invalid/profile-incompatible observation,
queue exhaustion, source uncertainty and uncertain write preserve first cause.
No ordinary evidence or successful boundary is published after failure.

A separate bounded passive Failed discovery reply remains available after a
source/clock/capacity failure; it never overwrites the retained uncertain prefix.
Any uncertain UART write closes all further output, even diagnostic output.
The existing wire grammar exposes Failed state only, not the local first-cause
enum. No reset or diagnostic query may clear that latch. One callback cannot
reenter mutation. Platform calls must still be bounded; the portable owner does
not preempt blocked SDK/UART calls or prove controller inactivity.

TDD: lowest-layer C tests for each boundary and near miss; byte-stream malformed
input, exact duplicates, no takeover, queue/write failure and callback reentry.
A checked C runtime-produced request/reply transcript must drive the actual Rust
owner, compare its requests, and save/reopen the resulting original receipt.
CTest producer consistency, strict C warnings, ASan/UBSan, focused Rust
composition and final core gate; one bounded review of ownership/fault ordering.

AI/API impact: common production C wire plus shared application owner, no private
AI path. Public desktop/MCP activation still pending the SDK binding and common
background provider. Offline tests establish semantics, not hardware timing,
throughput, electrical reliability or closure of the old Classic incident.

## Batch checkpoint

PR151 is merged; its tree matches reviewed `04e8708`. Next: this portable runtime,
then explicit C5 SDK receive/finite ECU telemetry profiles and shared background
application integration. Routine implementation order is not a user gate.
Physical deployment/test requires current preflight and a separately described
bounded run. Product-level UI/API acceptance remains pending.

## Software verification

Portable API tests were red before implementation; the composition test was red
before its generated runtime fixture existed. All 37 portable CTests pass,
including exact current-producer fixture consistency. Thirteen focused Rust owner
tests pass, including actual C runtime replies through the host owner and exact
healthy/failed archive round trips. Strict C warnings and ASan/UBSan pass.
No firmware profile or deployed image changed.

Bounded source review found that direct packet ingress could bypass the
post-failure stale-byte-prefix fence. A regression reproduced that finding at
every incomplete Discover split; the public boundary now rejects it until the
old delimiter is consumed. Fresh Discover still works afterward. Reviewer
closure: PASS by inspection, not an independent test run. The complete `cargo xtask check` core gate passes. Integration is ready. Local evidence logs:
`/tmp/c5-runtime-ctest.log`, `/tmp/c5-runtime-rust.log`,
`/tmp/c5-runtime-sanitize-run.log`, `/tmp/c5-runtime-prefix-red.log` and
`/tmp/c5-runtime-core-gate.log`.
