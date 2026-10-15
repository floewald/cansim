# Gateway v2 receive-evidence payloads — R1–R4

Pure adapter-edge grammar inside the [2.0 envelope](gateway-packet-v2.md),
separate from [session control](gateway-session-payload-v2.md) and live admission.
This fixes the receive-evidence subset of V2.1; [guarded TX grammar](gateway-tx-payload-v2.md)
is separate. No existing runtime selects these codecs.

## R1 — identity and exact layout

All integers are little-endian, with no padding/trailing bytes. Envelope type
is Evidence `0x03`, request ID exactly zero. Every message starts with this
57-byte metadata record:

| Offset | Field |
| --- | --- |
| 0 | boot `u64`, opaque including zero |
| 8 | positive capture epoch `u64` |
| 16 | attempt nonce `[16]`, at least one nonzero byte |
| 32 | configuration epoch `u64`, opaque including zero |
| 40 | per-boot stream sequence `u64` |
| 48 | device time µs `u64` |
| 56 | timestamp provenance `u8` exactly zero: software observation time, not CAN-wire/hardware timing |

Boot/epoch/nonce form the same Identity as session control. No adapter/channel
or host receipt clock can be supplied by the peer. Sequence/time MAX values
are representable; decoding does not increment, compare, wrap or infer elapsed
time. The later owner validates scope, ordering and current readiness. Old
session identities remain distinguishable; grammar does not label them current.

## R2 — receive bodies

Body follows metadata and starts with one tag. These are raw evidence, not
decoded motor signals, live freshness or authority grants.

| Tag | Remaining body / total payload bytes |
| --- | --- |
| `1` Frame | capture point `u8`, flags `u8`, identifier `u32`, DLC `u8`, data / 65–73 |
| `2` Capabilities | positive nominal bitrate `u32`, capability flags `u8` exactly `1` (Classic only) / 63 |
| `3` Health | state `u8`: `0` Ready, `1` Degraded, `2` Faulted / 59 |
| `5` Controller | state `u8`: `0` Stopped, `1` Running, `2` ErrorPassive, `3` BusOff / 59 |
| `6` Loss | quantity tag `u8`, count `u32`, reason `u8` / 64 |

Frame capture points: `0` adapter bus capture, `1` local transmit echo. Echo
is not another physical bus observation or a controller/ECU acknowledgement.
Flags: bit 0 extended identifier, bit 1 remote frame; other bits rejected.
Standard IDs are at most `0x7ff`, extended at most `0x1fffffff`, even when the
numeric value fits in 11 bits. DLC is 0–8. Data frames carry exactly DLC bytes;
remote frames carry no data, independently of requested DLC. No FD fallback,
bitrate-switch flag, remote padding or uninterpreted unsupported frame is allowed.
Supporting a Classic wire form here does not establish firmware/HIL support.

Loss quantity `0` means Unknown and requires count zero; `1` means Exact and
requires a positive count. Reasons: `0` controller receive overflow, `1` gateway
egress queue overflow. Count describes omitted source observations/events at
that boundary, not an inferred sequence gap, UI eviction or disk loss. Unknown
never becomes exact zero. A runtime must keep the real reason/count knowledge;
neither codec generates loss or repairs a sequence horizon.

## R3 — strict, bounded and side-effect free

Both directions validate the same rules. Public C fields and Rust mutable
records are rechecked on encode. C stages its output so invalid input leaves
the caller's output unchanged; enum values are checked before byte narrowing.
Every truncation, trailing byte, unknown tag, reserved flag, invalid identity,
provenance, frame, count or state is refused. Control/TX packet types cannot
become receive evidence. Largest payload is 73 of the envelope's 114 bytes.

No I/O, queue, timer, grant, controller call, canonical-event mapping or session
state is added. Fixed-size C buffers and bounded Rust packet/frame values do
not prove representative throughput or serial deadlines.

## R4 — composition and limits

Shared synthetic C-produced framed vectors are decoded/re-encoded by Rust,
including fragmentation, same-number standard/extended and data/remote near
misses, exact/unknown loss and distinct session identities. See the
[slice plan](../plans/gateway-v2-evidence-payloads.md) for evidence.
These are not recordings or wire measurements. The later owner must preserve
bootstrap/raw bytes, attach its own receipt clock and validate Ready/session/
sequence before mapping these values into current canonical physical facts.
Health Ready or a capability report must never establish a capture session,
clear a fault latch or arm a transmitter.
