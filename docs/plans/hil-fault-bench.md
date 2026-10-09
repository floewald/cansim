# Bounded HIL fault bench — H3 checkpoint

## Current track and return point

Base: `0b63bbb` on `codex/gateway-startup-diagnostics` (pushed, not merged
to main). Specific host rejection reasons and storage round-trip regressions
are complete. The last passive run received 60 Classic CAN frames, one
capability, zero concerns and no retry. See the
[startup diagnostic handoff](gateway-startup-diagnostics.md).

This checkpoint adds **two named opt-in fault scenarios**, not coverage of all
possible faults. Their software and selected HIL acceptance passed on
2026-10-09; see the [run evidence](../../hil/fixtures/fault-bench-2026-10-09.md).
Both boards are restored to normal firmware. Return to
**R2/M2/H2d recording control/health and recorded analysis**, then R2L/M2a
long-running recording. UI layout, generic TX, LIN and servo motion are not
part of this interruption. H3b missing-first-reply cause/raw ingress and H2
mixed-error read-batch evidence loss remain open, not silently superseded.

## Selected pair

| Scenario | Trigger / bounded effect | Expected evidence | Non-claim |
| --- | --- | --- | --- |
| Gateway serial framing defect | Separate fault image: attempt damage of the fourth eligible Classic-observation write after the first successfully written correlated capability, once per boot, retaining its delimiter. Capability refresh never rearms it; capability/control/health packets are never modified. | H1 receive records `PacketFramingInvalid`; next valid gateway sequence records one missing event position, then raw CAN reception resumes. | Not a CAN electrical/CRC fault; not proof of historical startup cause. A failed UART write is not evidence the injection was delivered. |
| ECU status silence | Separate fault image: suppress status intents at fixture ticks 1000 through 1199 (10–12 s of executed ticks after boot). Continue plant ticks, RX and heartbeat; resume without catch-up publication. | Pre/post status device-time/counter gap, heartbeat continues, later valid status resumes. | Not bus/serial loss; no automatic stale-value alarm or measured shaft claim. |

The suppressed window contains 20 scheduled status intents, less than the
8-bit counter wrap period. Scheduler delays mean fixture ticks need not equal
wall time. Host must capture baseline and recovery; missing the boot-relative
window is an incomplete experiment, not a pass.

## Scope and safety

- Small portable C policy used by the actual firmware adapters and host tests;
  no generic fault framework, new CAN command or runtime arbitrary injector.
- Fault profile off by default, separate build directories and explicit
  manifest identity. Reject safe/unverified configurations, H2 TX and servo
  output in fault builds. Normal images remain unchanged.
- No actuator movement, generic transmit path or hot wiring changes.
- Physical flash/injection requires current role/port confirmation, isolated
  bench and actuator power disconnected. One serial owner per port.
- HIL acceptance uses tolerant receive-only H1 intake. Existing H2 envelope
  fault/latch behavior and its known batch-loss gap are not repaired here.
- Record the declared injection/profile separately from actual host observations;
  do not mark a host-inferred concern as a gateway/controller report.

## Acceptance and evidence

| Claim | Smallest evidence / near miss | Still unproven |
| --- | --- | --- |
| Policy is deterministic and default-off. | Portable C repeated-decision tests; disabled images leave bytes/intents unchanged; restored normal HIL baseline. | Scheduling guarantees under arbitrary real load. |
| Exactly one intended gateway observation is damaged. | Portable codec near misses plus HIL framing concern, exact one-position loss and successor recovery. | Arbitrary USB delivery failures or the historical startup cause. |
| Only bounded ECU status publication is suppressed. | Portable 1300-tick core comparison plus HIL counter delta 21, continuing heartbeat and recovery without a gateway sequence gap. | Other durations, electrical capture completeness and live freshness. |
| Fault images cannot silently enable TX/servo or masquerade as normal images. | Configuration compile checks, helper tests, both SDK builds, source-bound manifests and verified flashed image hashes. | Runtime build identity embedded in the recording; physical actuator safety outside the confirmed bench. |
| HIL artifact contains both expected effects. | Real gateway damage/gap/recovery and ECU pause/heartbeat/recovery recordings, offline reopen, original-byte regression and restored passive baseline. See the run evidence. | All possible faults, startup root cause, load, FD and other adapters. |

