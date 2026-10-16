# Explicit guarded v2 serial transport

Base `80f5b0a` (PR #64), branch `codex/guarded-v2-serial-binding`.
Continue the agreed software demo batch, not UI/panel/CAPL design or hardware.

## Outcome and boundary

Add a separately named guarded-v2 byte transport and explicit serial opener.
Keep receive-only v2 and legacy H1/H2 unchanged: no inferred profile, timeout
fallback, automatic discovery/open, arm, retry or generic CAN transmitter.
The guarded adapter permits only validated Discover/Start/Stop and the existing
fixed Arm/MoveTo/Disarm request grammar. It does not duplicate authority policy:
the application owner still validates exact scope, freshness, audit ACK and
expiry, and the gateway performs its own guards. A syntactically valid packet
is not permission or a matching firmware certificate.

Share private bounded serial I/O with the RX adapter, not a public raw-send
escape hatch. Preserve 115200 baud, 50-ms bounded reads, maximum 256-byte input
batches, exact byte forwarding and uncertain partial/flush-failure reporting.
Storage/ownership preflight belongs before the explicit opener; invoking it can
affect reset lines and is never a passive UI query.

## Evidence

- Red-first scripted-stream tests exercise actual shared C-produced capture
  and TX request vectors; the RX transport still refuses every TX request.
- Result/evidence/legacy/invalid packets cause no write or flush. CRC-correct
  payload near misses cannot bypass typed grammar validation.
- Short writes preserve exact original bytes, partial/flush failures report
  uncertainty without an application retry; idle/EOF/disconnect stay distinct.
- Private endpoint validation rejects empty/whitespace/control/oversized names
  before any OS opener. Do not call a valid real endpoint in software tests.
- One targeted review of grammar separation, no fallback/policy bypass and I/O
  failure behavior. Focused adapter suite, relevant final Rust/doc/diff gate.

No native setup binding, DTOs, CLI control runner, firmware change, hardware
access, device identity inference, throughput guarantee or physical TX proof.
After this, compose the existing owner/storage/profile through the native
application boundary without redesigning the panels. Fresh HIL remains opt-in.

## Checkpoint

- [x] Focused contracts and transport.
- [x] Review and final evidence.
- [x] PR integration/main sync; next native composition boundary.

Focused evidence: API contract failed before implementation; five new guarded
transport contracts and both existing RX contracts pass. The complete adapter
all-target suite and its Clippy check pass. Actual C vectors are forwarded
exactly; CRC-correct semantic near misses and legacy/incoming-only packets cause
zero writes/flushes. Read-only targeted plan/diff review PASS, no actionable
finding. No production opener or hardware was invoked.

Final gate at `4181196`: `cargo xtask check` PASS, 615 Rust tests, format/lint
and 210 Markdown files, `/tmp/cansim-guarded-serial-final.log`. Adapter all-target
suite: 63 tests PASS, `/tmp/cansim-guarded-serial-focused.log`; adapter Clippy
PASS. Later evidence receipts are docs-only. Native runtime, other platforms,
serial/reset behavior, firmware deployment and physical CAN remain unverified.

PR #65 integrated at `e702f0c`; local main synchronized and its tree matched
reviewed `36c6ccf`. Next prepare the headless cycle to obtain early fresh HIL
feedback on the new profile, then native composition without a UI redesign.
