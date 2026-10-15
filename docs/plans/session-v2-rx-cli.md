# Session-v2 receive CLI tracer

Base synchronized main `62dd711`; branch `codex/session-v2-rx-cli`.
Visible outcome: one finite receive-only CLI follows Discover → Start → Ready
→ frame receipts → Stop/Stopped. Hardware-free mode uses actual portable-C
input/output bytes; hardware mode selects an explicit v2 gateway only.
Prepare an opt-in RX-only ESP binding without changing v1 defaults. Flash and
HIL require fresh operator approval/preflight; connected alone is not permission.

## Scope and checks

- An application-owned finite CLI coordinator owns one byte port and existing
  connection reservation. Validate before opening, close before releasing the
  lease. No second reader, UI poll dependency, Arm or CAN command API. This is
  the RX vertical subset of V2.3/V2.5, not the guarded background-owner migration.
- Correlated Discover ID1, Start ID99 with fresh nonzero host nonce, Stop ID100.
  Complete each consumed read batch before sending a new Start, so a Ready
  already in that batch cannot seed a not-yet-dispatched request. Use existing
  v2 framing/admission, not v1 coercion or automatic fallback.
- At most two exact Discover/Start retries at supplied-clock 500-ms boundaries;
  timeout at 1500 ms from first dispatch. Stop has no retry and a 2-second wait.
  Partial/failed write or flush, clock regression, current admission fault,
  ineligible report or retention exhaustion latches failure; no retry-to-green.
- Retain bounded original read bytes/times, attempted writes/outcomes, bootstrap
  packets/errors and typed admission separately. At most 8192 records / 256 KiB
  original bytes by default, explicit omissions and first failure, no eviction.
  Exhaustion blocks further admission/I/O; never a clean empty result. Trailing
  partial ingress remains in original read evidence, not an invented packet.
- Serial adapter bounds one read to 256 bytes with 50-ms read timeout. Full
  write/flush success is local only; no total OS write deadline is promised.
  Reuse bounded original-I/O diagnostics exported create-new after port close.
  These diagnostic files are not canonical recordings, crash durability or v1
  CAN facts; v2 recording/schema work remains gated separately.
- A separate opt-in receive firmware profile uses the actual C RX runtime and
  normal-mode observation controller (ACK only, zero application TX queue).
  No console logs on binary UART; v1/H2/fault profiles cannot mix with v2 RX.
  Build manifests must identify the selected mode and source/images. Do not
  reflash either board merely because software tests pass.

| Boundary / claim | Smallest evidence / near miss | Still unproven |
| --- | --- | --- |
| Real C input/output ↔ owner | Actual request bytes, report/Ready/frame/Stopped through fragmented reads; wrong/early reply, lost Ready, gap and post-fault valid tail. | Physical timing, USB/reset effects and deployed startup repair. |
| Clock/write/retention ↔ lifecycle | Exact retry/deadline limits, failed write/flush no retries, bounded bootstrap exhaustion, no clean Stop after fault; reservation held until close. | Hard OS write deadline, native UI or long recording. |
| CLI/profile ↔ operator | Demo mode visibly synthetic; guarded arguments before open; opt-in firmware refuses mixed profiles; source-bound image build. | Flash/HIL until approved and measured; no servo/guarded TX proof. |

TDD focused loops; one bounded reviewer for premature Ready/admission,
retry/uncertain-write and resource-release boundaries. Final relevant local
gate once; no UI redesign or unrelated cleanup. Preserve unrelated dirty docs.

## Checkpoint

At the implemented software checkpoint, no hardware action had run. The fixture demo
uses seven-byte reads through the real application owner and validates every
host request against actual portable-C output. Final `cargo xtask check` passes
(format/lint/tests and 179 Markdown files), as does `git diff --check`. Do not
treat this checkpoint as a flashed or HIL-verified image.

- Application owner: seven focused tests pass, including complete/partial early
  Ready, exact retries, lost replies, clock-after-read failure, retention and
  close-before-lease-release. Partial early Ready is tested at every byte cut.
- Serial adapter: two tests pass for control-only writes, partial/flush errors,
  bounded reads and timeout versus EOF/disconnect. CLI: two argument/demo tests
  pass. `--demo` completes one admitted frame and confirmed Stop without I/O.
- Portable C: all 19 default checks pass, including unchanged old vectors,
  actual RX writer, new bidirectional fixture and eight profile compile cases.
  Fourteen selected v2 checks also pass in Release. A whole-directory Release
  build is not claimed: the pre-existing legacy assert-only test target fails
  unused-variable checks with NDEBUG. No unrelated legacy-test rewrite here.
- Tooling: `h1ctl-contract.sh`, firmware static guards and shell syntax pass.
  Fake manifest tests reject wrong profiles/roles, image mutation and missing
  preflight/verified build; no esptool or device is invoked by those fixtures.
- Pinned ESP-IDF v5.5.5 compile-only build passes for `session-v2-rx`, including
  generated console-disabled/physical/RX settings. Local compile log:
  `/tmp/cansim-v2-rx-sdk-build.log`. It was built from
  dirty development source, not stamped as a source-bound flash candidate.
- One named reviewer (`v2_rx_cli_review`) found a P2: a Ready begun before
  dispatch could finish later and establish scope. Regression reproduced red;
  delimiter-provenance repair and the same review's focused closure pass.
  The reusable rule is in the harness lessons, not a new mandatory review tier.

After verified software integration, obtain approval for a
gateway-only source-bound flash and one five-second receive attempt using the
[procedure](../../hil/docs/session-v2-rx-cli.md). Preserve unrelated dirty docs;
the flash tooling's clean-source guard remains enabled. ECU stays unchanged.
One approved gateway flash and five-second receive attempt now have
[HIL evidence](../../hil/fixtures/session-v2-rx-2026-10-15.md): 60 frames,
sequence0..59 and clean Stopped60 without current fault or omissions. Gateway
remains on RX-v2; old desktop incompatible, ECU unchanged, serial released.
The separately approved same-boot follow-up also passes: boot unchanged,
epoch 1 → 2, Ready floor 60, frame sequences 60–119, clean Stopped next 120,
no fault/omissions or diagnostic truncation. It proves a new host after a
clean Stop, not active takeover, fault recovery or full V2.6. The
clean build required the existing ignored baseline SDK defaults; their exact
values/hashes and the packaging gap are recorded, not silently fixed in source.

Canonical recording, guarded TX/background/native migration, high-rate loading,
USB/reset timing, original malformed-byte cause and deployed startup repair
remain unproven beyond that measured attempt. Do not mark the whole V2.3/V2.5
milestone done. Next software slice can address baseline-defaults packaging,
then v2 recording/lifecycle storage. Further hardware actions need separate
authorization; do not repeat these completed attempts.
