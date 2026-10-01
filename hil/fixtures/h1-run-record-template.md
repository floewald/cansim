# H1 isolated motor-bench run record

Copy this template to local notes for each H1 attempt. Keep serial logs,
screenshots, board serial numbers, and any company/vehicle material outside Git
unless deliberately reviewed as safe and non-confidential.

This record is for the two-board isolated Classic-CAN bench only. A successful
entry does not prove physical recording, UI causality, Vector compatibility,
CAN FD, CAN XL, real-actuator safety, high-load behavior, or use on any other
bus.

## Identity and firmware

- Date/time and operator:
- Repository revision:
- ESP-IDF tag/revision and host OS:
- Gateway board/module and USB-bridge markings:
- Motor-ECU board/module and USB-bridge markings:
- Exact selected ports and current monitor owner:
- Operator-confirmed physical board-to-role-to-port mapping (not inferred from the port name):
- Optional `h1_port_bindings.local` checked, or its absence recorded:
- Gateway build profile and local-board role at build:
- Motor-ECU build profile and local-board role at build:

## Electrical and configuration preflight

- Confirmed isolated bench; no vehicle or company network attached:
- Both transceiver modules verified as 3.3 V:
- Gateway GPIO TX/RX and motor-ECU GPIO TX/RX:
- `CANH` ↔ `CANH`, `CANL` ↔ `CANL`, shared ground:
- Power-off CANH-to-CANL resistance: approximately 60 ohm:
- Exactly two endpoint terminators (built-in or external):
- Bitrate: exactly 500 kbit/s Classic CAN:
- Local `h1_board_config.local.h` verified against requested role before each build:
- Physical-build manifest verified before each flash (role/profile/source/config,
  `flash_args`, bootloader, partition-table, and app image hashes):

## Safe-image check

- Safe gateway image booted, logged disabled TWAI, and emitted no CAN traffic:
- Safe motor image booted, logged disabled TWAI, and emitted no CAN traffic:

## Physical-image observation

- Gateway physical image booted as `gateway`, reported Classic=true / FD=false / 500000 and TX disarmed:
- Motor-ECU physical image booted as `motor-ecu`:
- Observed heartbeat/status only after the motor physical image booted:
- Controller/serial errors, bus-off, loss, or port-lock observations:
- Local serial-log locations:

## Result and limits

- Result: pass / controller error / bus-off / wiring issue / other:
- Any changes before retry:
- Confirmed non-claims: H1.1d observes controller traffic only. It has no USB
  gateway packet stream, host lease/`GrantId` enforcement, physical-session
  recorder, target Apply/Stop, or H2 command-to-position evidence.
