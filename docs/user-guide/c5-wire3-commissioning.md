# Finite C5 capture and offline inspection

This engineering entry point uses the shared background receive owner and strict
serial adapter. It is a commissioning tool, not the native Run/MCP provider.
The default exercise below needs no hardware. New files only; source failure and
archive completion are separate results.

## Offline exercise

From the repository root, choose a new destination:

```sh
cargo run -p cansim-esp32-serial --example session-v3-rx-bench -- --demo --archive /tmp/c5-demo-new.csrx
cargo run -p cansim-esp32-serial --example session-v3-rx-bench -- --inspect /tmp/c5-demo-new.csrx
```

The demo feeds the checked-in **actual SDK fake-produced transcript** through the
real host owner and archive adapter. It does not open a serial port or prove any
physical behavior. It saves two FD64 frames and a confirmed Stop. Inspection
reads the archive strictly, emits historical JSON, and shows the first 256 admitted
frames with full payload hex, original record indices, identifiers, DLC, flags,
stream sequence and both clocks. Any omitted frames are counted explicitly;
the archive still contains all retained raw bytes and classifications. Reopening
never restores a source or permission. An inspection can succeed on a failed
source receipt; read `phase`, `first_fault` and `stop_confirmed`.

## Physical commissioning — separately authorized

Follow the [HIL procedure](../../hil/README.md) and
[physical authority rules](../safety/physical-bus-and-automation.md). Verify the
current gateway role/port, isolated bench, wiring, absent actuators and exclusive
port ownership first. Flags assert these conditions; they do not detect them.
The gateway must run the separately built
[wire3 receive image](../../hil/firmware/c5-fd-reference/receive/README.md).
The old bench JSON image is incompatible and is never selected as a fallback.

```sh
cargo run -p cansim-esp32-serial --example session-v3-rx-bench -- \
  --port VERIFIED_GATEWAY_ENDPOINT --isolated-bench --no-actuator \
  --capture-ms 5000 --archive NEW_CAPTURE_PATH
```

This opens the explicit endpoint at 115200, settles for 750 ms, and requests one
Discover/Start/Stop for the fixed 500 kbit/s nominal / 2 Mbit/s data profile. It
sends no CAN application frame, reset, automatic retry or ECU command. The
normal-mode CAN controller can ACK and emit error flags: this is not listen-only.
Use a separate authorized
[finite ECU telemetry run](../../hil/firmware/c5-fd-reference/telemetry/README.md)
only after the command emits `ready`. A successful zero-frame capture does not
prove ECU traffic. The capture duration is 500..10000 ms (default 5000), measured
from the client's observation of Capturing. Worker lifetime is that duration
plus ten seconds, capped by the existing shared-owner limit. An already entered
OS operation cannot be forcibly interrupted.

## Results and automation

Each output line is JSON with `schema: 1`. `ready` and `source_closed` report
observed source progress; `terminal` reports the receipt and completed archive.
`passed` requires confirmed Stop and no source fault. Failure exits nonzero even
when the failed receipt was saved successfully. Startup, Stop or storage failures
are never converted to success. A `failed` line describes errors without a
terminal archive result. An export still pending after five seconds is not a
complete archive; process exit may leave a partial file, which strict reopen
rejects. An existing destination is checked before opening and rejected again
atomically by the writer if another process creates it later.

Counters/times which can exceed JavaScript's exact integer range are strings.
The C5 device clock denotes software intake, not hardware bus arrival; host
receipt time uses an independent clock. `source_closed`, local resource release
and archive completion do not prove bus silence or actuator stop.

AI clients can invoke the same explicit command and inspect its bounded JSON;
there is no UI-only implementation or hidden permissive path. This command does
not install an MCP tool, grant physical access to an existing AI connection, or
implement continuous recording. Native configured-provider/Run integration,
shared-desktop AI authority and long-running recording remain separate slices.
