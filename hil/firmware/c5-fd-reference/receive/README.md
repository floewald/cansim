# C5 wire3 receive profile — software acceptance

Explicit gateway-only profile for the existing C5 GPIO4 TX / GPIO5 RX mapping,
500 kbit/s nominal / 2 Mbit/s data. UART0 uses TX11/RX12 at 115200. This profile
binds the [portable owner](../../h1-portable-cores/include/h1/gateway_rx_runtime_v3.h)
to pinned ESP-IDF v5.5.5. It is not installed or enabled in the product UI/MCP.
The [slice plan](../../../../docs/plans/c5-wire3-sdk-receive.md) owns acceptance.

Build with the pinned environment described in the [reference guide](../README.md):

```text
python3 hil/firmware/c5-fd-reference/tools/build.py gateway --receive
```

This is a separate image/directory (`gateway_receive`); no default profile,
bench image, monitor image or flash operation is changed by this command.
The helper checks SDK/compiler identity, watchdog configuration, console silence,
controller/runtime symbols and absence of `twai_node_transmit` in the linked ELF.
ECU/monitor roles and mixed `--bench --receive` are rejected before a build.

## Capture lifecycle

CAN is inactive at boot. One explicit wire3 Start reserves a new capture epoch
and asks a separate lower-priority worker to create/configure/enable the node.
Only successful enable allows the reserved Ready to be written. Until that full
write succeeds ISR observations are outside capture and are not represented as
captured frames. The supervisor never performs the potentially blocking SDK calls.
Normal mode may ACK or emit controller error flags; this is not listen-only.

A matching Stop gates ISR intake, requests disable, and drains the old ISR queue
through the portable evidence queue before creating Stopped. On the single-core
C5, an ISR which observed the old gate finishes before the supervisor can change
it. The binding asserts a single-core configuration when the SDK macro is present.
Successful disable plus the closed gate establishes no future producer for that
queue. A clean Stopped permits a fresh nonce/epoch and another explicit Start;
there is no automatic reconnect or restart.

One-second startup/shutdown deadlines and a 30-second maximum capture are checked
by the supervisor. Equality is expired. A timeout latches failure and requests
best-effort shutdown through the same worker. A late worker completion cannot
publish Ready or reopen capture. SDK calls that disable interrupts can still
prevent the supervisor from running; enabled watchdogs remain the last boundary.
No host timeout or requested shutdown proves physical controller inactivity.
The SDK node, callback storage and queues live for the boot and are not recycled
after uncertainty. Only successfully disabled healthy nodes can be enabled again.

## Evidence and failures

ISR records retain all 64 payload bytes and original ID/DLC/flags. The evidence
clock is the supervisor software-intake time, not the controller timestamp or ISR
arrival time. The queue is 16 observations; the portable owner holds four more.
Overflow and receive/error/bus-off callbacks latch a first platform cause, close
intake and mark the source Failed. Detailed platform cause/error/time remains in
RAM; the current public wire reports Failed state only. No silent loss recovery.

UART packet writes have a 150 ms budget plus any shorter remaining transition or
capture budget. Partial, error or late acceptance permanently closes output;
there is no packet retry. Source failure can answer a fresh passive Discover
while UART output remains trustworthy. A request partially received before the
failure is discarded through its delimiter, and cannot become a fresh query.
If failure appears while processing a consumed UART batch, its remaining bytes
are discarded too; an unfinished tail remains fenced through its delimiter.
The original pending Stop and ordinary evidence remain preserved on failure.

Tests execute this actual application against deterministic platform functions
and SDK TWAI types. ASan/UBSan, pinned cross-build and actual UART transcript
composition establish software behavior only. No hardware throughput, electrical
reliability, controller quiescence or resolution of the old Classic fault is
claimed. Finite explicitly authorized ECU telemetry, shared background recording,
and desktop/MCP activation remain the next integration work.
