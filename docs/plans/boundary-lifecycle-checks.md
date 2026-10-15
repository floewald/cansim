# Behavioural dependency checks — small harness improvement

Base: synchronized main `19dd17b`, branch `codex/boundary-lifecycle-checks`.
Preserve unrelated backlog edits. User approved a low-overhead harness addition
after the startup source analysis; this slice changes documentation only.

## Outcome and checks

- [x] Existing slice/evidence matrix gains one affected-boundary row, not a
  required new document or whole-repository dependency inventory.
- [x] Lifecycle/identity/order, ownership, buffering, reconnect and uncertainty
  are checked where applicable; no universal transport state machine mandated.
- [x] Selected interaction uses actual producer/consumer composition evidence,
  rather than two independently handwritten compatible fakes.
- [x] Existing focused/final gates and review are reused; no extra review,
  CI job, framework, runtime change or routine full-suite requirement.
- [x] Markdown gate (160 files) and diff check PASS; docs-only delivery.

The reusable lesson is the gateway's active-stream refresh versus a fresh
host's pre-capability guard. Existing tests separately validate both behaviours;
this slice does not add the missing combined regression, select a new protocol,
relax fault latches or resolve historical startup causes.

## Next incident work — not implemented here

1. Capture the unchanged warm-attach baseline under the
   [startup checklist](../../hil/docs/startup-verification-checklist.md).
2. Select an explicit fresh-session versus refresh contract, preserving old
   evidence, ordering and separate transmit authority.
3. Add one producer-to-consumer regression using the existing portable C and
   Rust codec seams, repair the selected lifecycle, then verify the named HIL
   case under fresh authority. No speculative reset/reflash in this docs slice.

CLI preparation is separate from acquisition. On 2026-10-15 the operator
reconfirmed unchanged roles/wiring/probes and absent servo, and is arranging
to close PulseView. Do not seize its USB handle or close it automatically;
acquisition waits for closure/ownership verification. No hardware attempt or
success is claimed by this plan. The accepted scope is one bounded,
receive-only paired observation, not Arm/target/reset or repeat-until-green.

Checks: inspected the harness diff against all four scope checks above; no
skill-selection or authorization rules changed. No runtime suite or additional
review round for this docs-only addition. Hardware evidence belongs in its
separate local run receipt, not this software-process acceptance claim.
