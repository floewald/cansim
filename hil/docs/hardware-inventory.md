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
| 1 | SpringRC `SM-S2309S`, three-wire socket | Optional H2b visible actuator | Positional analog micro servo; no power source or signal GPIO selected yet. |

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
