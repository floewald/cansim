# Native guarded-v2 connection — first binding

Base `10ae8b5` (PR #70), branch `codex/native-guarded-v2-monitor`.
Software-only deep lane. Connect the actual desktop entry to the existing
audited guarded background owner; do not create another reader or permission
engine. No serial open, reset, flash, CAN transmission or servo action is
authorized during implementation/testing.

## Bounded acceptance

- Explicit endpoint and `session-v2-guarded` profile, isolated-bench and
  servo-disconnected confirmations. Fixed adapter 1/channel 0, Classic 500000.
  No discovery/open fallback, automatic Arm/target, or browser physical access.
- Bind current recording-directory settings once. Create a private unique
  attempt directory and check writable storage before opening the source;
  create the required scoped audit after matching Ready, before attachment.
  Keep failed setup's original receipt available, not a fabricated connection.
- Use the same app-instance reservation registry as legacy H1/H2/recording.
  Starting/busy/closed attempts have explicit process tokens; stale requests
  cannot touch a replacement. At most eight retained attempts. No lock across
  serial/storage work or worker join. Passive status never advances intake.
- Expose bounded source/control diagnostics and original CAN observations in
  the actual Operate view. Connect starts capture, not transmit permission.
  Capture Stop, resource close/join, and audit finalization are separate explicit
  actions. Closed/failed status cannot imply current authority or motor stop.
- This first binding has **no command submission UI/API** and no optional full
  trace attachment. Those consume the same owner in the next slice. Do not call
  this complete live-chart/recording/servo support or indefinite capture.

## Evidence / review

| Boundary | Evidence / nearest invalid case | Non-claim |
| --- | --- | --- |
| Native setup → real owner/storage | Actual C replies through the real guarded transport, real audit/reopen, matching Ready; wrong profile/preflight/storage or occupied shared registry never opens | Hardware identity, reset behavior, native interaction |
| Passive status / lifecycle → sole owner | Intake without UI polling, stale tokens, double start/close, source fault, source join before release and audit finish; no automatic command or Stop | Actuator stop, OS deadlines, sustained load |
| Native DTO → actual React view | Real serialized Rust snapshot consumed by browserless component tests, explicit actions, bounded replacement and polling failures | Native rendering, chart integration, optional recording |

One targeted read-only adversarial review checks ownership, stale action and
failure/lifetime claims; stop at pass or actionable findings. Focused red-first
tests, final Rust gate + desktop suite + reference frontend gate + docs/diff.

## Progress

- [x] Contracts and native setup/lifecycle.
- [x] Actual Operate component and DTO composition.
- [x] Review and final evidence.

Integration receipt: [PR #71](https://github.com/floewald/cansim/pull/71), tested
implementation `42946f3`; subsequent receipt changes docs-only. Inspect the
actual PR/Git state; when merged, synchronize main and continue the next binding,
not another monitor/owner implementation. Integration grants no physical action.

Five native offline contracts pass: invalid profile/shared-owner refusal before
opener, real guarded serial + actual C replies + audited owner + file reopen,
storage/source failure, complete failed-handshake receipt, blocked source join
with responsive passive status and lease retained. Clean Stop confirmation is
asserted independently of resource join; the scripted peer uses the RX-only
Stop horizon for its one received frame, not the later full-TX-cycle horizon.
No test invokes a real serial opener. The production factory alone uses the
explicit guarded transport, with no fallback or command call.

One targeted plan/diff review closed P2 receipt loss: keep the whole source
receipt when returned, otherwise label a prefix. Disabling retention makes the
failed-handshake test fail; restored checks pass. Reviewer closure PASS. Shared
Rust-serialized DTO equality feeds the actual frontend contract; only its random
test destination is normalized. Frontend regressions cover duplicate Connect,
late poll after close, foreign attempt response, polling failure with retained
Close resources, unmount and preview refusal. Reference Node 24.21.0/npm 11.19.0
lockfile install, build and complete aggregate pass. Final `cargo xtask check`
passes (216 Markdown files); full desktop suite 47/47, desktop all-target
Clippy, format and diff checks pass. Logs are `/tmp/cansim-native-v2-*-final.log`
and `/tmp/cansim-native-v2-frontend.log`. No native-window interaction, Windows/
Linux runtime, representative-load, flash, physical-CAN or servo acceptance is
claimed. Integration receipt follows; native visual/physical feedback remains.

Next: guarded commands/optional full trace on this owner, then a freshly
authorized native HIL attempt. Servo wiring/power remains its own preflight.
