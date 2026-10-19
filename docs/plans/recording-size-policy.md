# L1a checkpoint — recording byte policy

Base `9f30ae4a7bd1634906e73ace2458187aa0e6fddd` (PR#95 integrated).
Branch `codex/recording-size-policy`. User approved long-running recording and
requires its size option in Settings. This checkpoint is the inward-owned pure
policy required by [L1a](long-running-recording-foundation.md), not an unused
native preference or a live limit-control implementation.

## Outcome and acceptance

Explicit positive maximum trace bytes, maximum cumulative run bytes, and
stop-versus-linked-next behavior produce a non-mutating append decision.
The caller supplies opening/link bytes, finalization reserve and all encoded
append bytes, including internal chunk/index overhead. Counts represent logical
artifact bytes, not filesystem allocated blocks or measured free space.
No production size default, format, filesystem, owner, transport or UI changes.

| Claim | Focused acceptance / near miss | Non-claim |
| --- | --- | --- |
| Validate before source/files exist | Zero limits/overhead and undersized policies reject; a total budget smaller than max trace is allowed if minimum structure fits | Disk-space preflight |
| Reserve closure space and include all candidate bytes | Exact fit succeeds, one byte over refuses or selects linked-next; oversized record refuses instead of endless rotation | Writer enforcement or format size calculation |
| Run budget does not reset at rotation | Charge old closure, new opening/link, entry and new closure reserve; exact total fit versus one byte short | Real segment publication/recovery |
| Pure assessment cannot create completion or authority | Decisions distinguish trace limit, total limit and invalid accounting; input unchanged; u64-boundary arithmetic cannot wrap | Source Stop, persistence ACK, hardware or actuator stop |

TDD: focused `cansim-physical` integration tests, one targeted review for byte
accounting/stop truth, then one final core gate. No native/frontend/HIL gates
needed because those boundaries are unchanged. Follow-up: segmented writer/
reader uses this policy; later live intake and Settings bind/persist it, with
no working-looking control before enforcement exists.

## Checkpoint

Nine focused contracts PASS after the expected missing-module red. Pure policy
and annotated public cost/usage boundaries are implemented; no disk or live
recorder consumes them yet. One targeted read-only review PASS for cumulative
costs, old/new closure reserves, u64 bounds and truthful API claims; reviewer
independently reran all nine contracts. Final core report PASS for runtime
`bbf23e5dbb2691bb737e00b2c464945429e6d67b` against the base above:
`cargo xtask check`, formatting/lint/tests and251 Markdown files,932992ms.
Before/after HEAD and clean Git samples match. Local receipt/logs:
`target/cansim/validation/1792444283349003000-94271-0/`.
No native/frontend gate was selected because those surfaces are unchanged.
No long-running, Settings-runtime, firmware/HIL or measured-load claim. The
physical incident remains open and separate.

Delivery: [PR#96](https://github.com/floewald/cansim/pull/96). Integrate the
verified head and synchronize main before the separate segmented-writer slice.
Receipt/link-only commits do not change tested runtime.
