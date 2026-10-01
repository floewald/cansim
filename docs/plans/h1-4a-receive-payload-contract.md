# H1.4a receive-side gateway payload contract

**Status:** Proposed deep-lane checkpoint on branch
`codex/h1-4-gateway-payload-contract`; no firmware or serial implementation
exists yet.

## Immediate outcome

Specify and host-test the first ESP32 gateway's **receive-only** device payloads
inside the already implemented v1 COBS/CRC envelope. A serial adapter can then
map validated capability and incoming event messages to typed physical facts.

This checkpoint deliberately does not implement a serial port, TWAI access,
arming, a lease, a queue, Apply/Stop, or a transmit packet parser.

## Fixed H1.4a packet direction

| Envelope type | Direction | Request ID | Payload rule |
| --- | --- | --- | --- |
| `0x01` capability request | host → gateway | nonzero | Empty. The request ID selects the matching report. |
| `0x02` capability report | gateway → host | same nonzero ID | Gateway metadata followed by one fixed Classic-CAN capability body. |
| `0x03` gateway event | gateway → host | zero | Gateway metadata followed by one typed observed/loss/controller/health body. |
| `0x10`, `0x11` TX envelopes | either | — | Out of scope for H1.4a; the receive-only firmware rejects/ignores them without CAN effect. |

The adapter/channel are host-selected context, never payload fields. This
prevents a connected device from selecting a different host adapter/channel
through bytes it sends.

## Gateway metadata prefix

Every report/event payload begins with exactly 33 little-endian bytes:

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 8 | gateway boot ID (`u64`) |
| 8 | 8 | configuration epoch (`u64`) |
| 16 | 8 | per-boot gateway stream sequence (`u64`) |
| 24 | 8 | gateway monotonic device time in µs (`u64`) |
| 32 | 1 | timestamp provenance: `0` software receive, `1` hardware capture |

The host supplies its own receipt time on ingress. Neither timestamp is a
wall-clock or CAN-wire-time claim.

## H1 Classic-CAN payload bodies

The stable H1.4a bodies are intentionally the same *shape* as the prior fake
fixture, but this document—not that fixture—becomes the firmware requirement.

- Capability body: nominal bitrate `u32` LE then flags `u8`: bit 0 Classic CAN,
  bit 1 CAN FD; all remaining bits zero. H1 accepts only 500,000 bit/s with
  Classic set and FD clear.
- Observed Classic event (`kind=1`): capture point (`0` bus capture, `1` local
  TX echo), standard identifier `u16` LE, DLC `u8` (`0..=8`), then exact data
  bytes. No extended, remote, FD, or synthetic virtual capture point.
- Gateway health (`kind=3`): `0` Ready, `1` Degraded, `2` Faulted.
- Controller state (`kind=5`): `0` Stopped, `1` Running, `2` ErrorPassive,
  `3` BusOff.
- Gateway loss (`kind=6`): quantity tag `0` plus positive `u32` exact count,
  or tag `1` plus four zero bytes for unknown. Counts gateway event-stream
  positions, never CAN frames.

Unknown kind/value, invalid reserved bits, invalid DLC/length, wrong request
correlation, or metadata/body mismatch becomes a typed host protocol fault and
has no CAN/TX effect.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Firmware and host share an exact receive-only byte grammar. | Rust and portable-C golden vectors for capability/report/event bodies. | Valid envelope with an invalid body has no typed CAN fact. | USB driver behavior. |
| Source/timing identity is retained. | Host adapter contract test checks boot/config/sequence/device provenance plus independent host time. | Device packet cannot override host adapter/channel. | ESP32 timestamp precision. |
| Receive-only remains non-actuating. | Firmware parser test rejects `0x10`/`0x11`; host test has no write API. | A valid TX envelope cannot reach TWAI. | H1.4b scoped arm/grant/queue behavior. |

## Checkpoints

1. Review this payload contract specifically for parser ambiguity, source
   provenance, and accidentally widening the TX boundary.
2. Implement a separate `GatewayDevicePayloadV1` codec in Rust plus exact
   negative tests; do not modify the fake fixture grammar implicitly.
3. Port the same codec and golden vectors to `h1-portable-cores`; firmware
   wrapper remains TX-disarmed and serial receive-only.
4. Add OS serial ingress as a separate adapter checkpoint, still receive-only.
5. Only then design H1.4b's distinct arm/grant/audit/TX payloads and controller
   queue semantics.

## Non-claims / handoff

No packet in this checkpoint authorizes physical transmission. The next focused
implementation command after review is a new Rust codec contract test, not an
ESP32 build or flash command.
