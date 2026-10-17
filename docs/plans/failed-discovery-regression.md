# Faulted discovery — bounded diagnostic repair

Base synchronized `e6c35810af4b7439bec748d2e6e73edcd7cf9824`, local branch
`codex/failed-discovery-regression`. User requested a regression and explanation
of the architecture/investigation, then authorized the diagnostic repair and
small trace promotion. The initial RED checkpoint below is historical; the
authorized repair section supersedes its test-only scope. No physical run,
fault reset or wire-grammar change is included.

## Initial RED checkpoint: expected behaviour and bounds

The proposed read-only diagnostic boundary must answer a valid Discover with
DiscoveryReport/Failed after a source fault, while preserving the original
failure, boot/configuration/epoch, no grant, no controller enqueue and no
capture restart. Existing grammar already represents Failed at epoch zero.
This is a proposed observability improvement, not current runtime behaviour
or an approved fault-recovery mechanism. Exact reason/transport-failure and
bounded-writer semantics need the follow-on contract decision.

Use the real guarded ESP step, real portable runtime and real C frame codec;
fake only SDK I/O, controller alert and time. No duplicated simulator, raw
physical fixture or second reader. Healthy Idle + the same Discover is the
near miss. Inject BUS_ERROR before a session/Arm and then send Discover;
verify control remains blocked even before checking diagnostic output.

| Boundary | Evidence | Non-claim |
| --- | --- | --- |
| Healthy SDK UART → ESP step → portable runtime → writer | Idle discovery report, unchanged identity and no enqueue | Physical UART delivery |
| Source fault → real step → same valid Discover | Desired Failed report with latch/identity retained; currently red because no response | Live board's actual fault/state/cause |
| Existing guarded lifecycle | Existing focused CTest entries remain green | Implemented diagnostic recovery or HIL acceptance |

## Initial RED checkpoint policy (superseded by authorized repair)

Register the new test normally: no disabled/WILL_FAIL or swallowed assertion.
Run its red result explicitly and separately from existing focused checks.
Do not merge/push this incomplete red checkpoint or call the aggregate green.
No unchanged Rust/frontend/full workspace tests are needed for this test-only
checkpoint. Keep the exact failing assertion/log and next action here.

One targeted read-only review checks the failure is the missing response rather
than test setup, and the target does not equate a report with restored authority.
Next decision is a bounded fault-report path that stays separate from ordinary
capture/evidence output and cannot clear the latch. Only after an agreed repair
turn the regression green and run the affected final gate. Flash/HIL remain
separately authorized.

## Architecture review / investigation scope

Reviewed overview, ADR 0011, session/payload contracts, guarded UART/TWAI
platform step, portable Failed guards and host/native binding. Inward desktop/
application/adapter ownership is intact. The observability coupling is inside
the gateway: source failure stops both capture/control and UART discovery.
The earlier platform tests intentionally cover failed evidence writes, not the
desired post-fault passive report. This is not a full repository architecture
audit or proof of a particular live fault.

See the [paired evidence and source mechanism](../../hil/fixtures/rewired-discovery-analysis-2026-10-18.md):
native deadline → bounded original-I/O capture → repaired analyser visibility
→ exact three requests observed at RX0/no TX0 response → source guard review.
Host/driver acceptance, pin-level bytes, firmware admission and UI projection
remain separate claims.

## Actual red checkpoint

Only test harness/CMake/docs changed; production platform/runtime sources are
unchanged from base. Existing platform helper now exposes a cold Idle setup
without Start/Arm; its original active lifecycle setup reuses that helper.
`h1_failed_discovery_regression` is normally registered in CTest and invokes
the same platform binary with `--failed-discovery-regression`.

Focused build PASS. Focused regression **RED, CTest exit 8**:
`/tmp/cansim-failed-discovery-red.log` shows healthy Idle near miss PASS, then
`expected one Failed (fault must remain latched) report; got 0; UART consumed
0/16 bytes`. The fault/source/identity/no-authority checks preceding that
assertion pass. This proves the injected mechanism, not the historical trigger.

The three existing RX-runtime/guarded-runtime/platform CTest entries still
PASS (3/3), and Markdown/link/diff checks pass. The full CTest set is **not
green** while this normally registered regression fails. Do not weaken/disable
it or replace the desired response assertion with expected silence just to
merge. No full Rust/frontend/firmware/HIL gate or physical action occurred.

Targeted fresh-context read-only review PASS: no actionable findings. Reviewer
independently reproduced the expected RED result and checked the healthy near
miss, retained latch/identity/no-authority assertions and existing focused
executables. Transport/writer-failure semantics remain deferred, not approved.

At that checkpoint, next was to agree bounded fault-report policy before
changing runtime code. A Failed
state report alone does not encode a specific failure reason or establish live
identity/authentication. The local red checkpoint is not ready for integration.

## Authorized repair slice — 2026-10-18

