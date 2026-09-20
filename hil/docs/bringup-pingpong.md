# H0 bench-only ESP32 CAN ping/pong tracer

## Purpose

This is a disposable electrical bring-up check for the two available ESP32s.
It proves that the selected pins, SN65HVD230 modules, termination, bitrate,
and normal CAN acknowledgement work on an isolated two-node Classic-CAN bench.

It is **not** the Cansim gateway protocol, a CANcase-equivalent product, or a
motor/HIL implementation. It must stay separate from eventual gateway firmware.

## Topology

```text
USB terminal ── host-side / future-gateway ESP32 ── Classic CAN ── ECU ESP32
                                  BenchPing              BenchPong
```

The clearly labelled Joy-IT board is the preferred host-side board if its USB
serial connection is stable. This is a convenience choice, not a capability
claim.

## Fixed bench-only CAN contract

```text
Classic CAN only
500 kbit/s
11-bit standard identifiers
No CAN FD, extended IDs, remote frames, filters, DBC, panels, or Cansim packets
```

| Frame | ID | DLC | Bytes |
| --- | ---: | ---: | --- |
| `BenchPing` | `0x7A0` | 4 | `A5 01 sequence (sequence XOR FF)` |
| `BenchPong` | `0x7A1` | 4 | `5A 01 sequence (sequence XOR FF)` |

The IDs and payloads are local bench-test values only. They must not be reused
as motor-fixture, workplace, or future Cansim workspace messages.

## Behavior

1. Both boards boot into normal, receive-capable CAN mode and transmit nothing.
2. An operator starts a run locally on the host-side board, for example
   `start 3` over its terminal.
3. The host-side board sends at most three pings, one per second, with one
   outstanding sequence at a time.
4. The ECU accepts only an exact `BenchPing` and emits one matching
   `BenchPong`.
5. The host-side board accepts only a matching pong, prints `PASS sequence=N`,
   and sends the next ping.
6. Missing pong after one second prints `TIMEOUT`; there is no automatic retry.
7. Unexpected frames, controller errors, or bus-off stop the run and require an
   operator restart.

A successful sequence is:

```text
host-side TX success
→ ECU receives exact ping
→ ECU TX success
→ host-side receives matching pong
```

Three successful sequences are enough for this initial tracer. A 250 ms response
observation target is only operator feedback—not a timing guarantee or timestamp
test.

## Safety and limits

- Use the isolated two-board bench only; never a vehicle or company bus.
- Require explicit local start; never transmit automatically at boot.
- Keep the fixed low rate and do not add an arbitrary raw-CAN terminal command.
- Both controllers remain in normal mode so they acknowledge each other.
- Do not use listen-only as the normal state and do not hot-manipulate CANH,
  CANL, ground, termination, or power wiring.
- Check the wiring and termination procedure in
  [hardware-inventory.md](hardware-inventory.md) before power.

## Deliberate isolation from Cansim

The eventual source belongs in `hil/firmware/bringup-pingpong/` as a separate
project labelled **BENCH-ONLY / NOT CANSIM ADAPTER**. It uses human-readable
UART logs only—no COBS/CRC gateway packets, arm lease, desktop API, or imports
from future Rust/domain code. Freeze it after it proves the wiring; do not grow
it incrementally into the real gateway.

## What it proves and does not prove

It proves board flashing/boot, selected GPIO routing, transceiver wiring,
termination/bitrate compatibility, and basic two-way Classic-CAN ACK behavior.

It does not prove Cansim contracts, serial gateway safety, motor behavior,
CAN FD, timestamps, high-rate capture, arbitration/load, electrical faults, or
bus-off recovery.
