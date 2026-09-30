# H0 first-bench setup — pending physical verification

This is the planned wiring manifest for the isolated two-ESP32 H0 tracer.
It records labels confirmed from the boards' silk-screen photographs. It is
**not** proof that the bus is complete, powered safely, or working; complete a
separate [H0 run record](h0-run-record-template.md) for every physical attempt.

## Confirmed local logic wiring

Each ESP32 uses one WCMCU-230 / SN65HVD230-style transceiver module. The module
header labels are `3V3`, `GND`, `CTX`, `CRX`, `CANH`, and `CANL`; no `RS` pin is
exposed on this module revision.

| ESP32 board silk-screen | GPIO number | Transceiver pin | Meaning |
| --- | ---: | --- | --- |
| `3V3` | — | `3V3` | 3.3-V transceiver supply |
| `GND` | — | `GND` | Local logic ground |
| `D21` | 21 | `CTX` | ESP32 TWAI transmit → transceiver input |
| `D22` | 22 | `CRX` | Transceiver receiver output → ESP32 TWAI receive |

Use the same four local connections on both nodes. Do not use the nearby
`RX0`/`TX0` pins: they are the USB serial/programming UART path, not the H0
TWAI pins.

## USB-only smoke test, safe before CAN termination

The checked-in `safe` firmware profile can be flashed to either board before
the CANH/CANL pair or terminators are ready. It deliberately does not install
or start the ESP32 TWAI controller, so it emits no application CAN traffic.
Keep `h0_board_config.local.h` absent for this safe build.

On macOS, with one board connected by a known USB **data** cable, identify its
port and use the H0 README's ESP-IDF environment setup. Then run:

```text
ls /dev/cu.*
idf.py -B build-safe -p /dev/cu.<identified-esp32-port> flash monitor
```

The expected serial message is `H0 electrical tracer disabled: use the explicit
physical profile after D4`. Record the exact port and successful boot in the
run record. This proves only the USB flashing/monitor path; it is not CAN or
HIL evidence.

## Bus wiring still required

With all USB power disconnected, connect the two transceiver modules only as
an isolated two-node bench:

```text
module A CANH ───────── module B CANH
module A CANL ───────── module B CANL
module A GND  ───────── module B GND
```

The currently observed module revisions each contain their own approximately
120-ohm `CANH`/`CANL` termination path. With both modules connected and no
loose external resistors, the power-off reading is approximately 60 ohms. Keep
the two loose 120-ohm resistors removed: adding one would create three parallel
termination paths (about 40 ohms), not a better bus. A breadboard is still a
convenient way to join the two CAN lines, but no CAN transmission attempt is
made until the approximately-60-ohm power-off check and direct shared ground
are present.

## Firmware allocation, after electrical preflight

Choose either board for each role after confirming its USB serial port. Build
one with `H0_BOARD_ROLE_BENCH_PONG` first, then the other with
`H0_BOARD_ROLE_BENCH_PING`; both use the same GPIO configuration:

```c
#define H0_BOARD_WIRING_VERIFIED 1
#define H0_TWAI_TX_GPIO 21
#define H0_TWAI_RX_GPIO 22
```

The run record must additionally name the chosen board/USB port, physical role,
termination result, and three-ping outcome. Do not connect this setup to a
vehicle or company bus.
