# Recording load probe — before demo acceptance

Base `ace4ef39bf31746de6ac24bab9d837f0824f2710`, branch
`codex/recording-load-probe`. Software-only continuation of the approved
recording foundation; no UI, firmware, physical port, control or HIL actions.

## Outcome and bounded choice

Add a runnable headless load probe through the actual RX owner → bounded
worker → growing files → page reader. The existing correctness peer throttles
itself to storage; that cannot expose throughput/overflow behavior. Reuse its
real C startup and codec-derived CAN evidence, adding explicitly unpaced bounded
bursts. Keep the original correctness demo unchanged. This is synthetic gateway
intake, not the product virtual network, a CAN wire model or a target CAN rate.

Measure source/recording counts separately, elapsed receive/finish/reopen time,
sampled display/backlog high-water marks and exact prefix/summary agreement.
Make frame/burst/queue/delayed-append controls bounded and refuse existing output.
Allow a disk-independent minimum arrival interval (0..1000ms), without catch-up;
this selects a useful named host workload rather than inferring a physical rate.
The probe owns explicit fixed trace/run byte budgets; it does not modify Settings.
Delayed disk append must be reportable as optional recording failure while
healthy source intake/Stop continue. Never retry storage or claim missing CAN
frames from a recording gap. Retain artifact on failure for inspection.

Run sustained single-frame and bounded-burst cases, then a deliberately slow
writer. Record measurements/environment, not machine-dependent CI rate thresholds.
Measure first/middle/tail sequential page scans without changing verification.
An index is still open: skipping unverified earlier records cannot preserve the
current whole-prefix integrity claim. Use these results to size the next step,
not invent a new trusted-cache/container contract inside a demo checkpoint.

## Evidence

| Claim / boundary | Test / near miss | Still unproven |
| --- | --- | --- |
| Independent bounded peer → real owner | Valid C startup, sequenced synthetic CAN bursts despite an unavailable/failed recorder; old storage-paced constructor unchanged | Physical CAN rate, native guarded loop or ESP readiness |
| Actual owner/worker/store → report | Successful run: exact received frames, compact source receipt, bounded display, acknowledged = reopened records and actual source summary | RSS, arbitrary payload/profile and long elapsed duration |
| Failed optional recording cannot invent source failure | Delayed-append load run reports truthful prefix/failure; existing deterministic blocked-worker tests remain authoritative for overflow ordering | Universal throughput/stop deadlines |
| CLI and read model bounds | Invalid controls reject before creating files; page positions bounded/checked; create-new paths; local measurements have no pass/fail latency target | Indexed-range complexity or hostile filesystem races |

TDD: parser and unpaced peer tests first, then actual small end-to-end probe.
One targeted read-only review owns measurement truth, unpaced input/buffer
bounds, source/storage distinction and unchanged existing demo. Final gate is
format, workspace strict lint, all affected examples/growing-RX contracts and
Markdown/diff checks. No production Rust source/API, dependency, wire format or
native/frontend source changes: the previous main core683/native88 result is
context, not relabelled as a new full-suite run. Whole core/native/frontend
profiles are not selected. This uses the harness's relevant-gate scope rather
than repeating unchanged unrelated tests for an example/test-only probe.

## Review finding and focused evidence

Parser red observed before implementation. Review found a P2 in the probe's
failure reporting: applying `?` to a second close after expected queue failure
discarded the independently healthy source/prefix report. A real delayed-overflow
regression reproduced that error, then passed after joining and reading the
existing passive storage handle while retaining the original finish error.
All3 probe tests now pass; existing4 growing-RX contracts pass unchanged.
The delayed workload is a host experiment; the existing blocked-writer test
remains the deterministic scheduling-barrier proof for overflow ordering.

Completed-diff review PASS after that repair; minimum-interval/burst bounds,
unchanged paced constructor and measurement/source/storage distinctions checked.

## Local release measurements — 2026-10-20

macOS26.6.2/arm64, Rust1.96.1, optimized release example, fixed32KiB linked
traces/64MiB total. No concurrent build/test work during these runs. These are
single-run observations, not statistical benchmarks, physical rates or CI limits.
Logs/artifacts: `target/cansim/load-probe-Ewjie1/` (ignored, local).

| Case: frames/burst/queue/append-ms/interval-ms | Source result / receive+Stop | Saved/reopened prefix | Full-prefix first/middle/tail scans |
| --- | --- | --- | --- |
| 1000/1/256/0/10 | Stopped,1000 frames,10.520s | Finalized2009/2009 records;225520 charged bytes | 5.72/5.61/5.71ms |
| 1000/8/256/0/80 | Stopped,1000 frames,10.037s | Finalized1384/1384 records;208020 bytes | 4.71/4.62/4.64ms |
| 5000/1/256/0/10 | Stopped,5000 frames,52.663s | Finalized10009/10009 records;1123984 bytes | 27.91/27.70/27.69ms |
| 300/32/8/25/0 | Stopped,300 frames,0.158s | Queue failure;1 acknowledged/reopened of412 source records;Incomplete | 0.14/0.06/0.05ms, same tiny prefix |
| 5000/32/256/0/0 | Stopped,5000 frames,2.657s | Queue failure;33 acknowledged/reopened of6728 source records;Incomplete | 1.29/0.89/0.87ms, same tiny prefix |

All source runs report zero source omissions/fault and confirmed Stop; only the
first three prove complete saved source summary/count agreement. Raw record
counts differ with read fragmentation/batching; they are not CAN frame counts.
Display sampled maximum2 throughout. Sampled submitted-minus-acknowledged
maxima8/16/8/9/257 include in-flight work and are not exact queue peaks/RSS.
Finish took33.85/54.65/56.13ms in the complete cases. Failure cases intentionally
exit1 and keep artifacts; this is truthful optional recording exhaustion, not a
source failure. An earlier exploratory pre-repair log is not acceptance evidence.

The current per-entry read-back/sync path cannot be claimed to sustain the
unpaced workload. A future higher-rate target needs a separately agreed batched
durability/acknowledgement policy and measurements, not a larger queue or silent
weaker persistence. The scanner grows with the recording but these small-run
times alone do not justify changing its integrity contract before the demo.

## Batch checkpoint

PRs#96–#102 are integrated; native recording-on/off no longer retains whole
history. This load probe is the next ready software check. A physical demo/soak
needs fresh operator/bench authority. Panels/CAPL-style authoring discussions
and UI remain after the demo, not implicit implementation scope. Incident#86
stays open. Implementation/measurements/review complete. Final relevant gates
PASS at code commit `ed1edda39d87d0f72477f2813b7c07a5ba02739c`, with clean
unchanged worktree and base`ace4ef3`:

- `cargo xtask fmt` and `cargo xtask lint`: workspace strict lint/all targets.
- `cargo test --locked -p cansim-application --example recording-load --example
  growing-rx-recording --test growing_rx_recording_contract --offline`:7 tests
  PASS (3 probe +4 existing contracts; original example builds with0 tests).
- `cargo xtask docs`:259 Markdown files; `git diff --check` clean.
- Final logs `final-tests.log`, `final-lint.log`, `final-docs.log` are in the
  local measurement directory above. Core/native/frontend profiles not selected;
  no new full-suite result is claimed. Following receipt edits are docs-only.

[PR#103](https://github.com/floewald/cansim/pull/103) carries this software
checkpoint; verify integration/main sync before new work.
Next actual acceptance gate is an operator-assisted bounded
record/reopen demo on the selected bench, not more UI or a speculative format.
Index/trust design, larger-load batching and real elapsed-time soak remain open;
they must not be mistaken for prerequisites already verified by this tool.
