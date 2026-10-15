# Recording-derived warm-attach prefix — v1

[Byte selections](warm-attach-2026-10-15-prefix.hex) from the Cansim-owned isolated
[paired bench capture](warm-attach-cli-2026-10-15.md). The operator authorized
recording-derived regression fixtures on 2026-10-15. These are original bytes,
not regenerated producer vectors. Only the tiny selections are promoted; no
port/path header, personal data, full diagnostic log or waveform is committed.
Boot, configuration, sequence and device times are unmodified bench metadata,
not anonymized identifiers or firmware build attestation.

## Source and extraction

Local ignored originals:
`hil/artifacts/logic-analyser/2026-10-15/warm-attach-kgE61P/`.
Source checkout `f1a5895`; loaded firmware identity unknown. Gateway/ECU are
ESP32 boards on an isolated Classic CAN 500000 bit/s bench with common ground
and termination, servo absent. The analyser sampled four digital pins at
8 MHz: gateway UART TX0/RX0, ECU CTX and gateway CRX. UART is 115200, 8N1,
LSB-first, non-inverted. See the linked receipt for ownership/preflight and
the distinction between CAN observations and serial transport evidence.

Original SHA-256 values (full files remain local):

```text
host.diag   74f1b2b8dbd791e451c4e958403eb0530537c6d43670152a5329801e11eda0ff
waveform.sr cb3ae1e4caf53a39b3cccd5974cafd50842ba120538f0f187b64c95baf36ae92
```

The `.hex` header versions the selection format. Each remaining non-comment
line is `label hexadecimal-bytes`; row labels retain original I/O call numbers.

| Selection | Original location / clock | Meaning |
| --- | --- | --- |
| `write.1` | Diagnostic call 1, start/end 7/24 µs | Exact 16-byte capability request, correlation ID 1. |
| `read.3`, `read.4` | Calls 3/4, 2341–3207 / 9485–9504 µs | 1 + 53 bytes: complete capability, sequence 422263. |
| `read.6`, `read.7` | Calls 6/7, 66927–73419 / 79696–79708 µs | 1 + 61 bytes: complete standard Classic data observation `0x101`, payload `00 00 00 00 04 fb 64 00`, sequence 422264. |
| `pin.pre_request` | UART TX decoded data spans, samples 83528581–83571497 | Earlier 62-byte observation, sequence 422262; not in host intake. |

Diagnostic times are monotonic microseconds from wrapper creation, not the
application's receipt epoch. Pin sample indices have their own 8 MHz origin;
they describe decoded data spans, not wall-clock or complete UART framing
boundaries. The request's first decoded data span starts at sample 83755226.
Match pin/host bytes rather than subtracting unlike clocks. Tests supply named
synthetic receipt clocks; original device timestamps remain encoded unchanged.

Recreate the host selections by splitting each successful call line of
`host.diag` into six whitespace fields, selecting call numbers 1/3/4/6/7,
and taking exactly the successful byte count from the hexadecimal final field.
The pin selection is the last complete zero-delimited packet before the request
in the offline `uart-annotations.txt` TX-data byte stream. Original COBS/header/
CRC-32C envelopes are unchanged. Flush call 2, timeout call 5 and the rest of
both captures are deliberately omitted; this is not a complete I/O replay.

## Expected regressions and limits

The [composition tests](../../crates/cansim-application/tests/gateway_startup_composition_contract.rs)
replay original successful read boundaries and rechunk them at widths 1/7/256.
Expected: capability then CAN observation, boot 3833502257/configuration 1,
sequences 422263/422264, no invented startup fault or loss for earlier history.

A separate **derived ordering scenario** prepends `pin.pre_request` to these
host bytes. It must retain `EventBeforeCapabilities` before the same healthy
tail. This concatenation was **not** the original host intake and is not a
recording of the historical failure. The existing actual-C synthetic scenario
separately verifies the application's Arm/Move fault latch and zero writes.

This fixture does not repair startup, attest firmware, prove analogue margins,
bus completeness, UART timing tolerance, durability, live UI, or TX/servo
operation. It does not establish the cause of older malformed-byte incidents.
