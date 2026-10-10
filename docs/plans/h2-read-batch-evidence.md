# H2 ordered read-batch evidence repair

Base: `7dda88e`; branch: `codex/h2-read-batch-evidence`. Software-only
prerequisite before returning to native live recording intake (R2/M2/H2d).

## Incident and bounded outcome

The previously recorded reader defect is visible in code: `decoder.push`
consumes an entire OS read, but `read_once` returns at the first packet/control
error. Already produced evidence and the decoded tail are discarded. A synthetic
capability → damaged envelope → observation stream in one read must retain the
same ordered evidence as split reads. This is not an explanation of an old HIL
incident; original rejected bytes for that incident are unavailable.

Return ordered per-item successes/errors, preserving the outer error for OS
read failures. Retain every admissible result in the desktop before returning
the first failure. Packet/control/read failure latches Arm/Move refusal in the serial
adapter until a confirmed transport reset/reconnect. Explicit Disarm remains
subject to its existing protocol guards; a fault never means disarmed.
Desktop admission failures separately latch Arm/Apply in the native owner.
Errors remain command/report diagnostics, not new durable raw fault facts;
only the first batch error is returned. Later polls may display retained facts
but neither native nor frontend command lockout is cleared by that success.

No new hardware actions, retry, firmware, UI redesign, storage format, H1 change,
long-running capture or general transmitter. The read buffer remains 256 bytes;
this does not prove high-rate losslessness or retention beyond existing bounds.

## Evidence matrix

| Claim | Evidence | Near miss | Unproven |
| --- | --- | --- | --- |
| Valid evidence survives a packet error | Concatenated versus split byte-stream regression | All-valid, fragmented and empty reads | Historical HIL cause |
| Control errors cannot discard the tail or enable TX | Malformed/uncorrelated result and post-fault write tests | Existing normal Arm/Move/Disarm lifecycle | Firmware/controller behavior |
| Desktop retains evidence before reporting failure | Native pure batch-ingestion test | Application admission refusal | Native window/HIL |
| New commands remain blocked | Adapter fault latch and existing H2 frontend regression | Fresh reset requires fresh grant | Powered actuator safety |

One targeted adversarial review: evidence retention versus post-fault authority.
Focused Rust tests first, existing H2 frontend regression, then one
`cargo xtask check` at the finished slice boundary. No physical check without
fresh role/profile/wiring/actuator/serial-owner confirmation and authorization.

## Checkpoint

- [x] Red regression, repair and meaningful near misses.
- [x] Desktop integration and focused review closure.
- [x] Final checks, docs and commit/PR readiness.

Evidence: the initial combined-read test failed with only `packet-fault`,
instead of capability/fault/frame. Both native tests also failed red with one
retained fact instead of two. The repair passes six added serial regressions
(split/combined, write cleanup, pending Arm and controller continuation,
unexpected request, OS read/timeout) and two native admission regressions.
Existing normal lifecycle tests remain passing. The single targeted review
identified latch lifetime through write cleanup and application early returns;
both findings are regression-tested and closed with no remaining material issue.

Final software gate: `cargo xtask check` passed, including formatting, lint,
deterministic core tests and 133 Markdown files. All 31 desktop Rust tests and
desktop all-target Clippy passed offline. `npm run test:h2` passed on the verified
Node 24.21.0/npm 11.19.0 runtime. Frontend sources were unchanged; no native
window, firmware, HIL, platform-runtime, sustained-load or durable error-export
claim. No serial port was opened. Git diff whitespace checks passed.

Tested code commit: `48d59349c00c86155526f3c525a0d816b0f77a85`.
[PR #5](https://github.com/floewald/cansim/pull/5) contains this bounded repair;
the follow-up receipt changes docs only and needs only Markdown/diff checks.
Merge the verified head under the user's standing policy, then synchronize main.
If PR #5 is already merged when resuming, do not recreate this work: inspect Git
and return to native H1 finite recording intake on a new branch.

Resume: `cargo test --locked -p cansim-esp32-serial h2_batch`.
After this repair return to native H1 finite recording intake; H3b startup cause
and native/HIL acceptance remain separate.
