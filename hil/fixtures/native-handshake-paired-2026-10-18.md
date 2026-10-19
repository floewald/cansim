# Paired native and CLI UART observations — 2026-10-18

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

## Separately authorized CLI comparison

The user then explicitly requested the first CLI step, before any deliberate
reset/reflash. At clean `ed08f83`, `cargo build --locked --offline -p
cansim-esp32-serial --example session-v2-rx-bench` passed. Both ESP endpoints
were unowned before capture and again immediately before opening gateway0001.
No PulseView/sigrok process was present; both native app processes were left
untouched. Existing role/wiring/servo state was unchanged for this continuation.

One new analyser acquisition: D0..D4, 8 MHz / 80,000,000 samples, no trigger,
same targeted device/firmware as above. One `session-v2-rx-bench` invocation
used gateway `/dev/cu.usbserial-0001`, isolated/servo-disconnected flags,
`--seconds 5`, create-new `host.diag` and console log. No traffic recording,
Arm, motor command, deliberate reset, firmware operation or ECU serial open.
Its normal protocol can retry Discover twice; no outer physical retry occurred.
An initial orchestration syntax error occurred before execution/opening any
device; only the corrected single acquisition/host invocation ran.

Originals remain ignored in `hil/artifacts/cli-handshake-paired-tG01gt/`.
Capture started 2026-10-18T19:40:35.592Z (21:40:35 Europe/Berlin).
Capture exit0 / wall10.048s, actual80,000,000 samples /10.000s; no short-count,
USB-timeout or device-loss warning. Host exit0 by wall8.207s from capture start;
neither supervisor deadline fired. Both source owners released normally.

### Result — successful reception, but watchdog reset observed

- Three Discover writes, one bootstrap `CobsMalformed`, then Idle report boot
  `5869443454767541330`, epoch0, matching Ready/epoch1.
- 62 Classic CAN frames: 51 status0x101 and11 heartbeat0x102. Clean Stopped
  next_sequence62, Stop confirmed, fault=None, omitted records/bytes0/0.
- Original diagnostics retained556 events /5841 bytes, no truncation.
- Offline115200/8N1 decoding yielded D1=144 bytes: exact byte-for-byte equality
  with all host-accepted Discover/Start/Stop writes. D0 yielded6003 bytes.
- **D0 begins with the ROM boot banner reporting
  `rst:0x7 (TG0WDT_SYS_RESET)`**, before binary session reports. First D0 edge
  at sample1.845894125s; first D1 edge at1.928374375s. Ready's device timestamp
  is997899us. This is evidence of a watchdog reset during this capture, not a
  same-device-state warm-attach comparison. No manual/software reset action
  was requested by this procedure; what triggered the watchdog is unknown.
- Host received5697 bytes and did not retain the complete6003-byte pin stream.
  Their concatenations are not exactly equal. Serial-open acquisition can
  precede observation; preserve this discrepancy and the bootstrap framing
  warning rather than claiming byte-perfect gateway-to-host startup delivery.
- D0..D4 edge counts:29364 /716 /202 /321728 /0. D2/CTX was active during this
  successful run, unlike its static level in the prior native observation.
  This difference does not establish the earlier probe contact or its cause.

SHA-256 originals:

| Artifact | Hash |
| --- | --- |
| waveform.sr | `e97bb5eb92e0902fed04e7f0c56ff3d76ccf9df439b2d3b286d693666f7c5b24` |
| host.diag | `79650cb611112c6eab1d098215a5bd8b46067f2d420b4a43de9229fffeb7df01` |
| host.log | `49b6df587baba0d37915848cd9b35e10e58e05fba0ee0c54b3bc1ecc34c64a43` |

Derived `uart-d0.bin` / `uart-d1.bin` stay alongside originals. Offline decoding
uses named D0/D1 and opens no hardware. No original waveform/bytes committed.

### Follow-up boundary

This proves the CLI received after a watchdog reset, **not** that native UI
caused the silence or that wiring is ruled out. A successful final receipt does
not erase the watchdog/startup evidence. No manual reset or reflash followed;
those would further confound the comparison. Next investigate watchdog/blocked
gateway execution and lifecycle offline, preserving the existing fault guards.
Additional on-device instrumentation or another physical run needs its own
bounded procedure. Root cause, native acceptance and crash exporter remain open.
