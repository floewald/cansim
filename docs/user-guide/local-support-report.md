# Save a local support report

This is a manually exported diagnostic bundle, **not a crash dump** and not
automatic telemetry. No network upload or hardware action is performed.

In the native guarded-v2 Operate panel:

1. Use the existing attempt after failed setup, or explicitly close its
   resources. Export does not press Stop/Close/Disarm or finalize storage.
2. Under **Local support report**, leave both checkboxes off for sanitized
   metadata. Optionally select **Include original serial log** and/or
   **Include error details** only if you want that unredacted content included.
3. Click **Export support report**. The returned path is under the app's local
   data directory in `support-reports/`, independently of recording preferences.
4. Inspect the JSON before sharing. Nothing is uploaded automatically.

Reports are private create-new files named `support-….json`, schema
`cansim-local-support-v1`. Export is available only for process-owned closed
attempts, including failed setup; current live/busy attempts are refused.
Existing artifacts from a previous app process cannot yet be imported by this
feature. Rebuilding/restarting the development app loses its in-memory attempt
catalog, not the saved trace/diagnostic files. Browser preview cannot export.

## Privacy and meaning

Default metadata contains app/build/process identity, original optional
connection lifecycle observations, source closure/Stop status, recording/audit
completion state, error presence and diagnostic limits/truncation presence.
Missing knowledge stays null/unavailable; gateway firmware identity is
unverified. Source Stop, finished traffic storage and finished command audit
are different fields. The report is a point-in-time status copy, not a new
health assessment, current TX permission or complete bus-capture guarantee.

Default reports omit explicit endpoint/path fields, CAN/UART bytes, free-form
errors, selection/grant tokens and nonces. The locally displayed output path
is not embedded in the report. No environment dump, trace/audit files or OS
crash reports are collected. Build revision/status describe build-script-time
context, not binary attestation or the runtime checkout; see
[connection diagnostics](../development/native-connection-diagnostics.md).

**Opt-in content is not redacted.** Original serial text includes bytes and
could contain sensitive paths/error text; error details may also contain
secrets. Sensitive choices reset when the selected attempt changes. Reports
remain local, but review any selected content before attaching it to a message.

## Bounds and failures

- Serial text is included only when the attempt's existing diagnostic export
  succeeded, and is capped at512KiB. It is copied exactly or explicitly omitted,
  never silently truncated. Missing, nonregular/leaf-symlink, oversized,
  unreadable and invalid-UTF8 inputs get separate attachment statuses.
- Each opted-in error detail is bounded to1024 UTF-8 bytes; `truncated` reports
  that limitation. Original attempt errors/files are not modified.
- Complete serialized JSON is capped at1MiB. If JSON escaping makes the serial
  attachment exceed that budget, its status is `reportBudgetExceeded` and the
  metadata still exports. Numeric `limits` fields name the byte caps.
- Success is returned after file sync. Existing output is never overwritten.
  On write/sync failure a partial file may remain and is not a successful
  report. Export failure is separate from source/recording/control status;
  it never clears faults, retries hardware or changes authority.

Unix output uses mode0600; newly created report directories use0700. There is
no general Windows ACL, hostile concurrent filesystem replacement, power-loss,
panic-hook or hard-kill durability guarantee. A handled connection error is not
an app crash. Persistent frontend/panic/OS crash collection remains future work.

Software evidence uses fake ports, real native diagnostics/report files and
the real React command consumer. Native rendering, Windows/Linux runtime,
performance and physical fault repair are separate, unproved claims.
