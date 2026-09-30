# H0 bench-only ESP32 CAN ping/pong tracer

## Purpose

This is a disposable electrical bring-up check for the two available ESP32s.
It proves that the selected pins, SN65HVD230 modules, termination, bitrate,
and normal CAN acknowledgement work on an isolated two-node Classic-CAN bench.

It is **not** the Cansim gateway protocol, a CANcase-equivalent product, or a
motor/HIL implementation. It must stay separate from eventual gateway firmware.

## Implementation status

The isolated [H0 firmware project](../firmware/bringup-pingpong/README.md)
now pins ESP-IDF C and contains a host-tested portable codec/runner plus one
small TWAI adapter. Its tracked `safe` profile is electrically disabled. The
`physical` profile requires D4's ignored local board role/GPIO configuration
and an explicit build selection. It has been flashed to the two available
ESP32 boards and completed one isolated three-ping Classic-CAN run at 500
kbit/s. That is electrical bench evidence only; H0 remains separate from the
future Cansim gateway work.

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
6. A terminal TX result or matching pong at its one-second deadline fails; no
   automatic retry occurs.
7. Unexpected frames or a missing pong require the operator to check the bench
   and enter a new `start 3`. Controller/TX faults, bus-off, and a missing TX
   outcome remain locked until board reset.

A successful sequence is:

```text
host-side TX success
→ ECU receives exact ping
→ ECU queues matching pong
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
- Give each serial port one explicit owner. If a monitor says the port is
  locked, identify the owner and let that operator close it; never kill an
  unknown monitor automatically. Opening a monitor may reset an ESP32 once via
  RTS/DTR, and partial early boot text can result from attaching mid-boot.
  Repeating reset banners after the ready message are a fault to investigate.

## Deliberate isolation from Cansim

The eventual source belongs in `hil/firmware/bringup-pingpong/` as a separate
project labelled **BENCH-ONLY / NOT CANSIM ADAPTER**. It uses human-readable
UART logs only—no COBS/CRC gateway packets, arm lease, desktop API, or imports
from future Rust/domain code. Freeze it after it proves the wiring; do not grow
it incrementally into the real gateway.

Before each physical attempt, complete the [H0 run-record template](../fixtures/h0-run-record-template.md).
It captures the selected toolchain, board/pin identity, termination evidence,
manual three-ping outcome, and explicit non-claims without making hardware a
normal development-gate dependency.

The project-local [`h0ctl`](../firmware/bringup-pingpong/tools/h0ctl) helper
lists detected serial ports and wraps the documented safe/physical build,
flash, and monitor commands. It always needs an exact serial port; physical
flash/monitor additionally require the literal `--isolated-bench` and retain
the manual `start 3` step.

## Implementation guardrails

The checked-in H0 firmware uses the legacy queued ESP-IDF TWAI API only for
this low-rate bench tracer. It starts normal-mode Classic CAN at 500 kbit/s
with one queued TX slot, bounded RX queue, accept-all hardware filtering, and
strict validation in the portable H0 core. The transmit port requests
single-shot operation. There is no intentional application retry; if the
controller reports `TX_RETRIED`, the run stops rather than claiming that no
retry occurred.

The runner handles a very fast pong arriving before the host processes a
TX-success alert by latching it. It still waits at least one second from that
TX-success point before issuing the next ping. Any controller-error, queue
overflow, retry, bus-off, timeout, or unexpected frame halts an active
BenchPing run. BenchPong fault-latches too, so neither role keeps sending after
controller/TX faults. Some faults require board reset; otherwise the operator
must explicitly start a new BenchPing run.

## What it proves and does not prove

It proves board flashing/boot, selected GPIO routing, transceiver wiring,
termination/bitrate compatibility, and basic two-way Classic-CAN ACK behavior.

It does not prove Cansim contracts, serial gateway safety, motor behavior,
CAN FD, timestamps, high-rate capture, arbitration/load, electrical faults, or
bus-off recovery.
