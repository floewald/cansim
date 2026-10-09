# H2b optional servo demonstration

## Outcome and order

After the H2 command/status loop is verified, use the same fixed CAN target
to drive the SM-S2309S servo on the motor-ECU board. Keep the virtual motor
available and leave servo output disabled in ordinary builds.

Software preparation can proceed while H2 is being checked. Physical servo
output requires the confirmed connector pinout, an external regulated supply,
and an explicitly selected motor-ECU GPIO, as described in the
[servo preflight](../../hil/docs/servo-actuator-preflight.md).

## Working checklist

- [x] S1 portable target-to-pulse mapping and deterministic host tests.
- [x] S2 optional ESP-IDF PWM output, disabled by default, with explicit local
  wiring/power configuration. No automatic movement at boot.
- [x] S3 software-only SDK compile and focused review of the optional
  motor-ECU output; retain the normal simulated ECU and unchanged CAN bytes.
  This is not a verified bench image or permission to flash.
- [ ] S4 HIL verified: neutral first, then reduced-range targets sent through
  the normal H2 Arm → target → controller result → status → Disarm workflow.
  Record visual movement separately from the simulated reported position.

## S1 acceptance evidence

Implemented in `h1-portable-cores` without a PWM/GPIO dependency. Run
`hil/firmware/tools/h1ctl host-test` from the repository root. This checks the
pure mapping and the existing motor/protocol contracts; it does not drive hardware.

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Target 0, 500, 1000 maps to 900, 1500, 2100 µs at 50 Hz. | Portable C host test of the mapping. | Values above 1000 clamp at 2100 µs; output remains bounded. | Actual PWM electrical waveform. |
| Mapping preserves ordered targets within the range. | Host test over all 1001 valid targets. | Adjacent targets do not reverse pulse width. | Servo angle and mechanical travel. |
| Servo preparation does not change CAN acceptance or motor simulation. | Existing portable motor codec/plant tests still pass. | Malformed CAN commands remain rejected. | A real servo moving from a CAN command. |

## S2 implementation contract

This slice adds one optional ESP-IDF LEDC output on the motor ECU. Ordinary
builds leave it disabled. The ignored local board configuration must explicitly
declare servo enablement, a free supported GPIO, and verified supply/connector
wiring before a physical build can enable it. No local bench configuration is
changed during software preparation.

The output begins with no pulse. The first accepted command that activates the
servo must be neutral target 500. Initial physical targets are restricted to
400–600 (1380–1620 µs); an out-of-range actuator target is reported locally and
does not change the current pulse. The existing CAN fixture still accepts its
own valid 0–1000 targets and reports its simulated plant, so its status cannot
be used as proof that servo output accepted a target.

An accepted disabled motor command removes pulses and requires neutral again.
Bus-off or a PWM-driver failure attempts to remove pulses and latches servo
output off until MCU reset. Removing pulses does not cut servo supply or prove
zero torque. Gateway Disarm is a gateway-local authority operation; it does
not send this ECU stop command.

| Acceptance claim | Focused evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Default-off builds cannot activate servo output. | Configuration/policy tests and firmware compilation. | Missing enablement, wrong role, unverified wiring/power or unsuitable GPIO is refused. | Actual connector wiring and supply. |
| No boot pulse; neutral precedes reduced-range movement. | Fake PWM call history through real adapter; portable command-state tests. | First target 400, malformed CAN or unrelated identifier cannot start output. | Measured PWM waveform and shaft movement. |
| Stop/fault behavior is visible and does not silently resume. | Disabled command, explicit fault-latch and injected PWM-driver-error tests; reviewed bus-off integration. | Valid target after a latched failure produces no new pulse. | Real bus-off delivery, electrical stopping behavior and holding torque. |
| CAN semantics and simulation remain independent of the optional output. | Existing codec/plant tests plus accepted/rejected servo command scenarios. | An actuator-range rejection must not be claimed as a CAN-controller rejection. | Native UI presentation of separate actuator facts. |

Verification: `hil/firmware/tools/h1ctl host-test`, compile the motor-ECU wrapper
against pinned ESP-IDF using an isolated **synthetic compile-only** configuration,
then one focused adversarial review. Synthetic compile inputs are never a
verified physical preflight or a flashable bench manifest. Do not run a physical
flash to establish this software-only checkpoint.

## S2/S3 acceptance evidence — 2026-10-03

- `hil/firmware/tools/h1ctl host-test`: passed all three CTest groups (portable
  cores, production servo adapter with fake LEDC, and configuration compiler
  contract), plus the existing firmware-contract and tooling checks.
- Pinned ESP-IDF v5.5.5: complete motor-ECU compilation passed with a synthetic
  servo-enabled configuration and again with servo configuration omitted.
  These isolated temporary builds never used the operator's local settings.
- Focused independent adversarial review: no actionable findings. Reviewed
  SDK stop/restart semantics and error propagation; no hardware fault injected.
- `cargo xtask docs`: passed all 93 Markdown files.

No flashing, serial access or CAN transmission was performed for this slice.
The operator's local board configuration remains unchanged and servo-disabled.
Next: complete the supply/connector/GPIO preflight, then create a real verified
ECU image and perform S4. Native-window H2 operation is also still a separate
walkthrough; the earlier HIL evidence proved the shared application path.

Checkpoint branch: `codex/servo-output-preparation`. To resume software
verification, run `hil/firmware/tools/h1ctl host-test`. Do not repeat the
implementation or flash the temporary compile artifacts. The next hardware
action is the preflight, not an automatic build/flash.

## Evidence limits

The three-wire servo supplies no measured-position data. The existing motor
status remains the simulated/inferred fixture position. Controller completion,
received ECU status, commanded pulse width, and visual shaft movement are
different observations. Disarming the gateway removes permission for another
CAN target; it does not remove servo power or undo an accepted target.
