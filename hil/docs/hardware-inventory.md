# Hardware inventory

Check each board's silk-screen/module label before wiring. Photos of both sides
belong in local notes unless they contain no sensitive information and we decide
to add them deliberately.

## Available parts

| Quantity | Observed marking / source | Expected role | Current conclusion |
| ---: | --- | --- | --- |
| 1 | `ESP-32`, “WiFi+BT SoC Inside”, ISM 2.4 GHz 802.11 b/g/n, FCC/CE marks; no manufacturer visible | Gateway or simulated ECU | Likely an original-ESP32-family board; exact module revision unverified. |
| 1 | `ESP-WROOM-32`, FCC ID `2AC7Z-ESPWROOM32`, `R 211-161007`; Joy-IT board | Gateway or simulated ECU | ESP-WROOM-32/original-ESP32 family. |
| 2 | [SN65HVD230 CAN transceiver modules](https://www.roboter-bausatz.de/p/can-bus-modul-sn65hvd230-tranceiver) | One physical CAN layer per ESP32 | 3.3-V Classic-CAN transceiver modules. |
| 1 | SpringRC `SM-S2309S`, three-wire socket | Optional H2b visible actuator | Positional analog micro servo; external supply, connector and signal GPIO preflight not yet verified. |
| 1 | `28BYJ-48` stepper with ULN2003 driver board, reported by the user | Later visible actuator experiment | Available; exact motor voltage/revision and power/wiring preflight still need confirmation. Not integrated into Cansim. |
| 1 | Small two-wire DC motor from an Arduino starter kit | Later on/off or speed experiment | Available; motor ratings and a suitable switching driver/protection circuit are unverified. Never supply a motor directly from an ESP32 GPIO. |
| 1 | Funduino voltage-sensor module, marked/rated to 25 V (user-reported) | Low-voltage bus-voltage observation | Candidate for traces on a rail at or below 25 V only. Its exact divider ratio, output range and board pinout remain unverified; do not connect it to an ESP32 ADC until its output has been measured and is known to stay within 3.3 V. It is not a 48 V measurement device. |
| 1 | ACS712 30 A current-sensor module (user-reported) | Low-voltage motor-bus current observation | Candidate for qualitative startup/stall/PWM traces. The ACS712 IC is normally a 5 V, ratiometric analogue device; confirm this breakout's marking/pinout and scale its output to the ESP32's 3.3 V ADC input. It is measurement, not a protective cutoff, and its 30 A range is relatively coarse for small motors. |
| 1 | [24 MHz / 8-channel USB logic analyser](https://www.roboter-bausatz.de/p/usb-logic-analyzer-24mhz-8ch) | Observe digital CAN-controller/UART/PWM signals | User-reported available; [native Mac tools/offline UART checks](sigrok-macos-setup.md) verified and [probe walkthrough](logic-analyser-getting-started.md) prepared. Actual input ratings/driver identity and physical sampling still unverified. USB 5 V supply is not a probe-input rating. Not a JTAG probe or an analogue differential-CAN measurement instrument. |
| 1 set | [Test clips with leads](https://www.roboter-bausatz.de/p/10x-testclips-mit-anschlussleitung) | Logic-analyser connections | User-reported available; check lead mapping and permitted input voltage before probing. |
| 1 | [DSO138 oscilloscope kit](https://www.roboter-bausatz.de/p/bausatz-digitales-oszilloskop-2.4-tft-dso138) | Later basic analogue measurements | User-reported available but not assembled/verified. Do not treat it as an available high-speed CAN measurement setup. |
| 1 | STM32F3 Discovery-family board | Separate future MCU/debug experiment | User-reported available; exact model and onboard probe revision unverified. Do not assume its ST-LINK can debug the original ESP32. |
| 1 | TTL UART adapter | Optional separate serial/logging experiment | User-reported available; exact model, signal voltage and pinout unverified. |
| Several | Breadboard, jumper leads and two loose nominal 120-ohm resistors | Existing isolated CAN bench | Available; measured built-in module termination means the loose resistors are not needed on the current two-node bench. |

This is an inventory of user-reported equipment, not an automatic live-device
scan or proof that every part works. Firmware, pinout, electrical ratings and
test evidence belong to the selected bench profile.

## Ordered, proposed or uncertain equipment

- A Korad `KA3005P` bench power supply, USB-C-to-USB-B lead, banana plugs,
  0.75-mm² wire and WAGO connectors were reported ordered. Delivery after
  12 October 2026 was expected, but arrival, assembled leads and the actual
  current-limit behaviour remain unverified; do not enable the servo merely
  because the order was placed.
- An [Espressif ESP-Prog-2](https://docs.espressif.com/projects/esp-dev-kits/en/latest/other/esp-prog-2/user_guide.html)
  is being considered, not recorded as purchased. It uses the ESP USB Bridge
  firmware rather than the original ESP-Prog's FTDI interface. Its JTAG and
  UART signal levels are 3.3 V; selectable header power is a separate matter.
  Use the appropriate [ESP USB Bridge/OpenOCD target configuration](https://github.com/espressif/esp-usb-bridge#jtag-bridge),
  verify firmware/tool versions and target wiring, and do not backfeed an
  already USB-powered target from the probe's power header.
- The user-reported Funduino 25 V voltage module and ACS712 30 A current module
  are recorded above. Neither has yet been wired, calibrated or accepted as a
  feedback source.

## Last operator-confirmed bench roles

| Role | macOS port at the last assignment | Purpose |
| --- | --- | --- |
| Host CAN gateway | `/dev/cu.usbserial-0001` | Laptop USB/UART binary transport to the CAN interface. |
| Motor fixture ECU | `/dev/cu.usbserial-6` | CAN command consumer/status producer; optional actuator later. |

These are historical operator assignments, not durable hardware identifiers or
evidence that the boards are connected now. Duplicate USB serial descriptors
cannot establish roles. Reconfirm the selected port and firmware role after
reconnection; discovery must not auto-arm or silently reassign a target.

The differing small chips on otherwise similar boards are likely USB-to-serial
bridges, regulators, or flash variants. Those normally do not affect CAN
capability. The SoC/module label and transceiver marking do matter.

## Capability

ESP-WROOM-32 uses the original ESP32 family, whose integrated TWAI controller
supports Classic CAN (CAN 2.0) with standard 11-bit and extended 29-bit IDs at
up to 1 Mbit/s. It does not support CAN FD frames. The SN65HVD230 is a 3.3-V
high-speed CAN transceiver specified up to 1 Mbit/s. Together, these parts make
an excellent Classic-CAN bench but not a physical CAN-FD bench.

The unbranded board must still be confirmed by reading its module marking or
probing it over USB. If it is another ESP32-family variant, its exact TWAI
capability needs checking before we assume the same behavior.

## Verify before wiring

- Module and USB bridge markings on both boards.
- Transceiver-module pin labels: `VCC`, `GND`, TX input, RX output, `CANH`,
  `CANL`, and any standby/slope-control pin.
- Termination measurement, with power disconnected: one attached module reads
  about 120 ohms across `CANH`/`CANL`; both connected modules read about
  60 ohms. This proves that these two observed module revisions already provide
  one endpoint termination path each. Keep loose external 120-ohm resistors
  removed for this two-node bench. This is a measurement of these boards, not a
  blanket claim about every SN65HVD230 module. See [CAN termination and
  reflections](../../docs/learning/can-fundamentals.md#termination-and-signal-reflections)
  for the topology and diagnostic readings.
- A short twisted pair for CANH/CANL and a shared ground.
- Safe GPIO choices after verifying the board pinout.

## H0 planned pin mapping

The board labels have now been inspected. Both ESP32 boards expose `D21` and
`D22`, and the WCMCU-230 modules expose `CTX` and `CRX`; no `RS` pin is exposed.
The planned H0 mapping is therefore `D21` (GPIO 21) → `CTX` and `CRX` → `D22`
(GPIO 22), plus 3.3 V and ground for each local module. The complete setup,
including physical-bus verification, is recorded in the
[H0 first-bench setup](../fixtures/h0-first-bench-setup.md).

## Physical CAN FD status

The Cansim simulator will exercise CAN FD. This bench must explicitly report
that it cannot carry or validate FD traffic; a future FD-capable controller,
transceiver, and host interface are required for that lane.

## Optional servo-actuator status

The identified `SM-S2309S` is a conventional **positional** analog hobby servo,
not a continuous-rotation motor. Its vendor sheet specifies 4.8–6.0 V supply,
900–2100 µs position pulses, a 1500 µs neutral point, nominal ±60° travel, and
up to 0.8 A (4.8 V) / 1.0 A (6 V) stall current. The local unmodified reference
is [springrc-sm-s2309s-datasheet.pdf](vendor/springrc-sm-s2309s-datasheet.pdf).

It is therefore intentionally **not yet wired or firmware-enabled**. ESP32
3.3-V power and a breadboard rail must not supply it. The proposed H2b mapping
and preflight are in [servo-actuator-preflight.md](servo-actuator-preflight.md).
