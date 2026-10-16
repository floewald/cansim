# Headless fixed guarded-v2 verification

Base `e702f0c` (PR #65), branch `codex/guarded-v2-headless-bench`.
Prepare an early remote HIL entrypoint before migrating the native screen.
This does not replace native integration or authorize hardware actions.

## Ready contract

One explicit finite cycle uses the existing serial transport, RX/guarded owner,
background worker and real audit/optional trace files. No new authority policy,
generic sender, UI, firmware change or long-running recording. Synthetic mode
uses actual C-produced Discovery and mixed-cycle replies; it is fixture replay,
not a live portable-C or ESP execution. Demo target is fixed to that fixture.

Hardware mode requires an explicit endpoint, matching selected guarded profile,
isolation/servo-disconnected declarations and a deliberately named one-cycle
execution flag. No automatic profile inference or Arm on ordinary Connect.
CLI flags do not substitute for fresh operator permission, wiring/role checks,
selected source-bound firmware and serial ownership. Do not run hardware here.

Preflight create-new output paths before the port factory; create the optional
trace first. The required audit is actually created after Ready supplies its
scope, before any command readiness. Audit collision/write failure means zero
Arm; the source closes before storage destruction. Files are never overwritten.
Use one <=30-second deadline. Explicit execution covers Arm → one target →
controller-success observation → Disarm → capture Stop. Fault/deadline means
no retry, hidden cleanup control or fabricated confirmation. Close resources;
finish audit/optional whole receipt separately after source join. Report source,
audit, trace and controller evidence separately; none proves servo motion.

## Evidence and gate

- Parser refuses missing/mixed/duplicate authority flags, unsupported profile,
  invalid target/deadline/path; default test/demo never opens a real endpoint.
- Actual adapter → owner → real files → reopen: matching intent persistence
  checked at each scripted TX, exact trace/source receipt and closed audit.
- Preflight/collision refuses before port factory; uncertain Arm/deadline sends
  no retry/target/Disarm/Stop and cannot produce clean-success output.
- One targeted review: explicit CLI authority, no hidden retry/recovery and
  source-before-storage cleanup. Plan review PASS before implementation.
- Example/focused adapter tests, adapter all-target Clippy, Markdown/diff gate.
  Reuse unchanged `e702f0c` workspace evidence (615 Rust tests); do not rerun
  unrelated core/frontend/firmware tests for this example/docs-only slice.

## Checkpoint

- [x] Red-first contracts, implementation and software demo.
- [x] Targeted diff review and final scoped gate.
- [x] Integration/main sync; request fresh named HIL action.

After integration, fresh HIL is the next feedback gate for this new deployment;
native setup/control/monitor integration remains open. Panel/CAPL design stays
deferred, and indefinite recording/servo movement remain separate milestones.

Seven example contracts pass, including real transport/owner/audit/stream and
independent reopen, early/late output collision, uncertain Arm and missing
reply without any retry/target/cleanup, expired action deadline and simultaneous
ready/audit-failure refusal. The last two guards failed before repair. Targeted
review closed one P2 readiness-before-fault finding; focused failure-prefix
and final repair checks PASS. Original setup evidence survives late audit
failure as an Incomplete prefix, with no invented terminal summary.

Scoped final evidence at `7700154`: 70 adapter/example tests, adapter all-target Clippy,
format/Markdown/diff checks; logs `/tmp/cansim-guarded-bench-{final,clippy}.log`.
The base workspace gate remains 615 tests at `4181196`/merged `e702f0c`; no core,
native/frontend or firmware source changed here, so those unchanged suites were
not repeated. A standalone `--demo` and independent `--inspect` both exited zero:
`/tmp/cansim-guarded-cli-proof.3sv46C`, 2 synthetic frames, 22 acknowledged source
records, clean Stop, 10 acknowledged audit entries and Finalized trace. This is
fixture replay, not actual ECU status/servo, live firmware or sustained-load proof.
Markdown gate: 212 files; format/diff PASS. Subsequent verification receipts are
docs-only. After merge, rebuild a clean source-bound guarded gateway image for
the new revision; build is not flash/open/control authorization.

PR #66 merged at `57f5535`; main synchronized with reviewed `c3216a7` tree.
The post-batch handoff is docs-only: verify the three merged outcomes and
Markdown/diff, then prepare the source-bound build from final clean main.
At that checkpoint no hardware was authorized or changed; the first physical cycle needed operator
confirmation/approval. Native/UI and long-running recording remain open.

## Physical checkpoint — 2026-10-17

Freshly approved gateway-only flash and exactly one target-725 cycle at clean
`c5c4d27` passed; see the [measured receipt](../../hil/fixtures/session-v2-guarded-2026-10-17.md).
11 audit entries and 90 trace records/5 CAN frames independently reopen
Finalized; controller success precedes received ECU status target 725 and
actual progression 0 → 3 → 13. Confirmed Disarm/clean Stop are not motor-stop
proof. ECU unchanged, no servo/analyser action or retry. Gateway remains
guarded-v2 and incompatible with legacy native H2/v1. Next is native binding,
not another physical cycle or implicit firmware restore.
