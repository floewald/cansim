# Live ESP receive checkpoint — 2026-10-04

## Scope

User identified gateway `/dev/cu.usbserial-0001` and ECU
`/dev/cu.usbserial-6`. Port enumeration confirmed both USB-UART devices. No
serial reader held either port before the check. Only the gateway was opened;
the ECU USB port remained unopened.

Revision: `8b1e504` on `codex/live-esp-receive-evidence`, clean before capture.
No firmware was flashed, no Arm/Disarm was sent and no CAN command was issued.
The application wrote one receive-side capability request.

## Commands and results

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 5000 \
  --snapshot target/cansim/esp-live-tracking-2026-10-04-01 --recording-id 1

cargo run --quiet --locked -p cansim-cli -- inspect physical-snapshot-v1 \
  --input target/cansim/esp-live-tracking-2026-10-04-01 --limit 5
```

The initial sandboxed serial open was refused by the OS; the authorized
hardware-access run succeeded. This was a host permission issue, not a CAN
fault. The snapshot is ignored local evidence; the Markdown run record is
tracked. Export completed after serial close, then offline inspection opened
no device.

| Observation | Result |
| --- | --- |
| Source | Adapter 1, channel 0, boot 902188828, configuration 1 |
| Capability | 500000 bit/s, Classic supported, FD unsupported |
| Five-second retained intake | 61 facts: 1 capability report, 60 CAN observations |
| Retention refusal | None reported |
| Observed standard Classic data IDs | `0x101` status and `0x102` heartbeat |
| Decoded fixture position | Actual 0 ticks, target 0 ticks |
| Offline artifact | Finalized, final sequence 61, 61 facts; first page returns 5 and reports more |
| Fault/loss facts in this prefix | None retained |

Example status payload: `0x101 [00 00 00 00 04 05 64 00]`. Subsequent status
and heartbeat counters changed while position/target remained zero. A flat
position chart at zero is therefore expected without a target command.

## Proven and still open

This proves passive real CAN reception through the selected gateway, exact
motor-status decoding and local snapshot/offline reopen for this short run.
It does not prove complete bus capture, CAN FD hardware, measured shaft
position, native desktop polling/rendering, transmit, continuous recording,
long-duration operation or high-rate performance.

The native desktop process was already running, but its development executable
was not selectable through the available native UI automation. Operator
walkthrough remains necessary: connect only the H2 gateway in Operate, inspect
capability, increasing retained frame count, raw `0x101`/`0x102` and chart
samples. Leave Arm untouched until receive-only UI verification is complete.
