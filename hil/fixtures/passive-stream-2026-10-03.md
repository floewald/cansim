# Incremental passive ESP recording and offline reopen — 2026-10-03

## Scope

Five-second, receive-only capture from the already running isolated ESP bench.
Gateway `/dev/cu.usbserial-0001`, adapter 1 / channel 0; the ECU was present as
`/dev/cu.usbserial-6` but its port stayed unopened. Both ports were listed and
no serial owner was reported before capture. No Arm, target, Disarm, flashing,
controller reconfiguration or actuator operation was performed. The only
outbound serial packets were capability requests.

Host base revision: `ef480bd`, with the pending `codex/passive-stream-capture`
changes. Boards were not reflashed; firmware build identity and wiring were not
independently reverified. The capability report identified Classic CAN,
500000 bit/s, no FD, boot `2100384423`, configuration 1.

## Commands and evidence

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 --duration-ms 5000 \
  --record target/cansim/esp-stream-2026-10-03-01 --recording-id 2026100303

cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/esp-stream-2026-10-03-01 --limit 256
```

The new path writes/read-backs/file-syncs each accepted typed fact during intake.
Serial closed before explicit finalization. Offline inspection reopened the
private artifact without opening hardware and returned all 62 verified facts.

| Evidence | Observed value |
| --- | --- |
| Structural disposition | Finalized, 62 facts, final local sequence 62 |
| Source retention completeness | Unknown; not stored in stream-v1 |
| Capability requests / reports | 2 requests, 1 valid report |
| Early protocol faults | 7 `CorruptPacket` facts before the capability report |
| CAN observations | 54: 45 standard `0x101` status, 9 standard `0x102` heartbeat |
| Reported host loss facts | None in this retained recording; not proof of a complete bus capture |
| Historical fixture values | actual=500 / target=500 ticks; not measured shaft position or live freshness |

Capability was local fact 8, gateway stream sequence 921018, software-receive
device time 76761764810 µs, host receipt 552158 µs. The last frame was fact 62,
stream sequence 921072, device time 76766204179 µs, host receipt 4991291 µs.
One bounded capability-only retry was exercised; the observed startup faults
remain visible. No root cause or permanent handshake repair is established.

Manifest SHA-256 for local identification:

```text
77cacb4649e331342587946e49d1dd2a323dfad54be242477d528e6e1634cb83
```

Full recording and capture/inspection logs remain ignored under `target/cansim/`;
this file is a factual summary, not a committed raw trace. Do not overwrite the
artifact when repeating the [getting-started commands](../../docs/user-guide/demo-getting-started.md).

## Verdict and limits

**Passed:** finite low-rate receive → incremental local storage → explicit finish
→ offline raw inspection and fixture projection on the connected bench.
Deterministic host tests separately prove per-fact reopen before finish, failure
latching, prefix recovery, source loss and cursor behavior. Full `cargo xtask check`
passed before this HIL run; documentation checks cover the added run summary.

**Open:** H3b startup/handshake investigation, continuous high-rate capture,
operator recording controls, canonical recording-health diagnostics, command/audit
export, native live-chart workflow and physical servo motion. No process-kill,
power-loss, disk-full or overload experiment was performed on hardware. File
sync/finalization does not establish universal durability or source completeness.
