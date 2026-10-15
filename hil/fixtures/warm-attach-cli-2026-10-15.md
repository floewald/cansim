# Paired warm-attach baseline — 2026-10-15

One operator-authorized receive-only attempt at source `f1a5895`, before any
startup repair. Operator reconfirmed gateway `0001`, ECU `6`, unchanged isolated
wiring/shared ground/termination and four probes, servo absent. PulseView was
quit; no serial owners were reported. No Arm, target, intentional reset, flash
or ECU serial open. Loaded firmware build identity remains unattested.

Local originals, exact commands, hashes and derivation:
`hil/artifacts/logic-analyser/2026-10-15/warm-attach-kgE61P/`.
They remain ignored/private; no full diagnostic log or waveform is promoted.
The later operator-approved [194-byte regression selection](warm-attach-2026-10-15-prefix.md)
keeps the original successful host prefix separate from a derived fault scenario.

## Evidence

- CLI analyser: target USB 1.4 only, four channels, 160 M samples at 8 MHz =
  20 seconds. Native reopen verifies count/rate; acquisition exits 0 normally.
- Gateway was already streaming: 126 complete UART packets precede the host
  capability request at analyser sample 83755226 (~10.4694 seconds).
- Whole pin capture: 241 complete COBS/header/CRC-32C-valid packets, gateway
  sequences 422137..422377 contiguous; one capability and 240 Classic observations.
- One capability request/no retries. All 3535 retained host-read bytes match a
  unique contiguous gateway-pin slice; all 16 host-write bytes match request-pin
  bytes. Independent clocks aligned by byte sequences, not timestamp subtraction.
- Host: capability first at sequence 422263, then 48 status + 9 heartbeat frames;
  last complete sequence 422320. Same boot 3833502257/configuration 1 as before.
  No sequence gap or startup fault in retained complete packets; exit 0.
- Diagnostic prefix: 175 calls, 3551 bytes, truncation None, export finished.
  Final read contains an incomplete next-packet fragment; completed export is
  not complete final-packet or bus retention. Polled console rows are not totals.
- CAN decoder on gateway CRX: 200 status/40 heartbeat IDs, 240 ACK/EOF annotations,
  no NACK/warnings. CAN CRC-15 not independently verified; D2 CTX retained raw.
- Serial/analyser resources released afterwards. No repeat to seek a failure.

## Non-claims and return point

This verifies one clean warm attachment and pin/host agreement for its retained
slice, not a startup repair, complete bus history, native UI, durability/load,
firmware identity, transmit authority or actuator movement. Digital annotations
do not establish analogue margins; serial-open settings/flush precede the host
byte wrapper. Older startup/malformed-byte incidents remain unresolved.

Continue with the fresh-session/refresh contract and actual producer/consumer
regression. Do not reorder old evidence or suppress faults speculatively. The
[separate reset/startup case](../docs/startup-verification-checklist.md#b--fresh-gateway-startup-plan-separately-after-a)
remains pending a chosen order and new authorization.
