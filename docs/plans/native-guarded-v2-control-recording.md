# Native guarded-v2 recorded command cycle

Base synchronized `9e5905e` (PR #71), branch
`codex/native-guarded-v2-control-recording`. Continue the agreed UI binding,
not generic TX, new firmware, servo or native-window redesign. Software only;
no serial/analyser open or physical command is authorized by this plan.

## Batch and acceptance

1. This slice: explicit one-shot Arm/target/Disarm/cancel controls plus optional
   whole-attempt trace chosen before Connect, using the already-bound audited
   background owner. Then integrate/sync main.
2. Next eligible slice: application-owned motor observation projection and the
   existing shared chart on this exact connection. Then fresh native HIL is a
   human authority/preflight gate; servo and layout design remain deferred.

- Native commands require the exact attempt and opaque displayed selection
  token mapping to the existing worker's current selection. Do not refresh a
  token silently at dispatch. Reject stale/foreign tokens, wrong action/target,
  busy lifecycle, closed source and duplicate requests. Worker still revalidates
  intake, required-audit ACK, scope, expiry and one-use policy.
- Return **intent staged**, not sent/persisted/controller/ECU success. Bounded
  command progress exposes original request IDs and host/device times; correlated
  terminal result, later ECU observations and audit state remain distinct.
  Staging timeout/disconnect is uncertainty, never permission to retry. Preserve
  deliberate protocol-valid Disarm after faults; no hidden cleanup actions.
- Optional full stream is created before source open with matching provenance,
  then attached before any command. It receives the original whole prefix,
  not the display cache. Setup errors retain available original prefix without
  inventing finalization. Required audit remains independent of optional failure.
- Passive recorder health and separate explicit trace admission close / finish.
  Admission close leaves an unfinalized prefix. Finish needs source join and
  the real whole receipt. All blocking work stays outside native/view locks;
  source/reservation close before storage joins, including failed setup.
- UI has deliberate Arm, validated target 0..1000, Apply target, Disarm,
  Cancel pending and recording actions. No action from mount/navigation/polls,
  automatic cycle/retry or generic frame editor. Failed status cannot enable
  new control, but resource release and deliberate safe-policy Disarm remain
  reachable. Preview refuses hardware. Finite bounds unchanged.

## Evidence matrix

| Boundary | Composition / nearest invalid | Unproven |
| --- | --- | --- |
| Displayed selection → native → existing worker | Actual-C full cycle through real guarded transport/audit/trace; stale token, wrong target and closed attempt cause no write | Hardware, authenticated identity, latency/load |
| Source → optional trace / required audit | Independent real-file reopen, exact source receipt despite display eviction; trace close/failure cannot detach audit or fabricate completion | Power loss, indefinite recording, intervals |
| Native DTO → actual component | Shared producer fixture, staged vs controller phases, duplicate/stale/failed status and explicit control handlers | Native-window rendering/interaction or physical CAN |

One targeted read-only adversarial review for stale selection, uncertainty and
storage/lifetime ordering. TDD at changed seams, focused checks per checkpoint,
then one Rust + desktop + reference frontend final gate. No repeated HIL/firmware
suite for unchanged source. Update this checkpoint before changing track.

## Status

- [x] Optional native trace attachment/lifecycle.
- [x] Native selection/command receipts and UI controls.
- [x] Composition regressions/review/final gate.

Eleven focused native contracts PASS, including actual-C full-cycle required
audit/optional trace and exact prefix reopen, stale/foreign/closed tokens,
grammar/target refusal, blocked source join, explicit trace-admission close,
failed audit setup preserving unfinalized prefix and a delayed staging receipt:
timeout followed by a real late grant still prohibits new Arm/target. No fake
reset, retry, Disarm or clean Stop was added to make a test pass.

The same serialized initial DTO and nonempty command DTO feed React tests.
Random path/selection and supplied host-clock values alone are normalized;
original request/controller/device-time/payload facts remain. Component checks
cover action guards, invalid target, duplicates, exact displayed selection,
staged-not-controller wording, uncertainty and independent traffic-record close.

One targeted plan/diff review closed P2: accepted status-query failure must
latch new Arm/target separately from current query availability. The failed
poll → healthy poll regression fails before the repair and passes after it;
same-attempt refresh cannot clear it. Disarm/Close stay available. Review PASS.
Final `cargo xtask check` PASS (217 Markdown files), full desktop 53/53 PASS,
desktop all-target Clippy and format/diff PASS. Reference Node 24.21.0/npm
11.19.0 offline lockfile install, production build and complete frontend
aggregate PASS. Logs `/tmp/cansim-native-control-*-final.log`. Tested code
`bd5c048` in [PR #72](https://github.com/floewald/cansim/pull/72); later receipts
docs-only. Inspect actual integration, sync main, then continue the chart slice.
Hardware, native-window and other-platform runtime, load,
losslessness, indefinite capture and servo acceptance remain unproved.

Next focused command: `cargo test --offline -p cansim-desktop guarded_v2`.
