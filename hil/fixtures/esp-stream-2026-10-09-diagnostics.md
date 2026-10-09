# Passive ESP diagnostic verification — 2026-10-09

## Scope

Branch `codex/gateway-startup-diagnostics`, based on `e63f3d4`, with the
working-tree host reason-classification/persistence change. Firmware unchanged.
Gateway `/dev/cu.usbserial-0001`; ECU `/dev/cu.usbserial-6`; both ports present
and no owner found in the preflight. Roles use the user's bench assignments,
not the duplicate USB descriptor serial numbers.

One five-second receive-only run; no flash, Arm, target, Disarm or CAN TX
request. The first local attempt (`diagnostics-01`, ID 10902) failed to open
the port under sandbox permissions and left an unfinalized artifact. It did
not exchange hardware packets. The subsequent permission-enabled run used a
new destination; no failed artifact was overwritten or deleted.

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 --duration-ms 5000 --record target/cansim/esp-stream-2026-10-09-diagnostics-02 --recording-id 10903
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 --input target/cansim/esp-stream-2026-10-09-diagnostics-02 --limit 1
```

Both completed with exit 0. Offline inspection opened no serial port.

## Evidence

- Finalized 61 facts: one capability, 60 Classic data CAN observations.
- One capability request, **no retry**; zero diagnostic concerns.
- TX acceptance/terminal counts both zero; CAN commands unavailable in this path.
- Scope: adapter 1, channel 0, boot 3776699135, configuration 1.
- Classic CAN 500000 bit/s, CAN FD unsupported.
- Capability raw #1: gateway sequence 984827, software device receive time
  91935958300 µs, host receipt 7075 µs.
- Historical fixture actual/target 0/0 ticks. This is simulated plant position,
  not servo shaft measurement or live freshness.
- Firmware build/full authority audit unavailable; source retention unknown.

Local recording remains under ignored `target/`. SHA-256:

```text
physical_stream_header.v1   a3f0a3af1837acfcd8336f13ba5752e47442f2a1771c4f573c1d05acd4c4e3bc
physical_stream_manifest.v1 e63d6dc10e77ed99e7050b35db6cbab151ac10ba45f069f27584969562cb8839
```

## Limits and next check

This run did **not** reproduce the eight earlier startup faults. It cannot
identify their cause or prove the missing-first-reply issue fixed. New reason
classification is proved by deterministic encoded-packet tests, not by a
fault-free HIL run. Keep the [earlier evidence](esp-stream-2026-10-09-basic.md)
unchanged. Do not repeat until a clean result is obtained: the next useful
investigation adds bounded raw ingress and capability-write/retry evidence.
