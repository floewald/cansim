# V2.4a — finite RX session archive

Base `2495323`; branch `codex/session-v2-rx-recording`. Deep-lane software-only
outcome: save the finite owner's closed receipt, reopen its typed evidence
offline, and recover only an integrity-verified prefix after damage/interruption.
This is a post-close archive, not a live incremental recorder. No UI, serial
opening, flashing, CAN commands, guarded audit, rotation or indefinite capture.

## Contract and acceptance

- Move the existing immutable RX receipt vocabulary inward to `cansim-physical`,
  re-exporting it from application for compatibility. Storage must not import
  application or own the live session. Do not change owner behavior.
- A separate private `session-v2-rx-archive-v1` file has an explicit magic/schema,
  labelled synthetic/live origin and selected adapter/channel. It stores ordered
  original reads/attempted writes, host clocks/write uncertainty, bootstrap,
  framing errors, typed admission and the closed receipt including omissions.
  Existing snapshot/stream-v1 layouts/readers remain unchanged.
- Reuse v2 packet/payload codecs, not Debug strings or a second CAN grammar.
  Recorded classifications preserve the original decision, not a new live grant.
- Header and indexed length-delimited entries use CRC-32C chaining. A terminal
  receipt binds the prefix; no trailing bytes are allowed for finalized recovery.
  Unknown schema/header rejects; truncation/corruption/order failure stops at the
  first bad entry, never stitches a later valid entry across it. Missing terminal
  receipt is incomplete, not clean. A finalized faulted capture stays faulted.
- Bound input to 8192 records, 4096 bytes/entry, 256 bytes/detail and 4 MiB/file.
  Validate before creating a new private file; refuse overwrite. Write/read-back/
  file-sync success is local writer evidence, not a directory/power-loss promise.
- Demo CLI may archive the actual C fixture through the real owner and inspect
  offline without opening hardware. Hardware recording integration is next.

## Boundary/evidence matrix

| Boundary / claim | Check and near miss | Still unproven |
| --- | --- | --- |
| C producer → owner → archive → reopen | Actual fixture, fragmented reads, complete typed equality; corrupted ingress stays faulted | Physical timing/new HIL |
| Receipt → storage | Raw bytes/clocks, every record category, uncertainty/omissions preserved; invalid/unbounded values refuse before create | Live durability/performance |
| File → immutable history | Truncate/corrupt/reorder/trailing/unsupported schema; verified prefix only | Hostile concurrent filesystem mutation |
| Writer completion vs capture completion | Faulted receipt may be structurally finalized, absent footer cannot be | Guarded audit/actuator safety |

One targeted adversarial review: recovery truth and preservation of typed evidence,
stop once actionable findings are closed. Red-first tests, focused storage/owner/
CLI checks, then one `cargo xtask check` at the completed boundary. No hardware.

## Checkpoint

- [x] Red-first test failed on missing inward model/storage API before implementation.
- [x] Immutable vocabulary moved inward with compatible application re-exports;
  existing owner lifecycle/limits unchanged. No new crate dependencies.
- [x] Seven storage tests: every record/category/fault, shared golden payloads,
  original malformed bodies, every truncation/byte mutation, missing/swapped/
  foreign chains, unsupported header, size refusal and create-new protection.
- [x] Actual-C owner → save → reopen equality for a clean capture, uncertain
  dispatch and retention exhaustion; all eight owner tests pass.
- [x] Two CLI tests pass. Manual software-only save/inspect smoke exits 0/0:
  49 records, one synthetic Classic frame, exact Ready/Stopped and no omissions.
  Local artifact: `/tmp/cansim-v2-archive.rUg9eq/demo.csra` (not committed).
- [x] One read-only adversarial review passes with no material findings; it
  independently reran all seven storage tests. No additional review required.
- [x] Final `cargo xtask check`: PASS, 500 tests plus formatting, warnings-denied
  lint and validation of 183 Markdown files. Whitespace/diff check passes.
  No native rendering, firmware/HIL, load or power-loss claims.
- [x] Integrated through PR #41 at `597048c`; local main synchronized before
  starting the incremental recording follow-on.

Focused commands:

```sh
cargo test --locked -p cansim-recording-local --test session_v2_rx_archive --offline
cargo test --locked -p cansim-application --test session_v2_rx_owner_contract --offline
cargo test --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline
```

Final gate: `cargo xtask check`; log `/tmp/cansim-rx-archive-final-gate.log`.
Keep unrelated backlog/bench-plan/inventory edits out of the slice. Next remains
live v2 recording integration and the shared background owner, not cosmetic UI
changes, a cap increase or a claim that full V2.4/guarded audit is complete.
