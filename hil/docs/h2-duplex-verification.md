# Early H2 background-worker verification

This opt-in terminal bench tests the new worker without waiting for native UI
or shared recording integration. It does not change firmware or configure CAN.
Default mode sends capability requests only. Read the
[safety contract](../../docs/safety/physical-bus-and-automation.md) first.

## Fresh preflight, not historical permission

Confirm current gateway/ECU roles and firmware/build manifests, isolated
CANH↔CANH and CANL↔CANL wiring, shared board ground and ~60 Ω unpowered
termination. Keep the servo disconnected and unpowered. Close other serial
readers voluntarily; never terminate an owner to get this test running.
Port suffixes and shared USB descriptor serial numbers are not firmware identity.
Classic capability at 500000 bit/s alone does not prove the H2 TX profile.
Control requires the verified H2 gateway profile and motor-target ECU profile.

Use the exact freshly confirmed gateway endpoint. The examples use the
historical `0001` gateway and `6` ECU; the ECU's serial port is not opened.
The reservation is process-local, not exclusion against another app/process.

## Checkpoint A — autonomous receive

From the repository root:

```sh
cargo run --locked -p cansim-esp32-serial --example h2-duplex-bench -- \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected --seconds 30
```

Retain selected source, exact capability/scope and real `0x101`/`0x102` facts.
Intake is owned by the background thread, not terminal view polling. The
read-only display refreshes once per second; raw pages are capped at 64 rows,
raw cache at 8192 and control response display at 32. Omitted display rows are
reported separately from physical loss. No commands are sent automatically.
Missing capability/status, faults or uncertainty give a nonzero exit.

## Checkpoint B — explicitly guarded target

Only after A passes and fresh H2/profile/control authorization:

```sh
cargo run --locked -p cansim-esp32-serial --example h2-duplex-bench -- \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 120 --enable-control
```

This enables operator input, not automatic Arm. Enter separately, waiting for
each displayed result:

1. `arm`: wait for the correlated grant / Armed state.
2. `target 500`: within the current grant period, wait for dispatch receipt,
   accepted TX ID and terminal controller outcome. Then inspect later raw
   `0x101` target echo and actual fixture-position progression separately.
3. `disarm`: wait for the correlated gateway confirmation / Disarmed state.
4. `quit`: allowed only without a pending dispatch or latched fault/uncertainty.

One target per grant; no automatic command retry. The operator must inspect
the evidence: exit zero establishes ordinary closure and received status, not
successful TX, target attainment or physical motion. A rejected command and
missing target echo must not be called a passed guarded loop.

## Evidence and unexpected behavior

Copy the [run record](../fixtures/h2-run-record-template.md), retaining revision,
actual firmware identities and ordered command/context/correlation, controller
and ECU evidence. Keep terminal output under ignored `target/cansim/` if wanted.
It is typed process-local diagnostic output, **not** an original-byte capture,
private trace container, complete durable audit or long-running recording.
Never run a second serial capture reader alongside this owner.

On a surprise, preserve what is available before changing the setup. Follow the
[analysis workflow](../../docs/engineering/diagnostic-analysis.md): reproduce a
specific scenario as a regression before repairing it; do not reset/retry until
green. Rejected original UART bytes are not exported by this entrypoint yet.

The finite 1–120-second deadline is a test bound, not product recording policy.
Deadline/EOF/process exit/fault closes resources without manufacturing Disarm
or actuator-stop proof. All latched faults conservatively block normal `quit`,
even after later evidence; deadline closure visibly warns about uncertainty.
No automatic recovery or Disarm is performed. Ctrl-C/forced exit may bypass
final diagnostics. Independent actuator power-off is required for future powered
tests. Read timeout is 50 ms; OS open/write/flush and actual stop latency still
need measurement. Native UI, durable recording and indefinite capture remain open.
