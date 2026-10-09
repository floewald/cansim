# H2 guarded target loop — 2026-10-02

## Setup and method

The operator confirmed the servo was disconnected. The isolated gateway was
`/dev/cu.usbserial-0001`, motor ECU `/dev/cu.usbserial-6`, adapter 1 / channel 0,
Classic CAN 500000 bit/s. Gateway firmware source was `6abd4bd`; the host
checkout was `3039b65`. Boot ID was `2100384423`, configuration epoch 1.

A temporary bounded Rust runner used the existing `PhysicalMotorH2Session`
and H2 serial adapter: capability → Arm → one target 500 → wait for ECU
position → Disarm. It used the same application command methods as the desktop,
retained the application audit, and offered no generic frame composition or
automatic target retry. No native-window interaction or servo output occurred.

## Observed evidence

| Fact | Gateway stream sequence | Device time (µs) | Result |
| --- | --- | --- | --- |
| Arm grant | 47588 | 3975107696 | Grant issued, expires at 4005107696 |
| Target accepted | 47589 | 3975120680 | TX ID 1 |
| Controller terminal | 47590 | 3975130160 | TX ID 1, ControllerReportedSuccess |
| Later ECU status | Retained physical-history row 63 | Not copied | Actual 500, target 500 |
| Confirmed Disarm | 47651 | 3980081695 | Authority disarmed |

Application request correlations were Arm 1, target 2, Disarm 3. Received
position progressed through 14, 24, 34 … 494, 500 while the target echo stayed
500. The run completed in approximately 4.99 seconds.

Final application summary:

- Control state: `Disarmed`.
- Capability: Classic CAN, 500000 bit/s, no CAN FD.
- Current/latest fixture status: actual 500, target 500, raw-history row 63.
- ECU evidence: `ControllerSuccessWithLaterStatus`, TX ID 1.
- Diagnostic concerns: empty; history retention not exhausted.
- Four audit facts: grant, accepted, controller terminal, disarmed.

## Verdict and next checkpoint

**Passed:** the guarded application/USB/CAN/ECU command-and-observation loop,
including gateway-confirmed Disarm. Controller completion and later status
remain separate facts; the status protocol has no command-specific ACK.

This is a manual evidence summary, not a complete durable trace. Position is
the ECU's simulated plant, not a measured motor or servo angle. Native UI
interaction, deliberate fault recovery, live recording, and servo PWM/motion
remain separate checks. Next run the same workflow through the updated UI.
