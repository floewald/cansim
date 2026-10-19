# Compact validation receipts

Base: `4566d81ddac004b836a55c973b994b1e4e7b3a69`.
Branch: `codex/compact-validation-receipts`.

## Outcome

Keep the resumption pointer short, preserving its previous contents in a linked
same-directory archive. Add `cargo xtask report <core|native|frontend>` as an
explicit opt-in wrapper of existing software gates, not another gate policy.
No dependencies, hosted CI activation, hardware, retries or automatic selection.

## Acceptance and evidence

| Claim | Evidence / near miss | Non-claim |
| --- | --- | --- |
| Only selected existing commands run, in order | Plan tests; unknown/duplicate profile rejected before execution | Automatically sufficient test selection |
| Failures cannot look green | Inject success, nonzero exit and spawn error; later steps remain not-run | Crash-proof journal or process cancellation |
| Quiet execution retains full output | Real subprocess writes stdout/stderr to new local log | Sanitized/shareable logs |
| Receipt identifies inspected Git state | Start/end HEAD, porcelain status and tracked binary diff; change invalidates overall acceptance | Untracked file contents or changes reverted between samples |
| History survives shortening | Byte-identical archived body and Markdown checks | Semantic truth of historical checkpoints |

Receipts live in a unique ignored `target/cansim/validation/` directory. Persist
not-run rows before starting; running rows remain running after interruption,
never inferred passed. Reports are local observations, not reusable CI proof.
One targeted review covers false-green reporting and unchanged gate semantics.

## Batch checkpoint

This tooling slice precedes a separate explicit save/load CAN-bindings slice.
Native UI/HIL acceptance waits for the operator; no automatic connect on load.

## Verification

Runtime `24d1a46`: six red-first/focused wrapper regressions PASS, one targeted
read-only review PASS, archive SHA-256 identical to the former handoff.
`cargo xtask report core` PASS in 402565 ms, including the unchanged core gate
and 247 Markdown files. Receipt confirms clean before/after Git samples at the
tested commit. Logs are local under `target/cansim/validation/`.
No native/frontend gate was selected for this Rust-tooling-only slice; real
subprocess tests exercise log routing, while complete native/frontend profiles
remain opt-in. No Windows/Linux runtime, hosted CI or hardware acceptance.
