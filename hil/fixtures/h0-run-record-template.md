# H0 two-ESP Classic-CAN ping/pong run record

Copy this template into local notes for each physical H0 attempt. Do not add
serial logs, photographs, device serial numbers, or company/vehicle data to
Git unless they are deliberately reviewed as safe and non-confidential.

This record is for the isolated H0 electrical tracer only. It is not evidence
that Cansim's gateway, recording, timestamping, CAN FD support, or motor HIL
works.

## Identity and toolchain

- Date/time and operator:
- Firmware source revision:
- Firmware stack and exact version:
- Build profile: `safe` / `physical` (physical is required for a bench run):
- Host operating system:
- BenchPing board/module and USB bridge markings:
- BenchPong board/module and USB bridge markings:
- Selected serial ports:
- Serial-monitor owner(s), if opened:

## Wiring and electrical preflight

- Transceiver board markings and pin labels verified:
- Supply voltage verified as 3.3 V:
- BenchPing TWAI TX/RX GPIOs:
- BenchPong TWAI TX/RX GPIOs:
- `RS`/standby mode verified for both transceivers:
- `CANH` ↔ `CANH`, `CANL` ↔ `CANL`, and common ground verified:
- Two endpoint termination paths present (module-internal or external):
- Power-off resistance across `CANH`/`CANL`: approximately 60 ohm:
- Selected bitrate: 500 kbit/s:

## Run

- Both boards booted with no automatic application transmission:
- Manual BenchPing command entered: `start 3`:
- Observed `PASS sequence=0`:
- Observed `PASS sequence=1`:
- Observed `PASS sequence=2`:
- Relevant serial-log excerpt or local log location:
- Port-lock/repeated-boot observation and owner-resolution, if applicable:

## Outcome and limits

- Result: pass / timeout / controller error / bus-off / wiring issue / other:
- Observed failure mode, if any:
- Changes made before a retry:
- Confirmed scope: isolated two-board Classic-CAN bench only; no vehicle or
  company bus connected.
- Explicit non-claims: no Cansim gateway, no CAN FD, no physical timestamp
  accuracy, no load/arbitration proof, no motor/HIL proof.
