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
