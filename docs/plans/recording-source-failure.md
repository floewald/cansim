# Finite recording source-failure checkpoint

Base: `ed79fd1`; branch: `codex/recording-source-failure`.
First bounded prerequisite for native live recording intake, not its completed
background worker or UI integration.

## Outcome and contract

Recording health already distinguishes writer rejection/uncertainty and foreign
source admission. Add application-owned Open/Handshake/Read source failures so
a live owner can close an interrupted attempt honestly instead of leaving it
Capturing or accidentally calling normal finalization.

- `fail_source(reason)` is legal only while Capturing. It marks application
  health Failed without appending a fabricated CAN/loss fact, changing writer
  acknowledgements or performing filesystem/hardware I/O.
- Already failed, Stopped and Finalized attempts refuse the call and retain the
  first failure/receipt. Failed attempts refuse Record/Stop/Finish and keep the
  verified unclean prefix. A new attempt is explicit, never an automatic retry.
- The workspace forwards this action by an owned attempt handle. Source handle
  shutdown remains the outer owner's responsibility: close/join intake before
  treating an old worker as replaced or exposing a fresh live Start.
- Existing passive CLI errors at open, capability write/retry and read use the
  same application failure. Preserve the original detailed transport error and
  recovery path; don't relabel storage failures as source failures.
- Health is process-local. No new recording format, durable failure export,
  invented source completeness, UI redesign, background capture, serial
  ownership changes, firmware or hardware actions.

## Evidence matrix

| Claim | Focused evidence | Near miss | Unproven |
| --- | --- | --- | --- |
| Source failure cannot finalize | Real-file capture tests before/after a fact; no manifest, exact recovered prefix | Existing source-loss fact can still finalize | Physical disconnect/durability |
| First cause and closed receipt remain stable | Writer refusal/foreign source and repeated failure/cleanup tests | Stopped/Finalized calls refuse without change | Worker panic/process kill |
| Only owned attempts change | Workspace failed-reopen/new-attempt test | Foreign handle leaves owner unchanged | Native serial ownership |
| Passive error mapping remains specific | CLI synthetic source-result tests for open/handshake/read plus healthy capture completion | Storage error retains writer cause | Whole transport loop, real serial timing/handshake |

One targeted adversarial review: false finalization or overwritten uncertainty.
Focused tests red-first, then one `cargo xtask check` at the feature boundary.
Desktop is unchanged; do not run all frontend/native suites for this checkpoint.

## Checkpoint

- [x] Capture/workspace source-failure boundary and regressions.
- [x] Passive CLI integration and synthetic source-result mapping tests.
- [x] Targeted review closure and final local gate.
- [x] GitHub integration receipt ([PR #6](https://github.com/floewald/cansim/pull/6)).

Resume: `cargo test --locked -p cansim-application --test physical_stream_capture_contract source_failure`.
Next: app-owned background H1 receive/record worker, explicit source ownership,
Stop/join-before-finalize and existing recording-control UI integration. Native
window/HIL acceptance and long-running capture remain separate milestones.

## Verification receipt

- Red-first: capture tests exposed Capturing health and accepted closed-state
  failures; CLI tests exposed missing Failed/first-cause diagnostic context.
- Green: two capture, one workspace and two CLI source-result regressions.
- Targeted independent review: PASS for false finalization/overwritten earlier
  uncertainty. No actionable findings; full transport loop and HIL unproved.
- `cargo xtask check`: PASS (format, Clippy, deterministic core tests and 134
  Markdown link/whitespace checks). `git diff --check`: PASS.
- Frontend/native suites not rerun: no desktop code changed. No port was opened;
  physical disconnect, USB timing, platform runtime and sustained load remain
  unproved. Exact tested code/integration identity follows in the receipt.

Tested code: `4224c11d9b8eab2601e49d961272ab5d2908cef9`, based on
`ed79fd14064bdbdf89b3dfc629467163e473e050`. Only this documentation receipt
follows the tested commit; verify no product diff and rerun Markdown/diff checks.
Merge the verified PR head under the standing policy, then synchronize main and
verify identical trees. No branch deletion or hardware action follows.
