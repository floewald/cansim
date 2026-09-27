# Hardware-in-the-loop bench

This directory is the self-contained home for Cansim's physical learning and
HIL bench. It intentionally stays separate from the simulator and desktop
product code: normal development must never require the hardware.

## Layout

```text
hil/
├── docs/       bench plan, wiring/inventory, vendor reference index
├── firmware/   future ESP32 gateway and simulated-ECU firmware
├── host/       future opt-in host-side HIL runner and protocol tests
└── fixtures/   safe test scenarios and expected causal event sequences
```

Start with [the hardware inventory](docs/hardware-inventory.md), then read the
[bench plan](docs/bench-plan.md) and the [first firmware/gateway plan](docs/first-firmware-and-gateway-plan.md).
Vendor PDFs and their source/version manifest are in [docs/vendor](docs/vendor/README.md).

Before the gateway implementation, the optional [H0 ping/pong tracer](docs/bringup-pingpong.md)
can prove the isolated two-board wiring. It is intentionally not Cansim firmware.
Its separate [firmware project](firmware/bringup-pingpong/README.md) is
host-tested and has a safe disabled-by-default ESP-IDF build; it still awaits
D4 preflight and a real physical run.

## Scope

The current parts support a self-contained **Classic CAN** bench only. Cansim's
virtual simulator supports CAN FD, but physical CAN FD validation needs later,
separate FD-capable hardware.

Do not connect this non-isolated learning bench to a vehicle or company bus.
