# Explicit gateway session v2 — staged implementation

Contract slice: `codex/gateway-session-v2-contract`, synchronized main `76620d4`.
Preserve unrelated backlog/bench-plan/inventory edits. This checkpoint changes
documentation only: reusable lesson, ADR and a reviewable target lifecycle.
It does not fix the deployed v1 runtime or authorize physical access.

## Immediate outcome and checks

- One [contract](../architecture/gateway-session-v2.md) covers fresh/repeated
  Start, late/duplicate replies, old bytes, Stop, failure and existing authority.
- No silent legacy fallback, implicit Arm, evidence clearing or event reordering.
- One read-only adversarial review for lifecycle/sequence/authority contradictions;
  resolve material findings before treating the contract as implementation-ready.
- Existing seven composition regressions remain unchanged and pass. Markdown
  and diff gate suffice for this docs-only slice; no repeated full Rust suite.

## Behavioural boundary

| Boundary | Producer guarantee / consumer assumption | Owner / failure rule | Required composition evidence |
| --- | --- | --- | --- |
| Gateway v2 writer → host v2 session | Identity-tagged old prefix, correlated Ready, then fresh facts; local write is not peer receipt. | Single gateway owner fences admission; host establishes current scope only at matching Ready; uncertainty is retained. | Actual C output accepted by real Rust parser with arbitrary fragmentation and adversarial lifecycle order. |
| Session fence → controller | Revoke unused grants/intents; retain controller-admitted results. | Final enqueue guard serialized with fence; unresolved accepted TX blocks fresh Ready. | Spy enqueue remains zero after fence; admitted TX keeps terminal/Unknown identity through Stop/reconnect. |
| Intake → recording/display | Lifecycle and omissions are evidence, not CAN frames. | Canonical writer/schema distinct from bounded UI cache. | Round-trip bootstrap/fence facts and failure receipts; unsupported schema refuses without data laundering. |

## Delivery checkpoints

- [x] V2.1: Freeze exact v2 envelope/type/payload layout and implement pure
  Rust/C wire codecs with shared golden vectors. Both modes reject mixed versions;
  production v1 remains default/unchanged. No USB/CAN I/O.
  - [x] Envelope-only checkpoint: [V2.1a codecs](gateway-v2-envelope-codecs.md).
  - [x] [V2.1b session-control payloads](gateway-v2-session-payloads.md).
  - [x] [V2.1c receive-evidence payloads](gateway-v2-evidence-payloads.md).
  - [x] [V2.1d scoped guarded TX payloads](gateway-v2-tx-payloads.md).
    Pure grammar complete; codecs are not a live session or runtime repair.
- [x] V2.2: Implement the portable gateway lifecycle/fences and bounded replay
  receipts through its actual queue/writer/controller seams. Test source output
  against the real Rust consumer; do not introduce a separate mock runtime.
  - [x] [V2.2a RX-only runtime/admission tracer](gateway-v2-rx-runtime.md).
    Receive-only success does not verify guarded controller behavior.
  - [x] [V2.2b guarded runtime/controller fences](gateway-v2-tx-fences.md).
    Actual C writer/enqueue seam and Rust guarded-evidence composition only;
    no deployed controller binding, host owner or application TX authority.
- [ ] V2.3: Integrate explicit host mode, passive discovery, Start/Ready admission,
  bounded retries, bootstrap retention and Stop in the single background owner.
  Preserve application reservation, fault latch and final enqueue policy.
  - [x] Finite RX-only [CLI tracer](session-v2-rx-cli.md): one owned byte port,
    bounded bootstrap/diagnostics, actual-C request/reply demo and control waits.
    Guarded background-owner integration remains open.
  - [x] [Finite background RX prerequisite](session-v2-background-rx.md):
    autonomous intake through the real v2 reducer, passive bounded receipt
    cache/cursors, explicit Stop/shutdown and retained reservation through join.
    No guarded TX, recorder attachment, native binding or indefinite intake.
  - [x] [Explicit guarded-result observation](session-v2-guarded-observer.md):
    same finite owner/handshake and typed RX/TX horizon; TX concerns latch the
    outer owner and survive archive/page reopen. Default RX callers unchanged.
    No host command-write methods, pending-intent correlation, command audit,
    native/firmware or hardware-control claim.
- [ ] V2.4: Persist typed lifecycle/bootstrap/authority evidence with an explicit
  format revision and round-trip/recovery tests. Existing v1 artifacts stay readable;
  no discarded unknown facts or silent migration. Gate live recording on this.
  - [x] [V2.4a finite RX archive](session-v2-rx-recording.md): closed typed receipt,
    original ingress/write evidence, explicit omissions and bounded prefix recovery;
    actual-C owner → save → offline reopen. Not live durability or guarded audit.
  - [x] [V2.4b incremental finite RX sink](session-v2-incremental-recording.md):
    software owner → per-entry read-back/sync → reopen before capture Stop;
    pending/uncertain recovery and explicit receipt-bound finish. No hardware/
    background integration, complete guarded audit or indefinite capture.
  - [x] [V2.4c bounded storage worker](session-v2-recorder-worker.md): nonblocking
    finite FIFO, separate persistence acknowledgement, explicit drain/receipt
    finish and failure/close recovery. Background RX attachment is next; no
    native/hardware/guarded/indefinite recording claim.
  - [x] [V2.4d recorded finite background RX](session-v2-recorded-owner.md):
    fresh recorder before source creation, original settled prefix independent
    of view eviction, storage failure independent of source Stop and explicit
    receipt-bound finish after source join. No mid-session intervals or guarded
    audit; native/hardware/long-running migration remains open.
  - [x] [V2.4e CLI composition](session-v2-recording-cli.md): synthetic background
    recording/reopen and prepared explicit finite receive-record command.
    Source receipt export precedes storage finish; new HIL acceptance remains
    pending current operator confirmation/authorization, not old setup receipts.
