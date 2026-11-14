# C5 FD recorded receive owner

Base: synchronized main `a260a8c`, branch `codex/c5-fd-recorded-receive`.
The user accepted telemetry/recording first and autonomous implementation;
implementation order is not a decision gate. This software slice composes the
merged wire3 codecs/admission with one bounded application-owned source,
explicit serial profile and immutable offline recording. No hardware action.

## Outcome and boundaries

One explicit source opening can discover the exact selected profile, Start,
retain original ingress/write evidence alongside admitted full FD frames, Stop,
close and save/reopen its finite receipt. UI and AI integrations must share this
owner. No automatic reconnection, protocol fallback, TX, arming, reset or flash.
Boot chatter is retained during a bounded initial settling interval. One write
per control operation; late replies cannot establish readiness. Idle/Stopped
reports are eligible; active takeover and failed-device recovery are refused.

This finite tracer precedes continuous background recording and product UI/MCP
activation. It does not claim physical throughput, OS I/O preemption, installed
wire3 firmware, a fix of the Classic incident, or indefinite retention.
The later ECU telemetry profile needs explicit finite transmission permission;
no periodic traffic is enabled by receiving or opening a port.

## Acceptance and composition

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Reserve before open, close before release | Real shared registry plus fake source/drop | Conflict/failed opener | OS-wide exclusion |
| One bounded read per poll, exact selected profile | C codec fixtures through real owner/decoder/admission | Wrong profile/state/boot, partial pre-Start Ready | SDK/UART timing |
| Deadline and first fault survive late tails | Injected clock/source tests | Reply at deadline, uncertain write, clock regression | Hung OS preemption |
| Original reads/writes and decoded evidence retained with bounded memory | Exhaustion/batch tests | Full record/byte budget before mutation | Sustained intake |
| Closed receipt reopens unchanged, including FD64 and fault prefix | Actual owner to local writer/reader | Truncated/damaged file, existing destination | Crash durability/live writer |
| Serial profile permits only wire3 capture controls | Real adapter with in-memory I/O | Evidence/legacy/TX-like envelope | Physical port acceptance |

Each request has a distinct fixed ID within a fresh nonzero-nonce attempt.
An incomplete packet started before a control dispatch remains unadmitted through
its delimiter. All bytes from one read are classified before the next dispatch.
Host times are monotonic supplied microseconds; device times are independent.
Original consumed bytes survive a post-read clock/deadline fault without being
admitted as current. Unknown/failed writes never retry. Stop confirms a reported
capture boundary only, separate from source closure and file finalization.

AI/API impact: no product capability change yet; the application owner and
historical receipt are the common boundary for future desktop/MCP. Named gap:
shared C5 background provider and public operations, with actual UI/API parity
acceptance before product activation. No private AI serial path.

Deep lane: one bounded reviewer checks dispatch/deadline/retention and real
owner-to-store composition. Focused Rust tests, adapter tests, docs/diff; one
full core gate when this outcome is complete. C codecs are unchanged; use their
checked-in producer fixtures and existing producer consistency evidence.

## Software checkpoint

Twelve focused application tests pass, including actual C-produced Ready and
FD64 bytes at every frame split, pre-dispatch prefixes, deadline equality,
late writes, clock regression, source faults and exact healthy/failed receipt
save/reopen. The Stop-crossing partial-frame regression was red before its repair.
One real serial-adapter contract verifies capture-only output, partial writes,
flush uncertainty, idle versus EOF and the 256-byte read bound. Owner API and
archive API were red before implementation. Bounded Terra actual source/test
review: PASS; reviewer did not independently rerun checks. Strict all-target
clippy and the final `cargo xtask check` pass (local log
`/tmp/c5-recorded-receive-gate.log`). An initial lint-only gate failure for a
nonminimal Boolean expression was corrected without changing its truth table.

Raw I/O bytes have their own budget; decoded payloads/error strings are bounded
by record count and wire/text limits. Partial current frames spanning Stop still
drain; only a pre-dispatch Stop reply is excluded. The owning contract is
[gateway-receive-owner-v3](../architecture/gateway-receive-owner-v3.md).
