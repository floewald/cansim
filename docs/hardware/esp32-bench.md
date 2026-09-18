# ESP32 CAN bench

The ESP32 rig is an opt-in hardware-in-the-loop (HIL) lane. It verifies that a
physical CAN bus and the serial transport behave as the virtual model predicts;
it is not a dependency for ordinary development.

The current inventory and remaining verification checks live in
[inventory.md](inventory.md).

## Initial topology

- Two ESP32 boards, each using its CAN/TWAI controller and an external CAN
  transceiver.
- `CANH` connected to `CANH`, `CANL` to `CANL`, and a shared ground.
- One 120-ohm terminator at each physical end of this short two-node bus.
- One board is a USB-connected gateway; the other is an ECU simulator.

The exact board, transceiver model, pinout, power arrangement, and bit rate
must be recorded before firmware work begins.

## First HIL scenario

1. Gateway and ECU agree on a configured nominal bitrate.
2. ECU sends a periodic heartbeat and status frame.
3. Desktop receives, timestamps, records, filters, and DBC-decodes them.
4. Desktop sends a command through the gateway.
5. ECU responds deterministically; the captured trace matches the documented
   expected sequence.
6. Disconnect/reconnect and malformed serial-frame behavior are visible and
   safely handled.

Hardware transmission is disabled unless an operator explicitly selects and
arms the connected adapter/session.
