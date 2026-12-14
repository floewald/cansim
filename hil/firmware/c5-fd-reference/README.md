# Two-node CAN FD reference for ESP32-C5

Use this synthetic exchange to check the message contract on a Mac and
cross-build the gateway and ECU as separate C programs. The request contains
a sequence number and a test value. The ECU replies once with both values.
The gateway accepts only the reply to its pending request.

## Run on the Mac

From the repository root, with a C11 compiler and Python 3:

```sh
hil/firmware/c5-fd-reference/host/rehearse.sh exchange exchange 677
hil/firmware/c5-fd-reference/host/rehearse.sh exchange listen 677
hil/firmware/c5-fd-reference/host/rehearse.sh listen exchange 677
python3 hil/firmware/c5-fd-reference/host/test_rehearsal.py
```

The arguments select gateway mode, ECU mode and an unsigned test value. Use
`absent` as the ECU to model a missing peer. The JSON shows exactly which
frames the two C implementations produced in memory. A successful simulation
process can legitimately return `no_reply`. Automation should check the
`exchange` field for `reply_matched` before claiming a completed exchange.
There is no bus timing model in this harness.

| Gateway | ECU | Frames in this finite rehearsal | Result |
| --- | --- | --- | --- |
| exchange | exchange | Gateway request, ECU reply | Correlated reply |
| exchange | listen / inactive / absent | Gateway request only | No reply |
| listen / inactive | exchange | None | No request to answer |

## What two nodes need to agree on

- **Network.** Attach both FD-capable controllers to the same correctly
  terminated physical bus with suitable FD transceivers. Match nominal timing
  and data phase timing for frames using bit-rate switching. Check the actual
  board power, VIO and pin mapping before hardware work.
- **Message ownership.** On this bus the gateway publishes standard ID
  `0x510` and the ECU publishes `0x511`. CAN identifiers describe messages.
  A third participant can listen to both. Give another responding ECU its own
  message ownership and an unambiguous reply ID before adding it to this example.
- **Format.** Both messages require FD+BRS, DLC 9 and 12 payload bytes.
  Bytes 0–1 contain version 1 and the opcode (1=request, 2=reply).
  Bytes 2–5 hold a nonzero little-endian sequence. Bytes 6–7 hold the
  little-endian value. Bytes 8–11 must be zero.
- **Modes.** A monitor can see traffic created by active nodes. A listen-only
  controller supplies neither an ACK bit nor an application reply. A bus with
  just one active transmitter and one silent monitor therefore lacks an ACK
  peer. The in-memory mode table above describes application frames only.
- **Other protocols.** A Classic-only bench and this FD bench should use
  separate networks. LIN requires its own transceiver, a commander that
  schedules headers, and a publisher for each response. A future mixed
  gateway must explicitly map selected signals between the two networks.

