# PulseView UART + CAN preset

[`cansim-live-uart-can-v2.pvs`](cansim-live-uart-can-v2.pvs) is a versioned **display/decoder
preset**, not a recording, device connection or automatic acquisition command.
Raw `.sr` captures and run-specific setups remain ignored in `hil/artifacts/`.
Do not unignore that directory or overwrite the original operator evidence.

## Why restoring the original only added decoders

The operator's original local file is
`hil/artifacts/logic-analyser/setup-uart-can.pvs` (saved 2026-10-14).
It contains UART channel groups keyed by the old recording's internal names
`TX0 / GPIO1` and `RX0 / GPIO3`, but CAN groups keyed by numeric `2` and `3`.
After a fresh fx2lafw analyser selection the device has internal channel names
**`D0` through `D7`**, not numeric `0` through `7`. The local driver's
`src/hardware/fx2lafw/api.c` declares these in `channel_names_logic` and passes
them to `sr_channel_new`. PulseView cannot match the recording-derived groups.

Inspected PulseView revision `af021987`: `Session::restore_setup` restores raw
channels by **internal name**, then `DecodeSignal::restore_settings` resolves
decoder inputs by **display name**. A mismatch can restore decoder rows without
their channel assignments. This is a setup identity mismatch, not evidence
that the ESP/CAN firmware changed. Restoring repeatedly also adds decoder rows;
it is not an idempotent replace operation.

The first versioned preset incorrectly assumed numeric names and also failed
on the real device. Its static self-consistency check repeated that assumption;
it was not evidence of working restore. The corrected regression checks the
actual driver's D-prefixed identities and rejects that numeric-key variant.

The corrected preset is a derived copy: all raw-channel keys and view keys use
`D0`..`D7`, and the view starts at time zero with a broad time scale.
It now has a unique filename rather than sharing the original capture setup's
name. Visible decoder labels contain `preset v2`, making wrong-file selection
distinguishable from an actual restore failure; this is not a new wire version.
The original stays untouched. Decoder defaults not explicitly saved remain
version-dependent; this preset targets our inspected build, not all PulseView
versions. It contains no capture bytes or USB serial/connection identity.

## Restore after selecting a fresh analyser

Save the current waveform/setup under a new local name **before** changing a
device. Do not replace an unsaved capture just to restore a preset.

1. In an empty/new session, select the actual eight-channel analyser after
   operator authorization. A stale USB device must be rediscovered, not fixed
   by loading a `.pvs`. Discovery may upload analyser runtime firmware.
2. Before renaming any channels, verify their names are `D0`..`D7`.
   A different device naming scheme needs its own
   preset; do not assume matching channel numbers from the display alone.
3. Use **Restore Session Setup** once, choosing `cansim-live-uart-can-v2.pvs`
   in this directory, not any `.pvs` in `hil/artifacts/`.
   Do not open it as a waveform. If decoder rows already exist, save first,
   then use a fresh empty session/device rather than stacking duplicate rows.
4. Verify every mapping below. The preset does not prove physical clip placement.
   Exactly one row each named `Gateway UART - preset v2` and
   `Gateway CAN 500k - preset v2` identifies this file. If those labels do not
   appear, stop and export the current setup under a new name for comparison.
5. Set acquisition rate/count and trigger manually; those values are **not
   stored by this Save Session Setup action**. Do not click Run yet if any
   setting or mapping is uncertain.

| Printed lead | Device channel | Display name | Physical gateway/ECU pin |
| --- | --- | --- | --- |
| CH1 | 0 / D0 | TX0 / GPIO1 | Gateway TX0 / GPIO1 |
| CH2 | 1 / D1 | RX0 / GPIO3 | Gateway RX0 / GPIO3 |
| CH3 | 2 / D2 | ECU D21 / CTX | ECU D21 / transceiver CTX |
| CH4 | 3 / D3 | Gateway D22 / CRX | Gateway D22 / transceiver CRX |

Channels 0..3 enabled; 4..7 disabled. One UART decoder: RX assigned gateway
RX0, TX assigned gateway TX0, 115200 baud / 8 data / no parity / 1 stop,
LSB-first, non-inverted. One CAN decoder: CAN RX assigned gateway CRX,
nominal bitrate 500000, default sample point 70%; fast bitrate 2000000 is unused
for this Classic-CAN bench. ECU CTX remains raw: it is not the complete bus,
particularly when other nodes drive acknowledgements/errors.

The installed UART decoder defaults to 115200/8N1/non-inverted; the preset
explicitly saves its 1-stop-bit override. CAN nominal 500000 is explicitly
saved. Verify the other defaults in the UI after a tool upgrade.

Proposed bounded CAN startup observation: **8 MHz, 160 M samples = 20 seconds,
no trigger**. This is a sampling proposal, not verified capture performance or
permission to acquire. The earlier 2 MHz / 20 M setting gives only 10 seconds
and four samples per 500-kbit/s CAN bit. Decoder bitrate and analyser sample
rate are different settings. If a proposed rate/count is refused, pause rather
than repeatedly pressing Run. Capture first, gateway startup, then ECU startup
requires its own current bench confirmation and authorization.

Keep shared ground, servo disconnected/unpowered, and verify input ratings
before attaching probes with the ESPs unpowered. Do not connect analyser power
outputs or probe CANH/CANL directly. Successful earlier decoding does not
establish the clone's undocumented input ratings. See the
[analyser guide](../../docs/logic-analyser-getting-started.md) and
[HIL safety contract](../../../docs/safety/physical-bus-and-automation.md).

## Check without hardware

```sh
python3 hil/host/tests/pulseview-preset-contract.py
```

The preset's D-prefixed channel coverage, enabled flags, display-name bindings and
serialized decoder values are checked offline during delivery. Source inspection
establishes restore ordering; it does not establish native GUI/device acceptance.
Restoration on the actual freshly selected analyser remains an operator check.
No automated discovery, acquisition or ESP access is part of this preset.

Operator export `hil/artifacts/logic-analyser/current-devices.pvs` confirmed
the actual D0..D7 internal names, but still had all default display names,
unassigned decoder inputs and the old view offset. Qt 5.15.19's actual
QSettings reader parses the corrected preset with the intended labels/bindings.
That does not prove which file the live application restored or explain why
the previous attempt did not apply. Unique filename/visible labels distinguish
that next step without rescanning or rerunning acquisition.
