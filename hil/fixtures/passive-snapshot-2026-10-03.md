# Passive ESP snapshot and offline reopen — 2026-10-03

## Scope

User-requested passive capture from the already running isolated two-ESP bench.
Selected gateway `/dev/cu.usbserial-0001`, adapter 1 / channel 0; ECU port was
also present as `/dev/cu.usbserial-6` but was not opened. No concurrent gateway
reader was listed before reception. No Arm, target, Disarm, controller setting,
flash or actuator operation was performed. Only capability requests were sent.

Host base revision was `c5c8eab`, with the pending
`codex/passive-esp-trace-snapshot` checkpoint. The boards were not reflashed;
their firmware build identity and wiring were not independently reverified.
The successful capability report identified Classic CAN at 500000 bit/s,
no FD, boot `2100384423`, configuration 1. See the earlier
[H2 loop record](h2-guarded-target-2026-10-02.md) for the bench's prior evidence.

## Saved runs

Both requested five seconds. The receive CLI closed serial before invoking
the existing private physical snapshot writer. Offline inspection validated
the artifact and rebuilt the application projection; no serial was opened.

| Run | Local artifact under `target/cansim/` | Recording ID | Retained evidence | Offline result |
| --- | --- | --- | --- | --- |
| 01, before retry addition | `esp-passive-2026-10-03-01` | 2026100301 | 62 protocol faults; no capability or CAN frame facts. | Finalized artifact, source not exhausted; historical fixture status unavailable. This is a failed handshake observation, not successful bus capture. |
| 02, after retry addition | `esp-passive-2026-10-03-02` | 2026100302 | 1 early protocol fault, 1 capability report, 59 observed CAN frames (`0x101` status / `0x102` heartbeat). | Finalized artifact, source not exhausted; historical actual=500 / target=500 ticks. Only one capability request was needed. |

The second capability was raw fact 2, stream sequence 839366, device time
69957362577 µs with `SoftwareReceive` provenance, host receipt 12060 µs.
Early faults remain raw facts rather than being hidden when capture succeeds.
No root cause of the missing first-run reply is established. The second run
did not exercise the new retry on hardware; bounded retry and fragmented-reply
preservation have deterministic host tests.

Manifest SHA-256 for local artifact identification:

```text
01 f8d772bf45102d96ddf56cc076acf0372655ef2903f285b0948c0c76832f6ceb
02 733b3affa9885a8e0af8d694ef623dd8f33d8913d53e47fe98592ae3b698e1bf
```

## Verdict and limits

**Passed:** finite passive reception, preserved typed fault/frame evidence,
post-run private export and offline reopen/fixture projection. Both local
artifacts are ignored by Git; this file is a summary, not a committed trace.
Use the [demo commands](../../docs/user-guide/demo-getting-started.md) to inspect
run 02 or make a new capture without overwriting either artifact.

**Open:** intermittent handshake root cause, durable recording during capture,
continuous/high-rate capture, recorded command/audit correlation, native UI
operation and physical servo motion. Finalization is local writer completion,
not complete bus capture; fixture position is not measured shaft position.