For the C5 controller facts and official listen-only semantics see the
[Espressif v5.5.5 TWAI guide](https://docs.espressif.com/projects/esp-idf/en/v5.5.5/esp32c5/api-reference/peripherals/twai.html).

## Inspect the same exchange in ARXML

[echo.arxml](echo.arxml) describes both FD messages. Inspect `TestValue` at
bit 48 in each message. `SequenceLow` and `SequenceHigh` expose the two
halves of the 32-bit correlation value. Reserved bytes, one-shot admission
and reply matching are enforced by the [C core](core/c5_fd.c). The matrix
is passive source data. The [matrix explorer](../../../docs/user-guide/motor-workspace.md#explore-the-servo-matrix)
in the legacy desktop shell and the read-only
[MCP inspector](../../../docs/user-guide/virtual-ai-automation.md) on `main`
can inspect both 12-byte messages offline.

## Cross-build the inactive images

The build helper accepts either `gateway` or `ecu`. It requires the pinned,
clean ESP-IDF v5.5.5 source and submodules, its Python environment, CMake,
Ninja, the SDK v5.5 Python constraints file, the 20241011 ROM ELFs and
the C5 RISC-V compiler release `esp-14.2.0_20260121`.
For the prepared Mac worktrees, run from the root of this checkout:

```sh
export IDF_PATH="$(cd ../cansim/hil/.toolchains/esp-idf-v5.5.5 && pwd)"
export IDF_PYTHON_ENV_PATH="$(cd ../cansim/hil/.toolchains/espressif/python_env/idf5.5_py3.12_env && pwd)"
export IDF_TOOLS_PATH="$PWD/target/c5-fd-reference/toolchain"
python3 hil/firmware/c5-fd-reference/tools/build.py gateway
python3 hil/firmware/c5-fd-reference/tools/build.py ecu
```

On another development machine, set those three paths to the equivalent
installed tools. Provisioning the SDK and compiler is a separate step.
On this Mac the C5 compiler was provisioned using the pinned SDK’s
`idf_tools.py install riscv32-esp-elf` into the ignored tool directory.
Each role uses its own SDK configuration and image output directory in
`target/c5-fd-reference/`. A successful invocation prints the application
image path, size and SHA-256 hash. The helper has no flash command.

## Build and extract a finite passive capture

Build-only example (GPIO 4 is synthetic, **not a board mapping**):

```sh
python3 hil/firmware/c5-fd-reference/tools/build.py monitor --rx-gpio 4
python3 hil/firmware/c5-fd-reference/main/tests/test_build_profile.py
python3 hil/firmware/c5-fd-reference/main/tests/test_monitor.py --sdk "$IDF_PATH"
python3 hil/firmware/c5-fd-reference/main/tests/test_extract.py
```

The separate image uses USB Serial/JTAG console output, listen-only with TWAI
TX unassigned, fixed candidate 500 kbit/s nominal / 2 Mbit/s data, and stores
up to 16 received frames. The helper pins the SDK and compiler, checks the
console configuration and linked symbols, and prints the image hash. The pin
argument only checks the numeric range: verify board mapping, reserved pins,
USB, transceiver standby, electrical levels and timing before deployment.
Builds do not access a board. The normal gateway and ECU remain console-free
and inactive.

For a separately authorized physical capture, preserve the complete original
USB console output in a local UTF-8 file, including the summary and every
frame. The capture starts automatically at boot; whether a host can attach in
time and whether opening its port resets this board are **not yet verified**.
A missing summary or missing record is incomplete evidence, not an empty
capture. Once a log has been saved, this offline command opens no device:

```sh
python3 hil/firmware/c5-fd-reference/tools/extract.py capture.log > capture.json
```

The extractor accepts at most 1 MiB of UTF-8, exactly one complete summary,
and the declared number of immediately following ordered records. It rejects
prior records, recognizable repeated boot markers, interruption, malformed
frames, invalid DLC/length combinations, and later output other than the IDF
app-main return line. A truncated log may omit a boot marker, so also retain
and inspect the original; parsing cannot establish board or boot identity. JSON
preserves node timestamps, IDs, flags, DLC, bytes and capture counters. Save
both original and JSON; parser success does not validate electrical or CAN wire
correctness. Zero omitted callbacks does not prove no hardware FIFO loss. The
one-second window begins after enable returns; the pinned SDK may wait
indefinitely during enable. Error messages may identify failed startup or
cleanup, but no successful summary is emitted on a failure. The RX pull-up can
persist after node deletion. USB delivery, board mapping and capture on real
hardware remain unverified.

## Remaining monitor and product verification

The default gateway and ECU images leave CAN inactive. This C reference
provides a software exchange and a separate build-time monitor option. A
physical request/reply needs the host connection, session identity, approved
operator action, audit, timeouts and one-shot TX completion handling before it
can become a Cansim Run provider. The existing Classic ESP/servo profile is
a different protocol.

The two-board identity, pinout and first exchange are recorded in the bench
guide below. The optional monitor still needs its separate acceptance: start
with an isolated known FD network with two active peers already
exchanging approved traffic, then verify the C5 listen-only image as a third
observer. Compare raw IDs, FD flags, DLC, data and capture omissions against an
independent trace. Record bus ACK, controller completion and the correlated ECU
response as three distinct observations. Deployment and any first physical
transmission require their separate bench procedure.

The experimental [active policy prototype](../../../docs/plans/c5-fd-reference.md#active-policy-prototype--no-physical-runner)
is host-testable but has no controller or serial integration. Its fake session
writes preauthorization and terminal records; failed terminal persistence is
reported separately and the durable state may be incomplete. It cannot send
physical traffic and must not be used as a physical-run procedure.

## Physical first exchange

The separate [audited bench profile](bench/README.md) now has one measured C5
request/reply at 500k/2M, plus a reusable offline capture verifier. Ordinary
rehearsal images remain inactive. This is not the product C5 Run adapter.

## Explicit wire3 capture profile

The separate [SDK receive profile](receive/README.md) binds the portable wire3
runtime to this C5 gateway with inactive boot, supervised controller operations,
full FD receive evidence and a bounded capture lifetime. It has offline platform
and cross-build evidence, not deployment or product UI/MCP acceptance. Select
`gateway --receive` explicitly; ordinary roles, monitor and the one-shot bench
remain separate. The finite ECU telemetry profile is described below.
Use the [shared commissioning command](../../../docs/user-guide/c5-wire3-commissioning.md)
for offline rehearsal and separately authorized finite gateway capture.

## Finite ECU telemetry profile

The separate [finite telemetry fixture](telemetry/README.md) produces twenty
explicitly authorized synthetic FD64 samples. It is inactive at boot and is not
the protocol-1 exchange image. Build, audit and physical deployment are separate.
