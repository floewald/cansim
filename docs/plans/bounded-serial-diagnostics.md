# Bounded serial startup diagnostics

Base: `fd7eec0a6dabddfe63f24b9ba2972e74df95127e`;
branch: `codex/bounded-serial-diagnostics`.
Parent: [evidence readiness](startup-evidence-readiness.md).

## Outcome and limits

Add opt-in original I/O evidence to the existing single-owner H2 bench. A
transparent Read/Write wrapper retains a bounded prefix in memory; export
occurs after the worker closes, never from a second serial reader. Preserve
read chunks, exact offered write bytes and accepted partial-write counts,
write/flush failures and monotonic call start/end times. Joining successful
write prefixes reconstructs host-accepted requests and their correlation IDs;
neither success nor flush proves device receipt. Parser diagnostics stay in
the existing separate typed console log.

Use validated byte/event/time ceilings. On exhaustion retain the original
prefix with an explicit first truncation reason; do not clear faults, stop
ordinary intake or add retries. No per-read disk I/O. Export errors must be
visible, and an existing output must not be overwritten. Export is a private
versioned diagnostic text artifact, not a CAN recording or crash-durable log.
Capture timestamps are relative to capture creation, not worker/device clocks.

Non-goals: parser alignment repair, firmware change, new dependencies, UI,
automatic reset/control, durable audit, indefinite recording or physical run.
Diagnostic mode is receive-only and refuses the control flag. No new physical
permission is inferred from this software implementation.

## Evidence matrix

| Claim | Focused evidence / near miss | Still unproven |
| --- | --- | --- |
| Transparent original read boundaries | Fixed chunks, timeout, EOF, errors; identical caller bytes/results with capture on/off | USB/electrical delivery |
| Honest request/write evidence | Encoded capability request, short writes then error, failed flush; no wrapper retry | Gateway receipt or actual timing |
| Bounded prefix, visible incompleteness | Exact byte/event/time limits and invalid configurations; subsequent I/O unchanged | Representative load and process-crash retention |
| Bench integration and export | No-control argument guard, exclusive output creation, export failure, real codec preserves damaged tail/fault latch | Actual rejected startup bytes/root cause |

TDD with focused adapter/entrypoint tests, one targeted adversarial review of
transparency, retention bounds and startup/error export, then `cargo xtask check`.
No desktop/firmware suite unless those surfaces change.

## Checkpoint

- [x] Failing regressions and bounded transparent capture.
- [x] Bench opt-in/export, documentation and targeted review PASS.
- [x] Final gates, verified commit/PR/integration: [PR #16](https://github.com/floewald/cansim/pull/16), main `4ed9432`.
- [x] Authorized original-byte HIL capture: [findings](startup-capture-findings.md).
  Export succeeded; clean receive acceptance failed. Root cause/repair open.

Resume: `cargo test --locked -p cansim-esp32-serial --test serial_diagnostics`.
Historical startup cause remains unknown. After this slice, obtain fresh
preflight/capture, then select a repair only from discriminating evidence.

## Evidence receipt

Four initial capture assertions failed against the transparent/no-retention
scaffold, then passed with bounded retention. The diagnostic CLI opt-in test
failed before argument support, then passed; no production parser/firmware
repair is claimed. Six capture contracts now prove exact chunks/results,
short-write uncertainty, whole-event limits, backwards-clock near miss,
export failure and recorded-byte replay through the real decoder. One unit
test covers observer poison without replacing I/O success. Seven bench tests
include control incompatibility, no overwrite, failed initial capability
export and explicit uncertainty/console guards. Existing seven duplex contracts
remain unchanged and pass.

The one adversarial reviewer returned PASS, no actionable P1/P2 findings, for
transparency, bounded retention, startup/error export, one-owner shutdown and
no extra authority. The initial full gate found one collapsible-if lint;
the local correction passes focused Clippy. Final `cargo xtask check` PASS
(145 Markdown files), help smoke PASS without serial open, diff check PASS.
No HIL/native/firmware/load evidence.

Tested code: `ab8805a`; later receipt edits are Markdown only. The final core
gate includes all 46 serial/duplex/capture/bench checks. Software is ready for
PR/integration; inspect actual Git state before resuming. After integration,
the next action is a separately authorized original-byte capture, not more
synthetic regeneration or a speculative production startup fix.