User authorized a small trace fixture, diagnostic-gap repair and verification,
then a missed-coverage analysis/lesson. Continue this same branch/outcome.
No physical open/reset/flash/control action is implied; HIL needs fresh preflight.

The guarded-v2 wrapper will service only Discover after a Source failure, in
one separate fixed diagnostic slot through the existing UART owner/codec.
Non-source failures (especially uncertain writes) remain silent. A diagnostic
short/error write permanently closes that diagnostic slot without replacing
the original fault. No ordinary queue/reply drain, Start/Stop/TX processing,
epoch/sequence/identity change, latch reset or controller retirement is allowed.
Partial pre-fault UART input stays untrusted through its delimiter. This is a
bounded observability repair, not general recovery or a fault-reason wire extension.

Acceptance: original RED becomes green; tests retain pending evidence/controller
uncertainty, reject non-Discover/reentry/malformed requests, bound reply capacity,
and stop after any uncertain write. Actual C-produced diagnostic bytes must make
the real Rust bootstrap fail explicitly without Start/readiness. The tiny original
host diagnostic fixture separately replays the no-reply deadline with the real
serial adapter/owner and fake external I/O/time. Healthy discovery is the near miss.
Final gates: affected C host suite, Rust composition/trace replay, workspace
quality gate, documentation/diff, same targeted review closure. Firmware image
build and HIL/deployed behaviour remain pending, not inferred from host tests.

## Software repair checkpoint

- Initial source-fault regression: RED (0/16 request bytes consumed). After
  guarded-only diagnostic repair: GREEN. Complete C host suite 22/22 PASS,
  including actual-platform producer/fixture consistency and frozen-state,
  invalid/non-Discover, pending-slot, parser-boundary, reentry and zero/short
  writer tests. RX-only and ordinary evidence writers were not relaxed.
- Promoted original host diagnostic matches its recorded SHA-256 exactly.
  [Provenance and limits](../../hil/fixtures/guarded-discovery-silent-2026-10-18.md).
  Large physical waveform/recording remain local, not committed.
- Rust adapter replay/composition 2/2 PASS. The original 35 calls reproduce the
  deadline with exactly three retained Discover writes and no Ready/control.
  Actual C-generated Idle/Failed bytes through real serial/application code
  cover widths 1/7/256: healthy Idle permits only Start, Failed retains the
  report and admits no Start. A separate red/green assertion verifies the
  explicit `gateway reports Failed` diagnostic rather than a generic report error.
- Same targeted reviewer closed the plan/implementation risk PASS, independently
  checking retained work, first-failure enabling, writer uncertainty, producer
  fixture consistency, original fixture hash and Rust/C focused checks.
- Final `cargo xtask check` PASS: 630 Rust tests, formatting/lint and 224
  Markdown files. Log: `/tmp/cansim-failed-discovery-final-gate.log`. Complete
  affected C host suite 22/22 PASS after the final guard changes. Diff check
  PASS. No frontend/native-window, ESP image build, physical timing/load,
  flash or HIL run was performed. Software acceptance is complete; local
  commit only, no push/merge in this turn.

Why missed: source-fault tests expected no ordinary output and healthy discovery
tests never crossed the failed lifecycle boundary. No test asserted passive
visibility after failure or composed that reply with the host. Added a focused
failure-domain check to the existing harness and a [lesson](../engineering/harness-lessons-learned.md#2026-10-a-controlsource-fault-must-not-silently-define-diagnostic-policy),
not a new framework/review tier.

Next physical evidence needs fresh role/port, isolated wiring/termination/GND,
servo-power/ownership confirmation and explicit source-bound gateway-only
build/flash/run authorization. A clean flash resets the old runtime; a healthy
Connect afterwards cannot prove the earlier fault cause or the on-device
source-fault diagnostic path. Keep healthy deployment acceptance, a separately
planned bounded source-fault exercise and historical root-cause diagnosis
distinct. No physical experiment is authorized by this software receipt.

## Integration receipt — 2026-10-18

User authorized continuation after the verified local commit. Code `5632786`
is in [PR #79](https://github.com/floewald/cansim/pull/79), unchanged base
`e6c3581`; only this documentation receipt follows the completed gates/review.
Additional fake-SDK manifest and firmware static contracts PASS; no serial
access. Merge the exact reviewed head under the standing policy, synchronize
main and prepare the guarded gateway build only. Inspect the resulting manifest
against the actual merged source revision; old images are not interchangeable.
Build outputs/logs are ignored and may be inspected on resumption. No flash,
CAN command or new physical fault exercise is authorized by this integration.

## Healthy deployment acceptance

[The single newly approved HIL run](../../hil/fixtures/guarded-discovery-repair-2026-10-18.md)
now verifies the merged guarded image builds/flashes and supports healthy
discovery, five-second RX-only intake (60 frames), clean Stop and independent
521-record finalized reopen. No Arm/motor command or source fault occurred.
The diagnostic fault-path guarantee remains software-verified only; the reset
historical runtime/cause cannot be inferred from this successful healthy run.
