# V2.4e — background recording CLI composition

Base `063598c` (PR #46); branch `codex/session-v2-recording-cli`.
Software-only implementation/preparation; no physical attempt authorized.

## Outcome and checks

Use the recorded background RX owner in `session-v2-rx-bench --demo --record`
and allow an explicitly selected finite hardware receive invocation to add
`--record NEW_FILE`. Keep archive-only legacy behavior and unrecorded commands
unchanged. Recording storage preflight occurs before the serial factory; no
additional reader, fallback, reset, reflash, Arm or CAN command is introduced.

| Boundary | Guarantee / refusal | Evidence / near miss |
| --- | --- | --- |
| CLI → source | Same explicit port, isolated/servo-disconnected flags, diagnostics and duration required | Parse accepts selected receive recording but refuses missing preflight, mixed demo/hardware and bad paths before opening |
| Owner → file | Shared actual-C demo reaches one frame/Stopped; source closes before explicit file finish | Demo → real private stream → offline reopen; existing destination refuses without overwrite |
| Recording → diagnostics | Destination announced before creation; submitted/acknowledged/finalization distinct from source receipt | CLI test/inspection plus existing owner/worker failure regressions; no hardware claim |

Use red-first focused example tests, one targeted review of mode selection,
preflight/cleanup and output truth, then final relevant workspace gate.
8192 records/256 KiB source bytes and 4 MiB stream remain finite. OS serial and
filesystem calls cannot be forcibly preempted. UI, guarded audit, mid-session
record intervals and indefinite capture remain open. The next physical proof
needs fresh role/port, isolation/wiring/actuator/ownership confirmation and
separate run authorization under the HIL procedure.

## Batch checkpoint

PRs #45/#46 merged sequentially with verified main synchronization. CLI tests
passed after a red hardware-record selection test. Existing-destination preflight
is proved to refuse before its supplied source factory; source receipt export
occurs before file finish, and export failure leaves an incomplete artifact.
No serial port was opened by these tests. Next:
`cargo test --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline`.

All six example tests and focused warnings-denied Clippy pass. One targeted
review passes after closing stale user-guide wording; both guides now describe
background storage and fresh HIL authorization. Manual synthetic CLI record and
independent inspect both exit 0: 49 submitted/acknowledged/reopened records,
one frame, clean confirmed Stop, no source fault/omissions. Local originals:
`/tmp/cansim-v2-batch.SYl1j1/` (synthetic, not a hardware capture).

Final `cargo xtask check` passes: 535 Rust tests, formatting, warnings-denied
lint and 189 Markdown files, `/tmp/cansim-v2-recording-cli-final.log`. Final
documentation receipts and whitespace checks pass; no production change after
that gate. No new native/platform/load/firmware/hardware acceptance is claimed.
After integration, stop this batch at the useful HIL feedback gate: freshly
confirm selected compatible gateway/ECU roles/ports, isolated 500-kbit/s
termination/shared ground, servo disconnected and ownership, then authorize
one finite receive/store/reopen run. No reset, flash, TX or retry follows from
this software receipt. UI remains deliberately open; guarded audit/native and
long-running chunk/index/rotation work remain later independent milestones.

Follow-up: a separately approved [2026-10-16 HIL run](../../hil/fixtures/session-v2-recording-2026-10-16.md)
now verifies one finite receive/store/reopen attempt at PR #47: 61 real frames,
465 acknowledged/reopened records and clean Stop. This extends acceptance only
to that selected low-rate bench run, not native UI, guarded audit or indefinite
storage. No runtime code changed for the evidence receipt.
