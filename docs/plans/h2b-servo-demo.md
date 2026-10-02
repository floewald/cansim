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
- [ ] S2 optional ESP-IDF PWM output, disabled by default, with explicit local
  wiring/power configuration. No automatic movement at boot.
- [ ] S3 build and review the optional motor-ECU image; retain the normal
  simulated ECU and its unchanged CAN bytes.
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

## Evidence limits

The three-wire servo supplies no measured-position data. The existing motor
status remains the simulated/inferred fixture position. Controller completion,
received ECU status, commanded pulse width, and visual shaft movement are
different observations. Disarming the gateway removes permission for another
CAN target; it does not remove servo power or undo an accepted target.
