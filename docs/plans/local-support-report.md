# Local support report — closed native attempt

Authorized2026-10-19 while the operator is away from the HIL. Related diagnostic
work stays on `codex/native-handshake-diagnostics`, base886deb6, checkpoint69f51aa.
Do not merge this investigation or touch hardware. Use the existing
[incident](native-handshake-diagnostics.md) and
[diagnostic receipts](../development/native-connection-diagnostics.md).

## Bounded outcome

One explicit native export saves a private create-new JSON report under
app-local-data/support-reports for an owned, closed guarded-v2 attempt, including
failed setup. Default metadata is an allowlist: build/process context, source
closure, error presence, diagnostic limits/truncation and recording/audit state.
No endpoint, directory, raw CAN, selection/grant/nonces or free-form errors by
default. Separate opt-ins include bounded original serial.diag text and bounded
error details, with an unredacted/sensitive-data warning. No trace/audit/OS dump
attachments or automatic upload. Existing connection lifecycle metadata comes
from its typed in-memory producer, not arbitrary imported JSON.

Only closed attempts are eligible; export does not close/finalize them itself.
Copy small typed status under the native lock, then release it before any file
I/O on a blocking task. Never poll/open/probe serial, request Stop/Disarm, change
authority or export diagnostics as a side effect. No frontend/panic recorder,
hard-kill durability, general persisted-attempt catalog, CLI importer or full
crash-report system in this slice. Firmware identity remains unverified.

Limits: serial attachment512KiB, each copied error detail1024 UTF-8 bytes,
complete serialized report1MiB. A capped serializer drops an attachment that
exceeds the report budget with an explicit omission status; it never silently
truncates original serial text. Missing/nonregular/symlink/oversized/unreadable
inputs are per-attachment statuses, not replacements for the source error.
Create-new private output, sync before success, no overwrite or automatic retry.
Partial output after a write/sync failure remains explicitly uncertain; do not
claim hostile concurrent filesystem replacement protection or power-loss safety.

## Evidence matrix / deep lane

| Boundary | Acceptance / near miss | Non-claim |
| --- | --- | --- |
| Real native closed attempt -> allowlisted report | Failed opener retains original error privately; default omits endpoint/paths/bytes/details; unknown/live/busy attempts refused; original source/control state unchanged | Report export does not diagnose the original fault |
| Typed context/receipt -> JSON consumer | Parse actual generated versioned JSON; retain limits/unknown identity and separate source/trace/audit truth | No generic crash/firmware attestation |
| Explicit attachment choice -> bounded private file | Opt-in exact bytes; missing/type/symlink/size/encoding/budget cases; create-new collision and injected write/sync failure | No hostile concurrent filesystem mutation guarantee |
| React action -> native command | No mount/poll/preview export, false defaults, duplicate/stale response guards; export failure separate from control/lifecycle state | No native rendering, hardware or platform runtime proof |

TDD: exporter tests first, then real fake-port native composition and browserless
consumer regression. One read-only completed-diff review for privacy, bounded
I/O and noninterference; stop when findings close. Focused tests during work,
one final native suite/Clippy, frontend reference install/build/aggregate and
workspace gate at the completed software boundary. Docs/whitespace gate after
receipt-only edits; no repeated core gate. Update current-work before handoff.

## Checkpoint

Exporter, closed native binding and explicit UI action implemented. Seven
focused native/export tests and the browserless real-component check PASS.
Red evidence: missing exporter, missing native source projection and absent UI
controls failed before implementation: `/tmp/cansim-support-red.log`,
`/tmp/cansim-support-native-red.log`, `/tmp/cansim-support-ui-red.log`.

- Full native suite78/78 PASS and all-target strict Clippy PASS:
  `/tmp/cansim-support-native-final.log`, `/tmp/cansim-support-clippy-final.log`.
- Verified reference Node24.21.0/npm11.19.0 clean install, frontend build and
  complete browserless aggregate PASS: `/tmp/cansim-support-npm-ci.log`,
  `/tmp/cansim-support-frontend-build.log`, `/tmp/cansim-support-frontend-tests.log`.
  No dependency or lockfile change.
- One targeted completed-diff review PASS, no findings: allowlisted privacy,
  bounded read/serialization, private create-new output, lock release before
  disk work, real native/JSON/React composition and unchanged source/control.
  No extra hardware/app/reviewer actions or redundant suite run.
- Workspace `cargo xtask check` PASS:630 Rust tests, format/lint and239
  Markdown files; `/tmp/cansim-support-core-gate.log`. Receipt-only updates
  subsequently pass Markdown/whitespace checks.

Outcome complete for this software slice. [Usage](../user-guide/local-support-report.md)
is documented; the investigation branch remains unmerged. New report export is
available for current-process closed attempts, not imported historical folders.
HIL waits for the operator's return and verified GPIO0/BOOT contact. No hardware,
firmware, native rendering, platform-runtime, sustained-load, crash-durability
or historical-fault repair proof. No further physical attempt is implied.