## Checklist and interruption handoff

- [x] Record current track, return point and explicit non-claims.
- [x] Independent focused plan review.
- [x] Portable failing tests, then finite policy implementation.
- [x] Default-off firmware wiring and isolated build/manifest profile.
- [x] Focused host tests, configuration/helper/static checks and review.
- [x] Commit checkpoint before SDK build (clean-source guard).
- [x] SDK compile each role; record output identities, no flashing by inference.
- [x] Confirm current bench roles and actuator power disconnected.
- [x] Flash and run separate gateway/ECU experiments with baseline/recovery.
- [x] Retain HIL evidence and return both boards to normal profiles.
- [x] Record the return to R2; R2 implementation itself remains open.

Branch: `codex/hil-fault-bench`. Host checks and the final `cargo xtask check`
gate passed before hardware testing. Next action: integrate the accumulated
branch into main only with user approval, then inspect the R2/M2/H2d plan for
the smallest recording-control/health slice. Do not repeat these completed
fault experiments by inference. Servo remains absent; actuator tests are not
authorized by this checkpoint.

## Software evidence

Portable tests failed first at the expected fourth observation (the initial
policy did not inject); after implementation they prove the one-shot,
failed/successful capability gating, refresh/non-observation near misses,
default-off behavior, finite 20-status pause and continued heartbeat/counter/
plant state. Rust tests apply the exact first-COBS-byte mutation and preserve
framing concern, one event-position loss and recovery across whole/one-byte/
seven-byte reads. This is not physical delivery evidence.

Helper tests failed first on the missing fault-build command. Profile-specific
directories/manifests now reject wrong role/profile, absent or altered images.
Compile/static contracts verify actual firmware wiring and H2/servo exclusion.
One review found cached SDK configuration could disagree with the manifest;
component compile definitions now reject both mismatch directions, with
regressions. Focused follow-up closed that finding.

Physical steps and exact acceptance/non-claims are in the
[fault bench procedure](../../hil/docs/fault-bench-verification.md).
The subsequent [HIL run](../../hil/fixtures/fault-bench-2026-10-09.md) flashed
both fault images separately and restored both normal images. Its final
five-second baseline retained 60 CAN frames, one capability and zero concerns.
Earlier startup-ordering and reconnect-framing concerns are preserved; raw
rejected bytes and their causes remain unavailable. Once resumed, inspect
this checklist, branch and manifests rather than regenerating implementation.

## SDK compilation checkpoint — 2026-10-09

The initial role-specific fault builds passed against source
`1079586518a695a8281198f77f30a4d81c8c3fc3` and pinned ESP-IDF
`b774170ff46c393eeb5e495ea37936038d3f4f4f`. Gateway configuration has physical
and fault profiles enabled, H2 TX disabled and UART logging disabled. ECU
configuration has physical and fault profiles enabled; servo exclusion is
compile-checked. The ignored local role was temporarily selected for each
build, then restored exactly to its original gateway configuration.

| Role | App binary SHA-256 |
| --- | --- |
| Gateway | `35eeeceaf85424c89b7977c8244721c5507721f25c80712bec37aacb254dc98d` |
| Motor ECU | `b85a2d3f1ad4ec8b217535020b2b843c8e93028662a57b4be37d1073ddf96788` |

Full app/bootloader/partition/config identities are retained in each ignored
`build-fault-bench/cansim-h1-build-manifest.txt`. These are compile evidence,
not flash or HIL evidence. This documentation checkpoint advances HEAD;
the flash helper intentionally refuses older-revision manifests. The HIL run
rebuilt all four normal/fault images at `cb677cb` before flashing. Future
flashes require a rebuild at their current clean revision with the correct
local role. The initial sandbox build was blocked by SDK process detection;
the build-only retry outside the sandbox succeeded without serial access.
