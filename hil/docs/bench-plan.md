# ESP32 Classic-CAN bench plan

The ESP32 rig is an opt-in hardware-in-the-loop (HIL) lane. It verifies that a
physical CAN bus and the serial transport behave as the virtual model predicts;
it is not a dependency for ordinary development.

Read [hardware-inventory.md](hardware-inventory.md) before wiring.
The first board roles and desktop/gateway boundary are defined in
[first-firmware-and-gateway-plan.md](first-firmware-and-gateway-plan.md).

## Initial topology

- Two ESP32 boards, each using its built-in TWAI controller and an external
  SN65HVD230 CAN transceiver.
- `CANH` connected to `CANH`, `CANL` to `CANL`, and a shared ground.
- One 120-ohm terminator at each physical end of this short two-node bus.
- One board eventually acts as a USB-connected gateway; the other as a simple
  simulated ECU.

The exact GPIO assignment, module pins, power arrangement, and nominal bitrate
must be recorded in the fixture/firmware documentation before firmware work.

## First HIL scenario

1. Gateway and ECU agree on a configured nominal bitrate.
2. ECU sends a periodic heartbeat and status frame.
3. Desktop receives, timestamps, records, filters, and validates the raw
   fixture bytes/logical fields; DBC decoding is a later compatibility-lane
   extension.
4. Desktop sends a command through the gateway.
5. ECU responds deterministically; the test checks causal order/content and
   documented timing tolerances—not exact host timestamps.
6. Disconnect/reconnect and malformed serial-frame behavior are visible and
   safely handled.

## Safety

Hardware transmission is disabled unless an operator explicitly selects and
arms the connected adapter/session. This bench is low-voltage and self-contained
only; it is never a vehicle connection setup.

## Phased bench and shopping plan

This is a procurement and learning plan, not permission to power an actuator or
transmit on a physical bus. Prices are observations from 15 October 2026,
include German VAT where stated, exclude postage, and must be checked again at
checkout. A later phase is not an instruction to buy every item in it.

### Phase 0 — already owned or ordered: safe low-voltage supply path

- Existing ESP32/SN65HVD230 Classic-CAN pair, breadboard, jumper wires,
  multimeter, logic analyser, servo, 28BYJ-48/ULN2003, and small DC motor.
- Ordered Korad KA3005P (0–30 V, 0–5 A) and the separate banana/WAGO wiring
  parts. First verify output and current limiting with no actuator attached.
- Existing 470 uF / 16 V electrolytic capacitors may be used across a 5 V
  servo supply near the load. They are not a substitute for a motor driver or
  a safety disconnect.
- Existing Funduino 25 V voltage module and ACS712 30 A module are useful
  learning instruments after their voltage ranges and ADC interfaces have been
  checked. Both remain below the 48 V boundary.

No further purchase is required to bring up the regulated 5 V servo supply or
the existing stepper driver under their respective preflights.

### Phase 1 — recommended next: bounded brushed-DC motor and trace experiment

Buy only after the Korad is received and its current-limit operation is
understood. This makes a proper driver and an SPI/ADC trace path for the
already-owned small DC motor; it does not replace its unknown motor rating.

| Candidate | Why it is the better fit | Verified shop observation | Cost |
| --- | --- | --- | ---: |
| [Adafruit DRV8833 DC/stepper driver](https://www.berrybase.de/adafruit-drv8833-dc-stepper-motor-treiber-breakout-board) | Two H-bridges; accepts 3.3 V logic; motor supply 2.7–10.8 V; integrated kickback paths and a configured current limit. Start with the Korad set well below the motor/driver limit. | BerryBase listed it in stock on 15 October; 1.2 A/channel continuous capability, with an initial 1 A current-limit configuration. | €5.90 |
| [MCP3208-CI/P](https://www.reichelt.de/de/de/shop/produkt/12-bit_serieller_a_d-wandler_8-kanal_2_7v_spi_dip-16-90079) | Breadboard-friendly 8-channel, 12-bit SPI ADC. It lets the ESP32 use an explicit ADC-to-SPI acquisition path instead of relying solely on its internal ADC. | Reichelt listed it in stock; 2.7–5.5 V operation, 50 ksps at 2.7 V / 100 ksps at 5 V. At 3.3 V its analogue inputs must remain at or below its 3.3 V reference. Channels are multiplexed, not simultaneous. | €3.05 |
| 3–5 × 100 nF, through-hole X7R ceramic capacitors | Local decoupling at the driver and ADC. Unlike the existing electrolytics, these handle high-frequency switching noise. | [Reichelt X7R option](https://www.reichelt.de/de/de/shop/produkt/vielschicht-kerko_100_nf_50_v_x7r_10_rm_2_5_ammo-22853) was in stock. | about €0.10 each |
| 10 kOhm and 20 kOhm 1% resistors, only if not already available | A simple 5 V-to-3.3 V divider for the ACS712 or voltage-module output before an ESP32/MCP3208 input. Exact values remain subject to measured module output and the chosen ADC reference. | Check the existing component stock first. | estimate under €1 |

Expected component total is **about €9.25** when the resistors are already on
hand, or **up to about €10.25** if they are not, plus postage. Do not buy an L298N merely because it is
cheap: it is an older, inefficient driver and does not add a useful learning
capability over the DRV8833 for this small-motor setup.

For the first trace, record **supply voltage** and **supply/bus current**. A
PWM H-bridge makes the two motor terminals switch; the simple 25 V voltage
module must not be connected across a floating H-bridge output. Measuring
actual winding voltage later needs a deliberately designed differential or
two-channel, ground-referenced measurement arrangement.

### Phase 2 — useful measurement upgrade, only after the Phase 1 limits are known

- A more sensitive current measurement path for sub-amp motor work, selected
  from measured stall and running current. The existing ACS712-30A is adequate
  to see large events but is not a precision small-motor sensor.
- An external **simultaneous-sampling** ADC only if timing alignment between
  voltage and current proves important. The MCP3208 is intentionally a cheap,
  multiplexed learning step; it should not be represented as simultaneous
  current/voltage acquisition.
- A mechanically secure small fixture, connectorised motor leads and an
  independently accessible actuator-power disconnect before unattended or
  debugger-attached motor tests.

### Phase 3 — deferred: BLDC and 48 V lane

Do not buy a random BLDC motor, ESC, or 48 V supply yet. Select the motor,
controller and supply as one compatibility set only after the intended motor
has a known datasheet. Record nominal voltage, continuous and peak bus current,
controller control interface, Hall/encoder requirements, braking/regeneration
behaviour, and the maximum permitted bus voltage.

That lane needs its own enclosed, non-breadboard power distribution, DC-rated
disconnect/protection, controller-specific braking path, correctly sized cable
and guarded connectors. The 25 V voltage module is expressly excluded. The
Korad remains appropriate for the separate low-voltage learning bench.
