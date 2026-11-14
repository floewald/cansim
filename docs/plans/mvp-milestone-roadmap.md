# From examples to a reusable engineering workbench

Updated 2026-11-15 after PR170/171. This page defines completion outcomes; the
[backlog](../backlog.md) owns priority and dependencies, the
[capability map](../product/capability-and-decision-map.md) owns current status,
and the [handoff](current-work.md) owns the next resumption step. A milestone
can require several bounded slices. It does not authorize implementation or HIL.

## Milestones and exit evidence

| Milestone | Observable outcome | Current gap |
| --- | --- | --- |
| Reusable virtual experiment | Open a portable project, run configured nodes, inspect original observations through UI or AI, stop/save/reopen the same run. | Configured-node recording and MCP access to that live configured owner; the motor recording mode already has a shared path. |
| Ticket regression workflow | Save explicit behavior/fault/assertions; reproduce a known failure and compare a correction with raw-linked evidence; preserve inconclusive results. | General scenario authoring/execution beyond owned LOCAL-001 cases. Jira prose is not executable behavior. |
| Sustained investigation | Record a declared workload with bounded memory, inspect historical ranges and diagnose interrupted/limited captures honestly. | Representative performance/soak, broader analysis and source-specific continuous FD integration. |
| Accepted physical provider | Same application workflow on an explicitly selected adapter with recorded capability, lifecycle and evidence limits. | C5 UI/API HIL acceptance; generic active operation, Vector Windows and physical LIN each have separate gates. |
| Shareable engineering tool | New engineer installs app/companion/examples, completes tasks and connects a compatible AI client without source checkout. | Installer/version/platform acceptance, accessibility and real-user review. Built-in MCP guidance alone is not an installer. |
| Real external workflow | Import supported company definitions/traces, run a supplied test and exchange evidence with selected CANoe/Jira versions. | Representative artifact acceptance, broader format profiles and live Jira auth/publication. |

The next combined software milestone is: **project → same identified run through
UI/AI → saved original evidence → repeatable regression**. Useful local tests
must remain possible without hardware, Jira or company access.

## Long-running recording milestone R2L

R2L means recording until an explicit stop/resource/failure boundary, not infinite
disk or guaranteed losslessness. Reuse the implemented
[segmented recording foundation](long-running-recording-foundation.md),
[native guarded recording](native-growing-recording.md) and
[managed virtual recording](modern-mcp-and-managed-virtual-recording.md).
Their supported profiles do not establish continuous C5 FD capture or configured
multi-node recording automatically.

Remaining acceptance selects sustained/burst rates, queue/memory/disk bounds,
slow-writer and overflow behavior, stop/drain/finalization and interrupted-prefix
recovery. Range inspection must not require loading an entire run. Chart
reduction does not remove canonical evidence. Hardware soak is separately
scoped; an old example duration is not a mandatory acceptance target for every
slice. Silent history deletion is not the default budget policy.

## Shared boundaries

- UI, MCP and scripts use application services and explicit workspace/run identity.
  A separate isolated test is labelled as such; it must not impersonate a live run.
- Definitions, model behavior, raw evidence, decoded views and audit remain distinct.
  ARXML describes communication data; it cannot invent missing ECU behavior.
- Virtual timing does not prove arbitration, controller ACK, electrical behavior,
  USB timing or an intermittent hardware fault's cause.
- Hardware authority, account publication and imported artifacts keep their existing
  contracts. A saved policy or ticket never grants live access.
- One useful workflow and its evidence precede broad protocol/format expansion.
  Human task reviews inform UI changes; no new docking framework is implied.

The [decision dashboard](open-fundamental-decisions.md) contains remaining
feature-specific choices. Earlier R0–R6 labels, dated ordering and original exit
criteria remain in the [roadmap archive](mvp-milestone-roadmap-history-2026-11-15.md).
They are historical context, not the current implementation queue.

<a id="current-delivery-order--2026-10-15"></a>
The original October delivery-order anchor is retained for old references.
Read [that snapshot](mvp-milestone-roadmap-history-2026-11-15.md#current-delivery-order--2026-10-15)
for historical evidence, or the current backlog for new work.
