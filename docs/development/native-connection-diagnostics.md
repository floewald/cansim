# Native connection diagnostics

Purpose: retain host context around an intermittent native gateway connection
failure. This is observability, not a firmware/reset-policy fix. See the
[investigation and evidence](../plans/native-handshake-diagnostics.md).

## Collect only during an authorized connection

In guarded-v2 Operate, select **Capture serial I/O diagnostics** before the
deliberate **Connect capture** action (default off). Normal hardware preflight
still applies. No extra reader, retry, DTR/RTS write, firmware action or
application transmit permission is introduced.

The selected attempt directory gets two private create-new files:

| Artifact | Meaning |
| --- | --- |
| `serial.diag` | Unchanged v1 original read/write/flush prefix:4096events,65536bytes,30s from its post-open wrapper clock, explicit truncation. |
| `connection.diag` | JSON `cansim-native-connection-diagnostic-v1`: at most8 lifecycle events and fixed process/build metadata, its own monotonic clock. No UART/CAN payloads or free-form error strings. |

Files are preflighted before opening. Events stay in bounded memory during
intake. Failed setup exports after source release; successful setup exports
after **Close resources**, not capture Stop, polling or app exit. The UI shows
each export independently. Export failure does not replace the source result
or grant authority. Existing files are not overwritten; no automatic retries.

## Interpret the lifecycle without inventing a reset

- `openerEnter` / `openerReturned` bracket the sole reserved native opener
  callback, including OS opening/configuration and byte-observer construction.
  Outcome is `ok` or `error`; original errors stay in the native receipt.
  These are not individual OS syscall timestamps.
- `portDropEnter` / `portDropReturned` bracket destruction of that same owned
  port. Returned means its Rust destructor returned, not a device Stop,
  OS driver acknowledgement, Disarm or actuator-stop proof.
- Missing returns stay unobserved, including unwind paths. Event exhaustion,
  backwards clock or observer poisoning mark `eventRetentionIncomplete`;
  none triggers recovery or changes source I/O.
- Lifecycle time starts before the opener. Byte-log time starts later, at
  wrapper creation within the opener interval. **Do not subtract these clocks
  as though they share zero.** Device/analyser time are separate too; align
  using observed requests, not unrelated timestamps.

Process metadata includes PID, a once-per-process correlation token, executable
classification (`appBundle`, `unbundledExecutable` or `unknown`), OS and
architecture. Classification is a path heuristic, not proof of a development
or latest build. No full executable path, command line, environment dump or
runtime Git query is exported.

Build metadata contains package version, Cargo profile, source revision and
clean/modified/unknown Git status observed when the **build script** ran.
Cargo watches source and Git metadata; unavailable context stays unknown.
This is not a binary hash/attestation, runtime checkout state or gateway
firmware identity. An older running executable needs a safe rebuild/restart
before it can produce this companion.

## Limits and software verification

No incremental disk journal, panic hook, OS crash dump, hard-kill durability or
automatic upload is provided. A separate [local support report](../user-guide/local-support-report.md)
can export sanitized closed-attempt status and explicitly selected serial text;
it is not a general crash reporter. Native-window
behavior, Windows/Linux runtime, sustained load, physical EN behavior and
the intermittent gateway cause remain unproved.

Focused checks, with no physical port opens:

```text
cargo test -p cansim-desktop
cargo clippy -p cansim-desktop --all-targets -- -D warnings
npm --prefix apps/cansim-desktop run test:guarded-v2
```

Tests compose real native setup, a fake byte port, lifecycle observation,
private export and the serialized DTO consumed by the real React component.
Do not add a reset workaround merely because later connections pass.
