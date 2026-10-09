# Two bounded fault-bench experiments

The two selected scenarios have [2026-10-09 HIL evidence](../fixtures/fault-bench-2026-10-09.md).
Both normal images were restored afterwards. This verifies those scenarios,
not every possible fault or a fix for startup framing/order concerns.
Use the [implementation/status plan](../../docs/plans/hil-fault-bench.md)
for the current checkpoint and return to recording.

## Preflight and ownership

- Isolated, owned two-ESP Classic CAN bench at 500000 bit/s; verified wiring,
  shared ground and termination. No vehicle/company bus or other nodes.
- Reconfirm gateway and motor-ECU ports (previously `/dev/cu.usbserial-0001`
  and `/dev/cu.usbserial-6`). Names alone do not prove roles.
- All servo/DC/stepper actuator power disconnected. Fault images refuse servo
  output and H2 gateway command support; software guards do not verify wiring.
- Close monitors/UI serial sessions deliberately. Do not kill another owner.
- Preserve existing logs/recordings; use a new output directory per attempt.
- Flash only after software gate/review and operator confirmation. Flashing
  resets the selected board and replaces its application image.

The shared ignored `hil/firmware/h1-common/h1_board_config.local.h` names one
role at a time. Select the observed role **before both building and flashing
that role**; preserve its verified GPIOs. Do not enable servo. The helper checks
configuration/source/SDK/image hashes and refuses stale/mismatched manifests.
`fault-flash` never builds or automatically selects a port.

## A — gateway serial damage, normal ECU

Keep normal physical ECU firmware. Select the gateway role in the local
configuration, then use the explicit fault profile:

```text
./hil/firmware/tools/h1ctl fault-build --role gateway
./hil/firmware/tools/h1ctl fault-flash --role gateway --port /dev/cu.usbserial-0001 --isolated-bench
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 --duration-ms 5000 --record target/cansim/fault-gateway-attempt-01 --recording-id 31001
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 --input target/cansim/fault-gateway-attempt-01 --limit 32
```

Required evidence: correlated capability, three valid Classic observations,
one `PacketFramingInvalid` concern, then `GatewaySequenceGap Exact(1)` before
the next valid observation. The selected fourth observation's serial envelope
is deliberately damaged; the CAN observation source is not mutated. The gap
counts a gateway event position, not a missing CAN transmission. Reopening the
host does not rearm the one-shot; it is exhausted until gateway reboot.

Unexpected extra faults, loss, missing baseline/recovery or unclean recording
mean preserve evidence and investigate, not declare a pass. No CAN command is
sent by this receive-only host path (it writes capability queries only).

## B — ECU status pause, normal gateway

First restore the gateway to its normal **receive-only physical** profile,
building/flashing with the gateway role selected. Then select motor-ECU role
and build its fault image. Only once ready to capture, flash the ECU:

```text
./hil/firmware/tools/h1ctl physical-build --role gateway
./hil/firmware/tools/h1ctl physical-flash --role gateway --port /dev/cu.usbserial-0001 --isolated-bench
./hil/firmware/tools/h1ctl fault-build --role motor-ecu
./hil/firmware/tools/h1ctl fault-flash --role motor-ecu --port /dev/cu.usbserial-6 --isolated-bench
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 --duration-ms 15000 --record target/cansim/fault-ecu-attempt-01 --recording-id 31002
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 --input target/cansim/fault-ecu-attempt-01 --limit 32
```

The role edit between gateway and ECU commands is mandatory. Capture promptly
after ECU reset: the one-time pause is executed fixture ticks 1000–1199
(nominal 10–12 s), not a host-synchronized wall-clock interval. Scheduling
delays can move it; missing the window is an incomplete experiment.

Required evidence: status `0x101` before/after the pause; heartbeat `0x102`
continues through it; resumed status counter advances by 21 from the last
pre-pause status (20 scheduled status intents suppressed), modulo 256. Check
raw device times and sequence order, not a visually smooth connector. No
gateway sequence gap is expected merely because the ECU did not publish.
Periodic silence is **not** currently an automatic stale-value alarm. The
default inspect command shows a bounded raw page, not necessarily the pause;
retain the entire artifact and inspect its corresponding facts rather than
assuming absence from the first page proves absence from the recording.

## Evidence and restoration

Record source revision, role/port, profile/build manifests and binary/config
hashes, reset/capture timing, actual raw references/counters/timestamps, counts,
finalization and all unexpected concerns. Keep declared injections separate
from received/rejected host facts. Original recordings belong under ignored
`target/`; commit only selected small non-private fixtures and a run summary.

Restore **both normal profiles** after the experiments, with the correct local
role/configuration and a newly verified matching build. Recheck a fault-free
passive baseline. Do not leave test images installed for an ordinary demo.
Then update the checklist and return to R2/M2/H2d recording controls/health.
H3b's old missing-first-reply cause and H2 mixed-error read-batch loss remain
separate investigations, even if these two experiments pass.
