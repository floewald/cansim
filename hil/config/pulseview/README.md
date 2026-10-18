# PulseView UART + CAN preset

Use **[`current-working-uart-can.pvs`](current-working-uart-can.pvs)**: the
operator's actual export after assigning the live analyser's channels on
2026-10-14, with CH3's node label corrected after operator confirmation on
2026-10-18. It replaces the provisional presets; original exports stay preserved.
This is display/decoder configuration, not capture bytes, device discovery,
a USB connection or an automatic acquisition command.

## Saved mappings

| Printed lead | Internal channel | Saved display name | Physical probe |
| --- | --- | --- | --- |
| CH1 | D0 | TX0 / GPIO1 | Gateway TX0 / GPIO1 |
| CH2 | D1 | RX0 / GPIO3 | Gateway RX0 / GPIO3 |
| CH3 | D2 | Gateway D21 / CTX | Gateway D21 / transceiver CTX |
| CH4 | D3 | Gateway D22 / CRX | Gateway D22 / transceiver CRX |

D0..D3 enabled; D4..D7 disabled. Exactly two decoder rows:

- **Gateway UART:** RX = RX0 / GPIO3; TX = TX0 / GPIO1.
  Installed defaults: 115200 baud, 8 data bits, no parity, LSB first,
  non-inverted. One stop bit is explicitly saved.
- **Gateway CAN 500k:** CAN RX = Gateway D22 / CRX; nominal bitrate explicitly
  saved as 500000. Installed default sample point = 70%; fast bitrate 2000000
  is unused for Classic CAN. Gateway CTX stays raw: it is not the complete bus
  when another node drives acknowledgements/errors.

The earlier CH3 label incorrectly identified the ECU. Operator confirmed the
yellow lead is on the gateway on 2026-10-18; no rewiring was requested. A high
D2 level therefore does not show that the ECU stopped transmitting. Historical
recording labels alone cannot establish which board was probed; preserve raw
captures and note this correction rather than rewriting original evidence.

Omitted decoder options rely on the installed defaults; verify after a tool
upgrade. Decoder display labels are cosmetic, not physical identity.

## Restore without losing a working session

1. Save any current waveform/setup under a new local name before changing a
   device. Raw `.sr` and run-specific `.pvs` stay in ignored `hil/artifacts/`.
2. Select the actual eight-channel analyser after operator authorization.
   Fresh internal channel names must be `D0`..`D7`; another naming scheme needs
   its own preset. A setup file does not repair a stale USB handle. Discovery
   may upload analyser runtime firmware; it is not just a passive file load.
3. In a session without existing decoder rows, choose **Restore Session Setup…**
   and select this directory's `current-working-uart-can.pvs` once. Restore
   adds decoders rather than replacing them. Preserve data before removing
   existing decoder rows or using a new session. Do not rescan just to change
   decoder bindings.
4. Verify all four names and the three decoder inputs above. A preset cannot
   establish actual clip placement.
5. Set sampling, sample count and trigger manually: **Save Session Setup does
   not include these acquisition settings or the USB connection.**

The separately authorized CAN startup observation proposes **8 MHz**:
16 samples per 500-kbit/s CAN bit. **160 M samples = 20 seconds; 200 M samples
= 25 seconds** (the latter was displayed in the operator screenshot). Use no
trigger for that planned initial observation. These are bounded proposals,
not proof of device throughput or permission to acquire.

Keep the servo disconnected/unpowered. Confirm isolated wiring, common ground,
termination, identities and ownership before hardware work. Verify analyser
input ratings; attach probes with ESPs unpowered, never connect analyser supply
outputs or these logic probes directly to CANH/CANL. Successful earlier decoding
does not certify the clone's undocumented input ratings. See the
[analyser guide](../../docs/logic-analyser-getting-started.md) and
[HIL safety contract](../../../docs/safety/physical-bus-and-automation.md).

## What went wrong and what remains unproved

The original recording-derived setup used different internal channel identities.
PulseView restores raw channels by internal name, then decoder inputs by
display name. Saving worked; that configuration did not match the fresh device.
Our first replacement also wrongly used numeric `0`..`7` rather than the
driver's literal `D0`..`D7`; its initial static check repeated the assumption.
See the [restore record](../../../docs/plans/uart-capture-learning.md).
Which file was applied in every subsequent attempt remains unknown.

The inspected working export has correct identities/bindings and two decoders,
without duplicates. Qt 5.15.19 QSettings parses it correctly. Manual repair and
saving do not yet prove automatic restoration or CAN reception.

## Check without hardware

```sh
python3 hil/host/tests/pulseview-preset-contract.py
```

Checks identities, enabled flags, bindings and stored bitrate/stop-bit values,
including rejection of the numeric-key and wrong-node-label mistakes. This is not native restore,
capture, CAN reception or ESP-readiness proof. No hardware is accessed.

Superseded standalone local configs are recoverably archived under
`hil/artifacts/logic-analyser/superseded-configs/2026-10-14/`. Waveform companion
setups stay beside their recordings. The provisional versioned preset remains
recoverable in Git history. Keep one active preset here to avoid ambiguity;
do not unignore recordings or erase diagnostic evidence.
