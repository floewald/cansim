# Continuous delivery workflow skill

Updated: 2026-10-16. Workflow-only slice, not an application or HIL change.

## Outcome and scope

Reduce repeated "go on" prompts by routing an agreed batch through sequential
verified PRs. Branch `codex/continuous-delivery-skill` starts from synchronized
main `8a47c61588b064dca95dac4a2f246cea612b635d` (PR #43).

Acceptance:

- Repository skill distinguishes multi-slice continuation from a single change.
- Each PR retains the existing verification, authority and main-sync boundaries.
- Saved checkpoints prevent repeated implementation after interruption.
- Real decisions/authority/resource limits stop the batch; no automatic Goal,
  scheduled job, hardware action or broader backlog authorization is introduced.
- Structural/link checks and fresh-context behavioral routing evaluation pass.

Use the docs fast lane with a focused authority/continuation scenario evaluation,
not unchanged Rust/frontend runtime suites. The skill routes to the existing
delivery skill and authoritative Git/harness rules instead of duplicating them.

## Evidence and checkpoint

Both changed skills pass Skill Creator `quick_validate.py` using the existing
`hil/.toolchains/espressif/python_env/idf5.5_py3.12_env/bin/python` (no install).
All linked skill targets exist. `cargo xtask docs` checks 186 Markdown files;
`git diff --check` passes. Unchanged runtime suites are intentionally not rerun.

One fresh-context, read-only evaluator exercised all seven
[continuation cases](../engineering/skill-routing-checks.md#continuation-cases)
without the expected-answer table: continue eligible sequential/independent
software, stop at withheld integration or physical authority, resume incomplete
work rather than merged work, respect single-slice scope and create no unsolicited
Goal/automation. It made no edits, builds, hardware calls or Git mutations.
Its one finding was overly broad wording about pending UI discussions in the
standing merge policy. Clarified that the decision must affect the slice's
scope, acceptance, dependencies or integration; no new merge permission granted.

New-session automatic discovery and an actual multi-PR autonomous run are not
proved by this read-only scenario evaluation. No application, native, load,
firmware or physical behavior changed or was verified in this workflow slice.

## Return to implementation

PR #43 integrated [background RX](session-v2-background-rx.md) at `8a47c61`.
The next agreed software boundary is bounded recorder attachment to that owner,
without a second serial reader, file I/O under the view/port lock, or writer
join under that lock. Hardware/Bench UI decisions and fresh HIL authorization
remain separate. This workflow slice does not implement that boundary.
