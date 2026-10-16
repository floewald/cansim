# Measurement vocabulary and permission planning update

Base synchronized `a0250db`; branch `codex/measurement-run-planning`.
Documentation-only authority-boundary outcome following user agreement.

## Acceptance and non-goals

- [x] Use familiar Start/Stop measurement wording; identify Monitor only /
  Active simulation as Cansim labels, not CANoe's exact labels.
- [x] Connect/discovery/capture Ready never grants TX. Normal active Start may
  be the future deliberate scoped arming action, without per-frame approval.
- [x] Distinguish optional full trace from mandatory command audit. Optional
  trace failure/Stop does not itself revoke TX or stop simulation. The fixed
  guarded demo selects required audit; its failure latches new control off,
  preserving diagnostics/protocol-valid Disarm and admitted-work uncertainty.
- [x] Keep current wire names/one-use/expiry/retry/fault behavior unchanged.
  No UI-only relabeling, implicit grant renewal, runtime or hardware action.
- [x] One targeted policy-boundary review PASS, no actionable P1/P2.
  `cargo xtask docs` checks 195 Markdown files; whitespace/diff inspection PASS.

Owning direction: [measurement-run policy](../architecture/measurement-run-policy.md).
Safety, glossary, shared-session plan, backlog, roadmap and current-work route
to it. No instruction/skill-routing or root AGENTS authorization change.

| Boundary | Rule / near miss | Evidence / non-claim |
| --- | --- | --- |
| Operator Start → application intent → wire | Explicit scope/active mode, not Connect or capture Ready | Contract inspection and targeted review; no implemented run permission |
| Trace/audit → control | Optional failure differs from required-audit failure; Stop trace cannot detach audit | Accepted failure matrix and future composition checks; no persisted audit schema yet |
| Product labels → existing bench | Do not make one-use grants reusable by renaming | Source-backed status and review; no wire/UI/runtime mutation |

## Next implementation preparation

Continue V2.3's guarded host migration using the existing RX owner/admission and
actual C guarded-runtime fixtures, not a parallel handshake engine. First select
the smallest source-shared guarded-evidence seam: explicit RX-only default,
same bootstrap/read-boundary/sequence rules and typed TX evidence on the shared
horizon. Observation of a grant/result must never itself authorize a host
command. Then add the bounded pending-command/dispatch reducer and persisted
required-audit barrier before exposing any physical target action.

Keep the fixed demo one-target scope while doing this. Full normal active-run
permissions, cyclic output and profile-specific audit-fault behavior stay later
work; do not invent a general lease or automatically re-arm after expiry. Each
behavioral checkpoint needs red-first tests and real C producer → Rust owner
composition with valid/invalid correlation and unknown outcomes. No connected
device access or firmware change is implied by this ready direction.

Final evidence for this docs-only slice is `cargo xtask docs`, diff inspection
and the named read-only review. Do not repeat the unchanged 542-test Rust gate.
