# Paired native Connect / UART observation — 2026-10-18

## Scope and authority

User approved starting the logic analyser, replied ready, then performed one
Connect capture in the development Tauri window and confirmed done. Diagnostics
and optional traffic recording were enabled. Existing isolated 500 kbit/s bench
and probe assignment were left unchanged; no servo, new probe, deliberate ESP
reset, firmware build/flash, Arm, target or Disarm action. The agent opened only
the analyser, not either ESP serial endpoint. Native Connect owned its stream.

Repository base `886deb672b6c32d576a5a03b381308e18a0daa4c` (PR #85), branch
`codex/native-handshake-diagnostics`; only docs changed during measurement.
Installed gateway normal guarded image remains the previously recorded e5606f4
build; firmware identity was not newly measured. ECU6 was untouched.

## Tool and channel setup

Known local sigrok-cli / libsigrok `0.6.0-git-0bc24877`, targeted driver
`fx2lafw:conn=0925.3881`. Driver opened bus 1 address 6 / physical usb/1-1.2,
firmware 1.4; no analyser firmware upload needed. No PulseView/sigrok process
was present beforehand. Two Cansim processes existed (packaged bundle and dev);
neither held ESP serial endpoints at the pre-check. No process was killed.

Selected existing D0..D4, 8 MHz, 240,000,000 samples, no trigger:

| Lane | Operator's existing connection |
| --- | --- |
| CH1 / D0 | gateway TX0 / GPIO1 |
| CH2 / D1 | gateway RX0 / GPIO3 |
| CH3 / D2 | gateway D21 / CTX |
| CH4 / D3 | gateway D22 / CRX |
| CH5 / D4 | gateway D25 / GPIO25; normal image has no marker output |

Ground remains the existing shared logic reference. Connections were not
physically re-inspected/reseated during this observation; constant levels do
not independently establish probe contact, voltage margins or internal state.

## Original artifacts

Local ignored directory: `hil/artifacts/native-handshake-paired-ahFNoi/`.
Start 2026-10-18T19:34:17.148Z. `waveform.sr`, `capture.log` and
`capture.stdout` were created by the capture process. Child exit 0, no
45-second supervisor timeout, wall 30.111 s. Actual archive contains exactly
240,000,000 one-byte samples at 8 MHz: 30.000 s. No short-sample, USB timeout
or device-loss warning was found in the capture log. Source was released.

- Waveform SHA-256:
  `fe4511a154efce3e1f595cac9e24bb60d93a32e253cc44aea8584217f42aff88`.
- App-managed attempt `guarded-v2-4f5a52c314c17460d2bdefce7a041bc4`,
  `serial.diag`, copied without overwrite to local `native-serial.diag`.
  SHA-256: `9c8718a66ae61c5b983d447a12f16eeb46f9341d9dad4e43f3b17465d3f8e89c`.

No raw waveform or serial file was promoted to Git. This Markdown receipt is
not a replay fixture or proof of a reproduced software defect.

## Offline results

UART decoder explicitly assigned named D0/D1, 115200 baud, 8N1, not inverted.
An initial numeric channel selection was rejected (this archive names lanes
D0..D4); corrected offline decoding opened no hardware and changed no original.

- D1 decodes exactly three concatenated copies of
  `0202020102010101010105ee6791d600`: 48 bytes, equal to the native diagnostic's
  three host-accepted Discover writes. First D1 edge at sample time 13.25239175 s.
- D0 has zero transitions, sampled high throughout, and decodes zero UART bytes.
- Edge counts D0..D4: 0 / 210 / 0 / 4,852,759 / 0. D2 and D4 sampled high.
  D3 activity is not decoded CAN acceptance, valid ACK, ECU response or motor
  evidence. No current firmware GPIO25 marker can be inferred from D4.
- Native diagnostics: 35 events / 48 bytes, no truncation; three complete local
  writes/flushes, 29 read timeouts, no positive read. Handshake failed before
  Ready. No command audit was established or control requested.

Independent clocks are aligned by the exact ordered request bytes, not by
subtracting sample time from host monotonic time. Repeated identical requests
alone do not prove internal gateway consumption.

## Interpretation / next

This attempt establishes correct requests at the probed RX0 and no observable
response at the probed TX0. A UI decoder dropping an otherwise visible reply
does not explain that electrical observation. It does not distinguish internal
firmware state, UART/board hardware and TX probe/contact validity. Historical
wiring causation remains unproved; do not reset/reflash or retry until green.

Both ESP endpoints had no owner at the post-check; analyser closed normally.
No restoration needed because this run changed no firmware/configuration.
Next is offline gateway failure-domain/lifecycle analysis using this evidence;
the [active plan](../../docs/plans/native-handshake-diagnostics.md) also tracks
the requested local support-report exporter, which is not implemented yet.
