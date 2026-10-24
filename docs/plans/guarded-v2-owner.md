# Guarded v2 owner: persisted intent before dispatch

Base synchronized `dd84edb`; branch `codex/guarded-v2-owner`. Deep-lane
software-only continuation of the approved required-audit contract.

This records the original finite default. Native now explicitly opts into the
[WT3b1 repeated-cycle extension](python-defined-motor-workspace.md#wt3b1--repeated-explicit-cycles-without-reconnecting);
the original `attach` API still enforces one cycle. Historical receipts below
are not expanded into physical repeated-cycle or command-soak evidence.

## Bounded outcome

Compose the existing RX-v2 guarded observer, real audit worker and command
correlator into one fixed motor demonstration owner. One already-established
guarded observer is consumed, never cloned or reopened. Attachment requires
Capturing, healthy matching Ready/report scope, 500-kbit Classic fixture and a
fresh matching audit worker. Caller selection is explicit; discovery alone
does not certify a flashed guarded image. Native/profile binding remains later.

This finite tracer permits one explicit Arm, one target and one Disarm per
owner, using distinct fixed IDs 10/11/12 (capture IDs remain 1/99/100). No
re-arm/retry, generic frames, cyclic sender, UI/native/firmware migration or
hardware action. A canceled one-shot action is not silently replaced.

## Ordering, policy and evidence

- Stage exact intent and preparation time, submit it to the real audit worker,
  retain its sealed ticket and prepare the existing correlator. No port write
  on queue admission or handle queries. A pending intent is cancelable.
- `poll` first performs existing bounded intake and consumes every resulting
  record. Audit latency does not block source reads. Dispatch requires a later
  idle read and complete decoder boundary, then fresh monotonic time, current
  Ready/report/scope/bitrate, first-fault and worker-health checks. Previously
  read partial replies must never cross a command boundary as post-write proof.
- One exact ACK plus current checks permits the sole port writer to send only
  the retained bytes. Preserve original preparation and separate completion
  time/outcome. Uncertain writes latch; no automatic retry or new Arm/target.
- Only the original Arm's correlated grant establishes permission. A target
  consumes it at attempted dispatch; expiry is checked against latest device
  evidence and a conservative host duration budget starting at Arm preparation.
  Never subtract unrelated host/device clock origins. Gateway final enqueue
  remains authoritative for actual arrival-time expiry.
- Source/sequence/framing/Unknown and contradictory results inhibit new work;
  later healthy traffic/ACK cannot clear a fault. Required audit failure is
  separate: retain controller identity and subsequent real results in memory;
  preserve explicit protocol-valid Disarm, reporting unsaved audit gaps rather
  than claiming durability. Healthy-audit Disarm still awaits its intent ACK.
- Optional full trace is not owned/stopped by this object and cannot detach
  its required audit. Existing RX-only and observer entrypoints remain no-TX.
- Reserve a complete finite-cycle audit allowance at attachment: fresh worker
  queue >=32, maximum 32 compact entries retained/submitted (3 intents, local
  receipts, results, first later status and bounded decisions). Thus capacity
  is not consumed by ordinary periodic frames, and delayed storage cannot crowd
  out the fixed cycle's outcome slots. Each command has six first-result-kind
  slots, plus one unowned result and one source-fault observation per owner;
  repeated results remain in the bounded source receipt, with an explicit
  coalesced count in status and the close decision. Including three intents,
  three writes, eighteen result kinds, one later status, unowned/source faults,
  first-fault/three cancellation decisions and close summary stays <=32.
  This is compact command audit, not all raw traffic. Storage uncertainty can still fail;
  reservation is not a durability guarantee. Existing source retention remains
  finite and can fault honestly; preserve last known controller identity.
- Capture Stop, source resource close and audit finish stay separate. Cancel
  pending work on Stop/close. Close source/reservation before joining storage;
  finish only after source close. Drop closes, never invents Disarm or finish.

## Evidence matrix and review

| Boundary | Tests / nearest invalid case | Non-claim |
| --- | --- | --- |
| Real worker → sole port writer | Blocked actual file sink: intake advances, zero TX before ACK; canceled/faulted/expired/partial-prefix cases stay no-write after release | OS deadlines/high-rate scheduling |
| Actual C → owner → real audit/reopen | Arm/target/Accepted/Terminal/Disarm preserve exact intent, clocks, scope, later raw status and original controller ID | Firmware binding, ECU movement or HIL |
| Audit failure → in-flight results/Disarm | Failure after Accepted retains Terminal and permits only deliberate valid Disarm with explicit audit gap | Actuator stop or disk durability |
| Closure/defaults | Source closes before storage join, unsealed drop, no-TX default observer, invalid attachment/capacity refuses | Native UI or indefinite recording |

One targeted reviewer checks this plan and completed diff for stale authority,
false durability, reserved-capacity/close ordering and duplicated ownership.
Red-first focused contracts, then one final workspace gate. No unchanged
frontend or firmware suites, no serial/analyser access.

## Checkpoint

- [x] Targeted plan review PASS. Red-first regressions caught pre-ACK clock
  reuse permitting an expired write, and clean Stop being mislabeled a fault.
- [x] Twelve owner contracts: actual C → real intake/correlator/audit/reopen;
  blocked storage with ongoing valid intake, cancel/scope/expiry/partial reply,
  post-ACK clock change, uncertain write/no retry, audit fault with retained
  Terminal/explicit Disarm, unowned-result storm, close/drop and attachment
  scope/capacity/freshness near misses.
- [x] Completed-diff review closed one P2: Ready and matching audit could hide
  a changed discovery configuration. Altered actual-C Ready + matching audit
  failed before comparing retained discovery boot/epoch/config/bitrate. Consumed
  one-use permission is distinct from the retained revoke token and historical
  Disarm confirmation. Focused tests and targeted closure PASS.
- [x] Final `cargo xtask check` PASS at implementation `7f3a387`: 591 Rust
  tests, format/lint and 205 Markdown files. Log
  `/tmp/cansim-guarded-v2-owner-final.log`. Later changes only clarify docs and
  strengthen test-only ACK waits; all twelve affected contracts and focused
  clippy pass again. No production change after that full gate.
- Integration: [PR #61](https://github.com/floewald/cansim/pull/61), verified
  head `0d450ea` (implementation `7f3a387` plus focused-tested test strengthening
  and docs). Later receipts are docs-only. Inspect actual Git/merge status;
  if integrated, sync main and move to binding rather than rebuilding this owner.

No hardware/native/firmware or representative-load result. The existing
source-fault stop policy remains unchanged; only audit failure is kept
independent of intake. The conservative idle/complete-packet dispatch gate
may defer control on a continuously busy stream: this finite low-rate tracer
does not establish high-load progress or bounded OS/source/sink deadlines.
Optional trace interval/lifetime composition is not introduced by this owner.

Next after this outcome: explicit matching guarded firmware/adapter binding,
background/native attachment and then separately authorized HIL. The one-shot
component is not the complete native demo or long-running capture milestone.
