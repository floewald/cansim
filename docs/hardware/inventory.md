# Hardware inventory

This inventory is intentionally specific enough to guide safe bench work, but
it does not replace checking each board's silk-screen and module marking before
wiring.

## Available parts

| Quantity | Reported part | Expected role | Confidence |
| ---: | --- | --- | --- |
| 1 | [ESP32 NodeMCU / ESP-WROOM-32 development board](https://www.roboter-bausatz.de/p/esp32-nodemcu-entwicklungsboard-esp-wroom-32) | CAN gateway or simulated ECU | High, pending label check |
| 1 | ESP32 DevKit V1 Wi‑Fi + Bluetooth board | CAN gateway or simulated ECU | Likely same original ESP32 family, pending label check |
| 2 | [SN65HVD230 CAN transceiver module](https://www.roboter-bausatz.de/p/can-bus-modul-sn65hvd230-tranceiver) | Physical CAN layer, one per ESP32 | High, pending module/pin-label check |

## Expected capability

If both boards use the original ESP32 / ESP-WROOM-32 family, their integrated
TWAI controller supports **Classic CAN (CAN 2.0)**: standard 11-bit and
extended 29-bit identifiers, with nominal rates up to 1 Mbit/s. It does not
support CAN FD frames; the controller interprets them as errors. The
SN65HVD230 is a 3.3-V high-speed CAN transceiver designed for signalling up to
1 Mbit/s, so it is also a Classic-CAN bench component rather than a CAN-FD
transceiver. [Espressif TWAI documentation](https://docs.espressif.com/projects/esp-idf/en/v5.4/esp32/api-reference/peripherals/twai.html)
[TI SN65HVD230 datasheet](https://www.ti.com/lit/ds/symlink/sn65hvd230.pdf)

This is exactly sufficient for the first physical bench. CAN FD remains fully
testable in Cansim's virtual simulator but needs a future FD-capable controller,
transceiver, and host interface for physical validation.

## Why similar boards may show different chips

Different USB-to-serial chips (commonly CP2102 or CH340), voltage regulators,
flash sizes, or board manufacturers generally do **not** change CAN behavior.
The important markings are:

1. the metal RF module / SoC label (`ESP32-WROOM-32`, `ESP32-WROOM-32D/E`,
   versus a different family such as S3/C3);
2. the transceiver chip and module pin labels; and
3. whether the module includes any termination resistor or jumper.

Take a clear photo of the front/back markings before the wiring step. A later
serial probe can confirm the SoC identity as well.

## Bench prerequisites to obtain or verify

- Two 120-ohm termination resistors, one at each physical end of the short
  two-node CAN cable. With power disconnected, a meter across `CANH` and `CANL`
  should read roughly 60 ohms once both are installed.
- Jumper wires and a short twisted pair for `CANH`/`CANL`.
- Shared ground between the two bench nodes.
- Confirmed module pins: power, ground, transceiver TX input, RX output,
  `CANH`, `CANL`, and any standby/slope-control pin.
- A deliberate choice of safe ESP32 GPIOs for TWAI TX/RX after inspecting the
  exact board pinout.

## Safety boundary

This is a self-contained low-voltage learning bench only. Do not connect this
non-isolated setup directly to a vehicle or company bus. The gateway firmware
and desktop tool must default to virtual/receive-safe behavior until an
operator deliberately enables bench transmission.
