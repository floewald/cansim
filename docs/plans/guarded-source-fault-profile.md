# Controlled source-fault diagnostic profile

Base synchronized `917a2fc262ef5827110aeb5b475f9f68e00d7178`; branch
`codex/guarded-source-fault-profile`. Continue from the completed
[healthy deployment](../../hil/fixtures/guarded-discovery-repair-2026-10-18.md),
not another unchanged receive run. Immediate scope is software preparation only.

## Outcome and bounds

Prepare a separate `session-v2-source-fault` gateway image/manifest. After
successful normal UART/TWAI startup, inject exactly one software Source failure
through the existing platform failure handler before any UART request is read.
This is deliberately injected state, not an electrically generated CAN error
or proof of the earlier live trigger. Normal images contain no enabled injection
and there is no host-accessible fault/reset command or new wire operation.

Use existing guarded diagnostic parser/slot and real codec; do not copy a second
runtime. The failure remains latched; Discover reports Failed/epoch0 and cannot
enable Start/Ready/control. Both physical enqueue entrypoints in the test image
must also refuse unconditionally. Normal-mode controller ACK may still occur;
do not describe the test image as electrically passive or motor-stop proof.

Separate profile defaults, explicit build expectation/configuration guard,
gateway-only role, build directory and source-bound manifest prevent mixing with
normal guarded/RX/v1/fault images. Tools build and flash stay separate. Existing
generic verified-manifest machinery is reused, never bypassed. No SDK console
logs, actuator support, ECU firmware edits, delayed injector, new runtime mode
switch or universal fault framework.

## Acceptance / evidence matrix

| Claim | Smallest evidence | Near miss / non-claim |
| --- | --- | --- |
| Injection precedes UART | Real ESP start/step test builds with the selected macro, asserts Source/Failed before requests, then actual Failed report | Normal build stays Idle and healthy discovery still works; SDK is faked, not physical |
| Failure cannot grant scope/control | Repeated Discover/Start, frozen epoch/sequence and direct enqueue refusals; no controller calls | No actuator-stop or historical-cause guarantee |
| Image identity is explicit | Actual guard compiled with positive/negative macros, defaults/static checks, stubbed manifest identity/mutation tests | Build/configuration identity is not authenticated live discovery |
| Provider/consumer agree | Existing C Failed bytes and real Rust replay/composition, unchanged grammar | No new wire payload or false readiness |
| One bounded on-device procedure is ready | Document exact expected-failure check, raw evidence and normal restoration | Physical execution remains separately authorized and pending |

TDD: add actual platform/profile tests and capture RED before enabling injection.
Then focused C/platform/profile/helper tests, existing Rust composition, one
targeted read-only review, final relevant workspace gate and docs/diff checks.
Avoid repeatedly running unchanged Rust/frontend suites between checkpoints.
One compile-time branch/call at startup, no new queue/timer/heap allocation;
existing per-step UART and diagnostic slot bounds stay unchanged.

## Later physical procedure — not authorized by this plan

After software integration, build source-bound test and normal guarded images
from the selected clean revision; preserve both manifests separately. Freshly
confirm gateway/ECU roles/ports, isolated500k/sharedGND/termination, all actuators
disconnected and ownership. Obtain one approval for the complete named procedure:
test-image gateway flash, one bounded RX-only discovery recording, normal-image
restoration and one bounded healthy receive/reopen baseline. ECU stays untouched.

Expected fault check: correlated DiscoveryReport/Failed, epoch0, host explicit
`gateway reports Failed`, no Start/Ready/TX, retained original bytes, no omissions
or hidden retry. RX verifier exit1 is expected only with that positive failure
evidence, not silence/timeout or a generic error. Preserve recordings/sidecars.
Do not issue Arm, loosen wires or send application CAN to manufacture a fault.
Any unexpected behavior stops the procedure; no retry/reset-until-green or
unapproved restoration after an unexplained fault. Report restoration uncertainty.

Successful injection checks the real ESP/UART/host fault-visibility path only;
the real alert-generation path, electrical margins and original cause stay open.
Keep scope small enough to return to native UI/recording work after this gate.

## Software checkpoint

Initial TDD RED: actual platform start remained Idle instead of Source/Failed;
actual profile guard accepted injected config without its expected build macro.
After repair, the focused checks are GREEN. `h1ctl host-test` PASS: 23 CTest
entries plus stubbed helper/manifest and firmware static/default checks. Existing
Rust adapter/owner Failed-report composition/replay 2/2 PASS. Documentation
validation checks 227 files; diff check PASS. Final `cargo xtask check` PASS:
630 Rust tests, format/lint and 227 Markdown files, log
`/tmp/cansim-source-fault-final-gate.log`. No Rust/frontend behavior changed.

One targeted read-only plan/diff review PASS, no actionable findings; reviewer
independently verified five platform/profile/fixture entries and manifest guards.
Tests use real startup and both exported enqueue callbacks under the test macro.
The component-wide expected-profile macro controls both production units;
app_main's existing profile guard checks matching actual Kconfig/role/settings.

Both source-bound checkpoint builds below pass. Next integrate completed
software and regenerate/inspect manifests against the merged revision. No physical
open/reset/flash or test-image deployment has occurred. Keep current normal
gateway image in place until one named fault/restoration procedure is approved.

Clean checkpoint `4fa1a77` builds both `session-v2-source-fault` and normal
`session-v2-guarded` with pinned SDK; manifest verification PASS for both against
that exact source/config/SDK and all image hashes. Generated source-fault config
enables injection, ordinary guarded config disables it. The expected macro is
present in the 20 test-image component compilation commands, absent normally.
The test main library has no `twai_transmit` reference, while the normal main
library retains it. Console/boot/default logs remain disabled. This is compile/
configuration evidence, not a new physical run. Logs:
`/tmp/cansim-source-fault-esp-build.log`,
`/tmp/cansim-source-fault-normal-build.log`,
`/tmp/cansim-source-fault-manifests-check.log`.

Delivery: [PR #81](https://github.com/floewald/cansim/pull/81), code checkpoint
`4fa1a77`, verified receipt `d6f1a30`, base `917a2fc`. Only documentation follows
the code/build/gate evidence. Integration uses the standing verified-slice
policy; inspect actual Git/PR state and both manifest revisions on resumption.
Merge/build is not permission to run the fault image on hardware.

## Physical checkpoint — expected report missing

PR #81 merged at `74a60ab`; both profiles were rebuilt/reverified on that clean
revision. After one fresh approval for the complete named procedure, the
[single fault-image run](../../hil/fixtures/source-fault-hil-2026-10-18.md)
flashed successfully but received no UART reply to three locally accepted
Discover requests. Host deadline failure is not the required positive Failed
report. Recording/reopen retained the three requests and failed source summary;
this proves retention, not diagnostic acceptance or cause.

Stopped per procedure. Test image remains installed; normal restoration and
healthy baseline are pending the requested user direction. Ports released;
ECU/analyser unchanged, no Arm/motor commands. Do not repeat the run, claim
fault-path HIL acceptance or treat earlier healthy evidence as restoration.
