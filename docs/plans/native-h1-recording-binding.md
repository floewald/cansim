# Native H1 background recording binding

Base: `a1213d369a4bd0a7689d7d8e7d076094c0e52298`.
Branch: `codex/native-h1-recording-binding`.

## Outcome and boundaries

Bind the completed application background owner to the existing receive-only
ESP transport and native command boundary. Software-only acceptance: no serial
device opens, firmware changes, CAN control or actuator actions during delivery.
No frontend redesign/controls, live history subscription, format change,
long-running capture or generic transmission in this slice.

- Explicit port/adapter/channel selection; Start snapshots persisted storage
  settings before source creation. A returned attempt is not capability proof.
- Adapter implements the inward source port using one bounded read per poll.
  Only capability requests may be written: initial request and at most two
  identical retries at 500/1000 ms while no valid capability is observed. No
  parser reset, automatic reopen, Arm or CAN send. Idle/missing replies do not
  fabricate readiness, loss or completion.
- One conservative app-instance gateway lease shared by H1 view, H2 control
  and background recording. This retains the existing single-gateway policy,
  preventing competing readers even through different port spellings. It is
  not OS-wide exclusivity or multi-adapter support. Acquire before opening;
  failed recording retains ownership until explicit Stop/join. Never hold the
  lease mutex while reading, writing or joining.
- Report native lease-held separately from worker-join-pending. Failed attempts
  without a worker (thread creation refusal) still require Stop before
  Forget/Reopen; never erase the sole ownership-release token.
- Native worker commands expose owned tokens, status/list, explicit Stop,
  separate Finalize, terminal metadata Forget and bounded immutable reopen.
  No caller artifact path or raw-event injection. Blocking work stays off the
  window thread; read-only health cannot drive source intake. Drop never seals
  files or silently disarms a gateway.
- Keep fake manual-Advance recording and H2 guarded policy unchanged. Do not
  add a second reader for the eventual chart; that needs a shared read model.

## Evidence matrix

| Claim | Smallest evidence / near miss | Not proved |
| --- | --- | --- |
| H1 source is receive-only and bounded | Scripted bytes, exact capability writes/retry ceiling, idle and missing/wrong capability | OS timeout behavior, electrical CAN |
| Raw evidence survives adapter binding | Ordered capability/frame/fault batches; staged write/read failures | Load, full ingress retention |
| Native gateway ownership is exclusive | Lease tests plus actual H1/H2/recorder acquisition paths; failed source requires Stop | Other processes and persistent hardware identity |
| Background native lifecycle is honest | Real-file scripted-source controller tests: no status polls needed, foreign token, Stop/join, prefix/finalize | Native rendering and ESP acceptance |

TDD focused adapter and native tests first. One targeted adversarial review of
port ownership, source failure and Stop ordering, ending at PASS/findings.
Final gates: `cargo xtask check`, desktop Rust tests/Clippy, Markdown/diff.
Frontend unchanged, so no repeat frontend gate. HIL explicitly pending; the
2026-10-10 CLI baseline does not prove this new binding.

## Checkpoint

- [x] Adapter source and red-first scripted-byte tests.
- [x] Shared native lease and controller/commands with regression tests.
- [x] Review closure, gates and docs.
- [x] Verified commit/PR receipt; integrate exact head under standing approval.

Resume: `cargo test --locked -p cansim-esp32-serial recording_source`.
Next: explicit UI recording controls, then authorized native ESP acceptance.

## Software evidence — 2026-10-10

- Adapter red: nine scripted-byte cases failed behaviorally before the source
  implementation; final focused adapter checks pass 10/10. Actual adapter plus
  application-owner integration persists capability/two frames without UI
  polling and gates stream Drop to prove Stop waits for closure.
- Native red: three controller checks failed before binding; two lease checks
  failed before ownership implementation. Final native suite passes 39/39,
  including six H1 controller and two shared-lease scenarios. Returned facts
  preserve raw order; first-page reopen is explicitly limited to 16. Close-gated
  Stop/Drop, failed source, foreign/old token and storage refusal are exercised.
- One targeted adversarial review found P2: Forget could orphan a retained native
  lease after thread creation refusal. Added red-first Failed/no-worker state
  regression, guards for Forget/Reopen, explicit Stop release and separate
  `gatewayLeaseHeld` health. Same-review closure: PASS. Actual OS thread creation
  refusal is not injected; the exact resulting ownership state is modeled.
- `cargo xtask check`: PASS (format, core Clippy/tests, 136 Markdown checks).
  `cargo test --locked -p cansim-desktop --offline`: 39 PASS.
  `cargo clippy --locked -p cansim-desktop --all-targets --offline -- -D warnings`:
  PASS. `git diff --check`: PASS. Frontend unchanged/not rerun.
- No connected ESP opened/reset/flashed/armed or commanded. No native-window,
  physical intake, Windows/Linux runtime, representative throughput, arbitrary
  adapter, long soak or universal power-loss claim. Existing 4096-fact bound
  remains; failure diagnostics are process-local. The 2026-10-10 CLI baseline
  remains evidence for that older CLI path only.

Tested code: `6c417010a95d625a824fa20bd233be0c402ad9fe`.
[PR #8](https://github.com/floewald/cansim/pull/8) carries this outcome.
Only documentation receipts follow that code; validate Markdown/diff and verify
no product change before merging exact head. Synchronize main and compare the
resulting tree before frontend work. No branch deletion or hardware action.