- [ ] V2.5: Bind gateway firmware mode/build manifest and CLI selection. Add
  explicit receive/transition diagnostics; no speculative UI rewrite. Do not
  expose a partially implemented v2 path as ready for control.
  - [x] Opt-in `session-v2-rx` ESP profile and receive CLI prepared/compiled;
    independent manifest guards, no TX. Selected RX HIL receipts are below;
    live recording and guarded platform migration remain open.
- [ ] V2.6: Separately authorized HIL: same-boot new host and fresh boot, passive
  capture first, then independently authorized guarded TX if eligible. Preserve
  original pin/host evidence; create new regressions for any new fault.
  - [x] [First RX session after gateway flash](../../hil/fixtures/session-v2-rx-2026-10-15.md):
    60 real Classic frames, explicit Ready floor and clean Stop. Same-boot
    replacement, power-on timing and guarded TX were not verified by that run.
  - [x] Same-boot fresh host after clean Stop, in the same receipt: unchanged
    boot, epoch 1 → 2, Ready floor 60, sequences 60–119, clean Stopped next 120.
    Active-capture takeover, fault recovery and power-on timing remain open.

## Executable acceptance scenarios for V2.1–V2.3

1. Discover writes no CAN and starts no capture. Wrong version/field/correlation,
   nonce/epoch exhaustion and unavailable output capacity cause no state mutation.
2. Cold start emits matching Ready before new observations; next event starts at
   its declared floor, not a fabricated zero. Wrong Ready cannot poison scope.
   A lost first Ready followed by a retry must expose any skipped new-session
   positions relative to the original floor, not silently accept a later origin.
3. Same-boot replacement drains old evidence without reordering/relabeling it;
   foreign/pre-Ready bytes stay bootstrap evidence and cannot seed live status.
   An old-session event after matching Ready instead faults current authority,
   without advancing its horizon; preserve the rejected evidence.
4. Duplicate Start/Ready does not allocate an epoch, renew grants, duplicate
   observations or regress the sequence horizon. Stale Start after Stop cannot
   reopen capture; stale Stop cannot close a newer one. Changed duplicate fields
   within the same `(boot, nonce, request ID)` are rejected. Fresh nonce B with
   correct predecessor is accepted even when it reuses old nonce A's request
   number 1. Test supplied-clock retry limits/cessation, not wall-clock sleeps.
5. Partial packet attachment at every encoded offset, damaged Ready, write/flush
   failure and queue/retention exhaustion retain uncertainty. No automatic fallback,
   reset, control retry or falsely clean readiness/stop.
6. Start/Stop cancel pre-controller intent with audit; a target queued just before
   the fence cannot escape afterwards. Already accepted TX yields its real terminal
   or explicit uncertainty; Unknown cannot unblock replacement while old controller
   work may still execute. Missing terminal evidence leaves Stop failed/unconfirmed
   at its host deadline. No fake controller success or invented platform abort.
7. A current-session gap/bus-off/protocol fault still latches Arm/Move despite a
   healthy tail or repeated Ready. Ready and Stop are not actuator-stop proof.

## Return point

V2.1 pure grammar is complete with the scoped TX checkpoint above. The finite
[RX CLI/profile checkpoint](session-v2-rx-cli.md) and the two separately authorized
RX HIL receipts are complete. The [V2.4a archive](session-v2-rx-recording.md) now
preserves closed RX receipts. Guarded background ownership, live storage and
platform work remain open; do not mark whole
V2.3/V2.5 complete or expose control. Reused COBS/CRC primitives do not broaden legacy
acceptance. Keep the original seven startup tests as historical/legacy
contracts; add new-mode cases rather than changing their expected faults to
make the architecture appear repaired. The original contract-slice receipt
below is historical; see individual checkpoint plans for implemented codecs.

Verification: all seven existing startup composition tests PASS via
`cargo test --locked -p cansim-application --test gateway_startup_composition_contract --offline`.
`cargo xtask docs` PASS (167 Markdown files); diff check PASS. One bounded
read-only review found two P2 contract ambiguities: post-Ready foreign traffic
must fault, and duplicate-request keys must include attempt identity. Both are
corrected above with explicit acceptance scenarios; finding closure PASS.
Source inspection also removed an unsupported claim about an existing controller
deadline: unresolved controller work stays blocked, not fabricated canceled.

These are reviewed target rules and future test cases, not implemented v2
tests or a fixed runtime. No full core gate repeated for documentation-only
changes, no firmware compilation or hardware access. The implementation
checklists remain open until code and its stated evidence exist. Check Git/PR
integration and current-work before resuming; later slices begin on synchronized
main, not on the historical contract branch.
