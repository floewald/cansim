# H2 passive reception and host-reopen evidence — 2026-10-02

## Scope

Isolated two-ESP bench; gateway `/dev/cu.usbserial-0001`, motor ECU
`/dev/cu.usbserial-6`, adapter 1 / channel 0, Classic CAN 500 kbit/s,
verified local GPIO21 TX / GPIO22 RX configuration. No Arm, target command,
Disarm, or servo output was issued by this check.

The gateway was built and flashed with the guarded H2 helper. All three flash
images were verified by the manifest and esptool reported successful writes.

- Source revision: `6abd4bd356671b46fc75e8f5e240ebdd8c3e1a60`.
- ESP-IDF revision: `b774170ff46c393eeb5e495ea37936038d3f4f4f`.
- Application SHA-256: `6f2b7de774c092d2d910f107a231175162332e599e2d1618f6452a30f5858a3e`.

## Observations

A temporary bounded Rust probe used the existing H2 serial bridge and packet
contracts to request capabilities and read for six seconds. It then closed
serial and repeated with a fresh host session, without resetting the board.

| Observation | First open | Fresh host reopen |
| --- | --- | --- |
| Gateway boot ID | 2100384423 | 2100384423 |
| Configuration epoch | 1 | 1 |
| Correlated capability stream sequence | 0 | 143 |
| Capability | Classic CAN, 500000 bit/s; no FD | Same |
| Accepted CAN frames in six seconds | 72 | 72 |
| Other/fault events before / after capability | 0 / 0 | 0 / 0 |

Both runs included standard Classic frames `0x101` (eight-byte motor status)
and `0x102` (two-byte heartbeat). A first-run status payload was
`0a 00 0a 00 01 db 64 00`: fixture actual and target both 10 ticks.
Heartbeat/status counters advanced. These values were observed, not commanded
by this check.

## Verdict and limits

**Passed:** capability handshake, real incoming fixture CAN traffic, and fresh
host capability negotiation against an already-active gateway with the same
boot. This closes the observed reconnect blocker.

**Not proved:** native-window operation, target transmission, controller outcome,
later ECU response to a new target, confirmed Disarm, durable live recording,
or physical servo motion. The summaries above are a manual evidence record,
not a saved complete CAN trace. Use the [full H2 run template](h2-run-record-template.md)
for the next guarded acceptance run.

For a repeatable passive CLI inspection (no concurrent reader), run the finite
receive command in the [demo guide](../../docs/user-guide/demo-getting-started.md),
let it close, then run it again. Do not substitute a text monitor for the
binary gateway protocol.
