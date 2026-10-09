# H1 portable firmware cores

These are the host-testable C cores for the first Cansim-connected, isolated
ESP32 motor bench. They are intentionally separate from the completed H0
ping/pong electrical tracer and contain **no** ESP-IDF, USB, serial port, TWAI
controller, GPIO, flash, or CAN-transmit code.

## Contents

- `h1_gateway_core`: bounded COBS/CRC-32C v1 envelope validation plus the
  fixed Classic-CAN-only capability profile. It accepts only an empty,
  nonzero-ID capability request and can construct the matching fixed H1.4a
  capability report, standard Classic-CAN observation, controller state,
  gateway health, or exact/unknown loss payload. It boots application-TX-
  disarmed; a valid `TxRequest` is classified as rejected and cannot become a
  queue or CAN action. There is deliberately no arbitrary `arm()` API. H1.4b
  must add the verified scoped-grant and atomic controller-enqueue boundary.
- `h1_gateway_payload` also has a host-tested **H2 vocabulary** for the fixed
  arm / one `MoveTo` / disarm tracer and its correlated grant, controller
  acceptance, and terminal-result packets. `h1_gateway_tx_session` grants one
  parsed target until its exact expiry or disarm. These are portable policy and
  evidence builders only: the receive-only runtime does not invoke them, and
  they do not open a queue or transmit CAN.
- `h1_gateway_packet_stream_t`: a bounded byte-at-a-time delimiter scanner for
  the primary protocol lane. It accepts fragmented or concatenated packets and
  discards a malformed/oversize fragment only until its next delimiter. It is
  still a portable byte parser, not a UART driver or a command/CAN path.
- `h1_motor_ecu_core`: exact `motor-target-v1` command decoder, 10 ms
  target-following plant, 100 ms status intent, and 500 ms heartbeat intent.
  Its output values are **frame intents**, not physical transmission. The ECU
  is therefore testable without a CAN driver; a later adapter owns controller
  sends and any error/loss behavior.

The gateway's first host vector is byte-identical to [gateway packet v1]
(../../../docs/architecture/gateway-packet-v1.md): it includes COBS, CRC-32C,
little-endian fields, an embedded zero, and the delimiter. The C test also
uses the `motor-target-v1` documented example: target `725` followed by 100 ms
produces status `0a 00 d5 02 03 00 64 00`; the first heartbeat at 500 ms is
`01 00`. The H1.4a Rust and C tests also fix the same 33-byte metadata prefix
and Classic capability/observation bodies. There is no known C↔Rust
discrepancy for these vectors.

## Host tests

From the repository root:

```text
cmake -S hil/firmware/h1-portable-cores -B hil/firmware/h1-portable-cores/build-host
cmake --build hil/firmware/h1-portable-cores/build-host
ctest --test-dir hil/firmware/h1-portable-cores/build-host --output-on-failure
```

The generated `build-host/` directory is ignored. These tests are a required
precondition for later H1 firmware work, but they do not prove C firmware,
serial delivery, controller queue clearing, CAN acknowledgement, timestamps,
or physical behavior.
