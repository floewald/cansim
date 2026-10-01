# H1.4a receive-side gateway payload contract

**Status:** Reviewed deep-lane checkpoint on branch
`codex/h1-4-gateway-payload-contract`; no firmware or serial implementation
exists yet. The targeted adversarial review is recorded below and its P1
guardrails are incorporated before codec work starts.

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

Only one correlated capability request may be outstanding. The host retries or
times out at the serial-session layer; a late, duplicate, zero-ID, or
wrong-ID report is protocol/session evidence, not a usable capability. No
gateway event establishes a usable scope before a valid correlated report.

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

For the fixed original-ESP32/TWAI H1 profile, firmware emits only provenance
`0` (`SoftwareReceive`) immediately after `twai_receive` returns. Provenance
`1` is reserved for a future, explicitly capable adapter and is malformed for
this profile; it must not be used to overstate ESP32 timing quality.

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

## Primary protocol lane and developer diagnostics lane

The USB/UART0 connection is COBS/CRC protocol bytes only. The H1 protocol image
does not send `ESP_LOG` text there. Boot-ROM reset noise is tolerated by stream
resynchronization and capability retry, but normal application log text is not
part of this interface.

An optional TTL UART may emit non-blocking developer diagnostics on separate
pins. It is output-only, can drop text, and must never become an alternate
command, arm, or TX path. Cansim owns the protocol port; a terminal monitor
must not attach to it concurrently.

Structured product diagnostics are a later optional binary feature, not raw
text. They use bounded numeric `{severity, code, integer parameters}` values;
host software owns human-readable descriptions. Their schema/version is
declared by a capability feature bit before a gateway emits such events.

## Backpressure, loss, and compatibility rules

The future firmware keeps independent bounded capacity in this priority order:

1. CAN observations, controller state, explicit loss, and (in H1.4b) TX
   lifecycle/audit evidence.
2. Capability/session/protocol responses.
3. Rate-limited structured diagnostics.

Diagnostics may be discarded first. That increments a distinct diagnostic-loss
counter and later produces typed health/diagnostic evidence; it must never
delay or silently consume CAN-evidence capacity. Gateway stream sequence is
assigned only when a fact is admitted to the outgoing evidence stream, so a
discarded diagnostic does not fabricate a CAN/loss sequence gap. The H1.4b
control-request queue is separately bounded so malformed/excessive host input
cannot starve receive evidence.

The envelope's major version is incompatible. A later gateway that also
supports v1.0 replies in the negotiated v1.0 baseline. Optional capabilities
are declared in the correlated capability response. Unknown optional event
kinds are retained as protocol evidence or rejected without CAN effect; they
never become an inferred CAN frame. Variable diagnostic payloads require their
own feature/version rule and fixed maximum body size.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Firmware and host share an exact receive-only byte grammar. | Rust and portable-C golden vectors for capability/report/event bodies. | Valid envelope with an invalid body has no typed CAN fact. | USB driver behavior. |
| Source/timing identity is retained. | Host adapter contract test checks boot/config/sequence/device provenance plus independent host time. | Device packet cannot override host adapter/channel. | ESP32 timestamp precision. |
| Receive-only remains non-actuating. | Firmware parser test rejects `0x10`/`0x11`; host has only capability-request serial egress, not CAN/TX write API. | A valid TX envelope cannot reach TWAI. | H1.4b scoped arm/grant/queue behavior. |
| Protocol bytes and developer logs cannot corrupt each other. | Firmware configuration/source test proves USB/UART0 has no application log sink; a TTL diagnostic configuration is output-only. | A reset/noise fragment recovers at the next delimiter and correlated capability retry. | Physical USB reconnect behavior. |
| Low-priority diagnostics cannot hide CAN evidence. | Bounded queue test drops diagnostics first and reports their own loss/health counter. | Saturated diagnostic capacity cannot consume an observation slot. | Sustained representative bus load. |

## Checkpoints

1. Implement a separate `GatewayDevicePayloadV1` codec in Rust plus exact
   negative tests; do not modify the fake fixture grammar implicitly.
2. Port the same codec and golden vectors to `h1-portable-cores`; firmware
   wrapper remains TX-disarmed and serial receive-only.
3. Implement ESP receive-only firmware with USB protocol isolation, bounded
   queue policy, and explicit loss facts.
4. Add OS serial ingress as a separate adapter checkpoint, still receive-only.
5. Only then design H1.4b's distinct arm/grant/audit/TX payloads and controller
   queue semantics.

The device-side wrapper sequence, binary-console isolation, and bounded
receive-evidence queue acceptance checks are expanded in the planned
[H1.4a firmware receive wrapper](h1-4a-firmware-receive-wrapper.md).

## Non-claims / handoff

No packet in this checkpoint authorizes physical transmission. The next focused
implementation command after review is a new Rust codec contract test, not an
ESP32 build or flash command.
