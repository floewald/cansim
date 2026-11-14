# First C5 CAN FD and LIN session

The two ESP32-C5 boards use different Click transceivers for CAN FD and
LIN. Prove each bus separately before combined operation. There is currently
no supported way to press Start in Cansim and drive an active two-board
exchange on either bus. The deliverable for hardware is a buildable passive
observer plus offline tools to inspect retained evidence.

| Bus | Software rehearsal | First physical claim to verify | What must generate traffic |
| --- | --- | --- | --- |
| CAN FD, two MIKROE-5888 Clicks | One request 0x510 and one matching reply 0x511, FD+BRS, 12 bytes; compare sequence and value | Listen-only C5 retains the expected ID, flags, DLC, payload and loss counters from the selected bus | Existing FD traffic and an active ACK peer. A listen-only C5 cannot ACK. |
| LIN, two MIKROE-3816 Clicks | Commander header for ID 0x10, protected ID 0x50. Expected responder data 4A 55 93 E5 and enhanced checksum 0x96 | Compare logic-level break, delimiter, sync, PID and response with a saved independent trace. Retain the original UART events separately. | An independently working commander and responder. The Cansim LIN images cannot yet drive either role on the wire. |

## Before the boards are connected

From this reference checkout, the following commands only use software on
the development host.

```sh
hil/firmware/c5-fd-reference/host/rehearse.sh exchange exchange 677
hil/firmware/c5-fd-reference/host/rehearse.sh exchange absent 677
python3 hil/firmware/c5-lin-reference/tests/test_reference.py
python3 hil/firmware/c5-lin-reference/tests/test_samples.py
```

Read the [FD role guide](../firmware/c5-fd-reference/README.md) or
[LIN role guide](../firmware/c5-lin-reference/README.md) for the pinned SDK,
role-specific build, exact source inputs and capture format. The checked
monitor builds used **illustrative GPIOs**, not board assignments. Only an
operator who has verified the actual wiring should choose deployment pins.

## Operator record for the first passive capture

Record the exact board and Click revisions, source commit, firmware role/hash,
pin map, channel, transceiver enable state, power/VIO and common ground.
Record the physical CAN termination and nominal/data rates, or LIN supply,
baud, commander pull-up, scheduled frame and responder ownership. Confirm the
isolated bus, actuator power state and current owner of each port. Keep the
old ESP Classic CAN bench out of the FD network. Consult the
[physical bus procedure](../../docs/safety/physical-bus-and-automation.md).
The manufacturer's [CAN FD guide](https://docs.espressif.com/projects/esp-idf/en/v5.5.5/esp32c5/api-reference/peripherals/twai.html)
and [LIN Click documentation](https://www.mikroe.com/lin-click) describe the
devices; the pin map must come from the actual board configuration.

Save the independent capture before interpreting it. For FD the monitor
extractor accepts one complete USB console log. For LIN, distinguish the
transcribed UART event record from the independently sampled transceiver RXD
signal. Document the source clock, channel, gaps and loss counters. A missing
reply, incomplete capture or mismatched configuration stays visible in the
result. Preserve local evidence, then compare to the matching fixture.

## Gate to active two-board HIL

FD still needs bounded controller startup/cleanup, role identity and a
one-use operator session with durable command and result audit. The C memory
policy and fake-peer tests exercise admission, not controller completion.
LIN still needs a supported first break/delimiter generator, a fresh-header
receiver with deadline and the same authority boundary. See the two role
guides for exact SDK constraints. No board deployment, transmission, ECU
identity or wire-level result has been verified by a build or host test.
