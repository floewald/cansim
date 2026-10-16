# Guarded v2 ESP profile and controller binding

Base `f452343`; branch `codex/guarded-v2-esp-profile`. Software-only deep lane.
Batch target: join the audited fixed command owner to an explicitly selected
compatible gateway, then background/native composition; stop before hardware
without fresh preflight. UI design, CAPL-style automation, panels and rest-bus
simulation remain the subsequent discussion, not implicit scope here.

## Outcome and non-goals

Add a separate `session-v2-guarded` gateway image selection and source/hash-bound
build/flash tooling. Bind the existing portable guarded runtime to UART/TWAI
through one serialized platform loop; receive-only and legacy profiles remain
unchanged. This is not a firmware capability certificate, host/native migration,
generic sender, automatic recovery, servo change or authorization to flash.

Use the existing fixed motor-target enqueue validation. The new profile uses
single-shot controller submission (no automatic CAN retransmission), distinct
from unchanged legacy H2. Clear TX_SUCCESS means controller-reported success;
TX_FAILED means controller error, not a guessed missing ACK. Contradictory
terminal flags, bus-off/reset or alert-read failure retain Unknown for live
controller work and latch source failure; silence alone never retires work.
RX overflow/bus errors also fail closed. No terminal can be synthesized by
Stop, Disarm or elapsed time. Drain old alerts before admitting new work.

Keep exact correlation in the existing runtime, bounded UART/RX/outbox work,
fresh final-enqueue time and no raw RX mutation outside its guarded wrapper.
An explicit source-failure wrapper invalidates permission and preserves pending/
controller identity. Once failed, no further dispatch or fabricated clean Stop.
The pinned SDK's software TX queue can return an error after copying a frame
during a bus-off race. This profile therefore disables that queue and uses only
the controller's immediate slot: callback false must mean definitely not
accepted. Legacy H2's queue and retransmission behavior remain unchanged.

## Evidence matrix

| Boundary | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Profile/configuration → actual entrypoint | Compile macro matrix: correct profile passes; RX/H2/fault/wrong-role/cached mismatch refuse | Flashed image identity |
| Actual platform step → portable runtime → controller seam | Compile real platform C with fake SDK I/O only; Start/Arm/one target/Accepted/terminal/Disarm/Stop, explicit enqueue refusal, expiry, stale/contradictory alerts, read/source failure | Electrical timing, OS/SDK scheduling, ECU effect |
| Exact motor frame → TWAI | Real enqueue function with fake TWAI: fixed identity/payload, single-shot only for new profile; malformed nearest frames refuse | Wire ACK/physical transmission |
| Tooling → verified image selection | Existing stubbed SDK/esptool tests: separate build/manifest; cross-profile/role/hash/missing-build refusal before flash boundary | Real ESP-IDF build or physical flash unless separately recorded |

TDD at the changed seam, one targeted adversarial review for stale terminal
association/false completion/profile mixing; focused C/tooling contracts first,
then final Rust/docs gate once. Compile SDK image if available, build-only,
after a clean source checkpoint; no serial open/analyser/flash/reset/control.

## Checkpoint

- [x] Red-first profile/tooling refusal and hardware-slot queue contract.
- [x] Actual platform/runtime/enqueue tests: scoped cycle, old alerts, delayed
  completion, contradictory/unsafe masks, late terminal after failure,
  alert-read errors, enqueue refusal, callback reentry, two expiry boundaries,
  post-UART source failure, short UART write and 32-frame bounded drain.
- [x] `h1ctl host-test` PASS: 20 C/fixture/profile checks, source guards and
  both v2 profiles' stubbed build/flash manifest tests. Log
  `/tmp/cansim-guarded-v2-profile-host.log`. No hardware accessed.
- [x] Targeted completed-diff review PASS, no actionable P1/P2. Named risks:
  stale terminal association, false completion, permission failure and profile
  mixing; pinned SDK immediate/queued submission paths inspected.
- [x] `cargo xtask check` PASS: 591 Rust tests, format/lint and 207 Markdown
  files. Log `/tmp/cansim-guarded-v2-profile-final.log`; production/test code
  checkpoint `ffcbcb0`. Subsequent receipts are docs-only.
- [x] Pinned ESP-IDF compile-only build PASS at `ffcbcb0`; app SHA256
  `05aa2310831019a1f78eee800ed9e69e2e3b5074c33afef93b69eb23af7c34f8`.
  Separate `build-session-v2-guarded/cansim-h1-build-manifest.txt` binds source,
  board config, SDK and every flash image. Log
  `/tmp/cansim-guarded-v2-profile-idf.log`. Initial sandbox process-inspection
  restriction was resolved by an approved build-only execution, not code/SDK
  changes. Nothing flashed/opened; the manifest is not for later revised HEADs.
- [ ] Integrated and main synchronized; exact next batch step recorded.
