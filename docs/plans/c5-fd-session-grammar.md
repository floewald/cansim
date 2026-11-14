# C5 FD session-control grammar

Branch `codex/c5-fd-session-grammar`, synchronized base `c3f584e` after PR148.
This is the next dependency in the authorized shared C5 transport batch.

## Outcome

Pure C/Rust wire3 Discover/Report/Start/Ready/Stop/Stopped/Refused payloads.
Reuse identity/state/refusal values; share the exact nine-byte capability codec
with wire3 evidence. No legacy packet admission, TX grammar, serial opening,
firmware, runtime state transition, desktop/API activation or HIL.

Report is 34 bytes, Ready 74. Other layouts retain v2 grammar; Stopped only
represents no v3-session TX work (tag zero), never actuator stop or bus silence.
No constructible TX disposition variants. Start predecessor MAX is representable;
Ready requires a checked successor. Parsing cannot correlate or admit a session.

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| C and Rust agree on all control payloads | Actual C-producer fixture consumed by Rust | Wrong operation/version/request ID | Session ownership |
| Rates agree with evidence grammar | One shared capability codec, both paths tested | Modes/rate mismatch | Controller readiness |
| Exact identity/state/epoch and boundaries | Round-trip and grammar rejection tests | Zero nonce/epoch, MAX successor, bad provenance | Live ordering |
| Receive-only stop summary | Exact 50-byte Stopped test | v2 terminal/unknown TX disposition | Physical quiescence |
| Bounded atomic parsing/encoding | All truncations/trailing bytes, mutable C sentinel tests | Wide enum/invalid identity | Serial throughput |

Deep-lane plan review: Terra PASS. Apply one bounded final diff/test inspection
for shared-capability consistency and receive-only semantics. Focused C/Rust
composition checks then final core gate. No repeated unchanged HIL tests.

AI/API impact: no product capability change; codec foundation for the same
shared application owner. Explicit remaining gap: C5 owner, recording and
adapter integration exposed equivalently to desktop and MCP, including selected
rates, admission/fault state and bounded read-only results.

## Checkpoint

PR147 physical reference and PR148 receive framing/evidence are merged. Session
control grammar in progress. Next: receive admission and bounded runtime owner.

## Verified checkpoint — 2026-11-14

Red-first C/Rust tests failed on absent session APIs before implementation.
Five new Rust session contracts and five receive-evidence regressions pass;
all seven actual C-produced messages are consumed/re-encoded exactly in Rust.
All 35 portable CTest entries pass, including both v3 fixture consistency
checks and unchanged legacy regressions. New C session tests pass ASan/UBSan;
strict all-target physical clippy and final `cargo xtask check` pass.
Bounded Terra source/test review: PASS, no actionable findings; reviewer did not
independently rerun execution gates. No endpoint, flash or physical I/O occurred.

Next eligible slice: pure receive admission with selected full FD profile,
immutable Ready floor, identity/config/sequence/clock validation, first-fault
latching and exact Stop boundary. Initial plan review passed. Shared runtime,
recording and desktop/API integration remain separately pending, not proved.
