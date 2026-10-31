# Preserve the first fault without a CAN status call

The R6 receive-only attempt left GPIO32 and GPIO33 high and did not answer a
same-owner fault query. The existing handler calls `twai_get_status_info` before
recording its RAM fault; that call might block, but the observed marker ordering
does not establish that it did. The incident's root cause remains unknown.

Outcome: after a handled platform fault, latch its original context without a
CAN status SDK call, then retain existing fail-closed behavior and passive
query rules. Use a documented nonzero internal status-unavailable code rather
than claiming a driver error. This trades an optional post-detection CAN
status snapshot for avoiding a potentially blocking call on the fault path.
No reset, retry, watchdog change, hardware operation or root-cause fix is in
scope; a stuck clock, UART or other failure can still prevent a report.

| Claim | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Original context is latched without status sampling | producer to real fault collector, first wins, failed state and no CAN authority; clock failure suppresses time | Actual SDK/hardware behavior and timing |
| Missing status has an explicit meaning | codec/JSON show the documented sentinel; ordinary SDK failures remain distinct | HIL retrieval and pre-fault CAN state |

AI/API impact: no product capability change; the existing explicit structured
diagnostic query carries the sentinel. No new physical authority is granted.
Tests are software evidence only. One targeted review checks fail-closed
ordering and false claims, followed by standalone and core gates.

## Offline checkpoint

The existing guarded firmware path now omits the optional status call and
records `-1402` as a producer-specific disposition. The existing wire format
cannot distinguish a foreign SDK error with that number; the CLI explicitly
labels the ambiguity. A targeted review found no new control authority and
identified that collision, covered by the consumer regression. The retained
marker and clock accesses still precede the RAM latch and may themselves
block; this change does not guarantee a response for those failures.

Standalone all-target tests and strict clippy, and `cargo xtask check` passed;
a guarded R6-feature
development ESP build succeeded at
`hil/artifacts/fault-latch-development-20261029/` with `source_bound=false`.
It is not a deployable source-bound receipt. Nothing was flashed or opened.
Root cause and on-device behavior remain unproven.
