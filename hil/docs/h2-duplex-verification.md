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

### Original-byte startup diagnostic capture

After fresh preflight and receive-only authorization, use a **new** output name:

```sh
cargo run --locked -p cansim-esp32-serial --example h2-duplex-bench -- \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected --seconds 30 \
  --diagnostics target/cansim/h2-startup-01.diag \
  > target/cansim/h2-startup-01.log 2>&1
```

The parent directory must already exist. The diagnostic file is create-new;
an existing file refuses the run before hardware opens. Choose a new companion
log name too: shell redirection can overwrite that log. On Unix the new
diagnostic file is owner-only. Both artifacts stay local/ignored under the
[corpus policy](../../docs/engineering/trace-corpus-policy.md).
Do not repeat until green or combine `--diagnostics` with `--enable-control`;
that combination is rejected. This mode never Arms or sends a target.

The existing worker is the sole reader/writer. Its wrapper copies at most
4096 I/O events and 256 KiB of original bytes, for at most the selected run
duration measured from wrapper creation. Limits count timeouts, flushes and
offered write bytes too. Exhaustion stops diagnostic retention, not ordinary
intake, and exports the first truncation reason. Only whole events are retained.
Bounds do not preempt a hung OS open/write/flush call or guarantee stop latency.
Export happens after ordinary/error shutdown joins the owner; Ctrl-C/process
kill/panic-abort can leave only a pending header. This is not crash-durable.
Export failure is reported with the original run outcome and a nonzero exit.

Private `cansim-serial-diagnostic-v1` records contain:

- Ordered I/O ordinal, call start/end microseconds, operation, outcome and
  exact lowercase hex. `-` means no bytes, not an inferred missing packet.
- Read records: original bytes actually returned in that read. Timeout/EOF/error
  remain distinct. On error no returned byte count is known.
- Write records: the **offered** bytes; `ok:N` means only the first N were
  accepted by the host API. Subsequent short-write calls retain the offered
  suffix. Error means uncertain progress within that call, not zero delivery.
  Capability request identity is recoverable from these unchanged packet bytes;
  retry call times are retained, without interpreting them as gateway receipt.
- Flush results and raw OS error codes where available. Success does not prove
  device receipt. The clock is monotonic host time from wrapper creation,
  **not** the worker's host receipt epoch, device time or CAN wire time.

Keep the typed `.log` separate from this original byte prefix. To reproduce a
parser rejection, feed retained successful read hex chunks to the existing
stream decoder in recorded order, preserving boundaries; minimize only a copy.
Do not generate substitute packets and call them an original capture.
`export=finished` means the bounded artifact exported, not that intake was
fault-free or the entire run was retained. Inspect `truncation`, run result and
the final export marker. A missing marker makes export completion unknown.
Record exact source revision, actual firmware identity and topology separately
in the run record. The exporter does not attest them or persist command audit.

On a surprise, preserve what is available before changing the setup. Follow the
[analysis workflow](../../docs/engineering/diagnostic-analysis.md): reproduce a
specific scenario as a regression before repairing it; do not reset/retry until
green. Use the optional diagnostic prefix above to preserve rejected ingress;
the console alone still cannot reproduce it. Software tests verify capture
transparency and fault containment, not the historical startup cause.

The finite 1–120-second deadline is a test bound, not product recording policy.
Deadline/EOF/process exit/fault closes resources without manufacturing Disarm
or actuator-stop proof. All latched faults conservatively block normal `quit`,
even after later evidence; deadline closure visibly warns about uncertainty.
No automatic recovery or Disarm is performed. Ctrl-C/forced exit may bypass
final diagnostics. Independent actuator power-off is required for future powered
tests. Read timeout is 50 ms; OS open/write/flush and actual stop latency still
need measurement. Native UI, durable recording and indefinite capture remain open.
