# Session-v2 guarded gateway profile

This **opt-in** image joins the existing portable v2 capture
runtime and one-use motor-target policy to the ESP32 UART/TWAI adapters. It is
not a receive-only image, a generic CAN transmitter or a new default.
The explicit native guarded-v2 monitor uses this profile; legacy H2 remains
separate and incompatible. Do not flash merely to fix a disabled Arm button.
The headless audited host/background path
has one [physical acceptance receipt](../fixtures/session-v2-guarded-2026-10-17.md).
Native software integration exists; its physical acceptance remains pending.
The optional powered-servo preflight/neutral controls are software preparation,
not servo proof or permission to build/flash an image without fresh preflight.

## Prepare without hardware

```sh
hil/firmware/tools/h1ctl host-test
```

This compiles the real guarded platform step and enqueue implementation with
fake external SDK I/O, alongside the real portable runtime. It checks scoped
Start/Arm/target/results/Disarm/Stop, expiry at dispatch, stale/conflicting
alerts, source failure, enqueue refusal, exact payload and no implicit retry.
It is not a physical CAN test. Profile-macro and stubbed manifest tests refuse
mixed RX/v1-H2/fault images, wrong role and tampered/missing image evidence.

For a source-bound build only, use a clean tracked checkout of the reviewed
revision, the pinned ESP-IDF and the existing ignored **observed gateway**
board configuration, following the [firmware guide](../firmware/README.md):

```sh
hil/firmware/tools/h1ctl v2-guarded-build --role gateway
```

This uses `build-session-v2-guarded`, with `profile=session-v2-guarded` in its
own manifest. A physical/RX-v2/legacy-H2/fault manifest cannot substitute.
Build does not flash or open serial. Changing source revisions invalidates an
old manifest for flashing; do not silently rebuild or substitute an image.
The separately named `v2-guarded-flash` command consumes only a verified matching
manifest; it still requires a freshly confirmed role/port, isolated wiring,
termination/shared ground, actuator-power state, serial ownership and explicit
operator approval. **No new flash/control attempt is authorized by this guide.**

## Controller semantics

A separate [Source-fault test profile](session-v2-source-fault.md) prepares a
startup software-failure experiment. Its `v2-source-fault-*` commands/manifests
cannot substitute for the normal image; it has no application enqueue.
Preparation does not authorize its flash or change normal defaults.

- Classic CAN 500000 bit/s; UART0 binary 115200 8N1. App/bootloader logs remain
  disabled. No v1 fallback. Connect/capture Ready are not transmit permission.
- The guarded runtime alone validates scoped Arm, a nonzero one-use grant,
  expiry and an enabled standard Classic `0x100`, DLC3 target in 0–1000 ticks.
  No raw CAN ID/payload or periodic sender is exposed.
- The new profile uses **single-shot** controller transmission. The legacy H2
  adapter still uses its original automatic retransmission behavior. Arbitration
  loss or missing acknowledgement is not automatically retried by this tracer.
- The software TX queue is disabled; only the immediate controller slot is
  used. In pinned ESP-IDF `twai.c`, queue submission can return an error after
  copying a frame during a bus-off race. Avoiding that queue preserves the
  runtime callback rule: false means definitely not accepted. Zero software
  queue slots alone does **not** make this profile receive-only.
- Alerts are consumed before UART admission and again immediately before
  dispatch. An old success cannot complete a newly queued target. Only one
  live controller ID exists. Final expiry uses newly sampled device time.
- Unambiguous TX_SUCCESS maps to controller-reported success; TX_FAILED maps
  to controller error, not a guessed specific bus cause. Neither proves ECU
  processing, observed position or measured shaft movement.
- Timeout reading alerts means idle. Read failure, bus/reset/error/overflow or
  contradictory terminals retain Unknown for live controller work if evidence
  capacity permits, invalidate permission and latch source failure. Unsent
  packets remain in device memory; the failed source closes UART evidence
  writes, so **Unknown is not claimed delivered**. The host may see missing
  evidence/Stop timeout. No automatic reset, recovery or clean Stop is invented.
- The software-only diagnostic repair permits passive Discover/Failed after
  the first Source failure through one separate fixed slot and the same UART
  owner. It cannot deliver frozen Unknown/evidence or accept any capture/control
  request. Non-source faults and any uncertain diagnostic write remain silent;
  repeated faults never reopen the writer. The host explicitly reports Failed,
  retains the reply and sends no Start. See the [contract](../../docs/architecture/gateway-session-v2.md#guarded-source-fault-visibility).
  Its [newly flashed image passes healthy receive/store acceptance](../fixtures/guarded-discovery-repair-2026-10-18.md),
  not an on-device source-fault exercise or diagnosis of the earlier live cause.
- Stop waits for explicit known terminal evidence while work is outstanding.
  Disarm only revokes gateway permission; neither it nor resource closure
  stops an actuator output or proves a safe physical state.

The loop bounds each UART/RX/outbox pass; it does not establish high-load
progress, losslessness, total UART/OS deadlines or power-loss durability. Its
source-bound manifest is deployment evidence, not authenticated device identity
or a capability certificate. See the [slice plan](../../docs/plans/guarded-v2-esp-profile.md)
for actual checks and pending acceptance. Hardware actions always use the
[safety contract](../../docs/safety/physical-bus-and-automation.md).
