---
name: cansim-continue-delivery
description: Continue an authorized Cansim implementation batch across sequential verified slices and PRs until its agreed outcome or a real decision gate. Use for keep-going or multiple-slice requests, not a single isolated change or diagnosis-only request.
---

# Continue an agreed delivery batch

Read root `AGENTS.md`, the complete
[harness](../../../docs/engineering/harness.md) and
[Git workflow](../../../docs/engineering/git-workflow.md). Inspect actual Git/PR
state and the [current-work pointer](../../../docs/plans/current-work.md) before
resuming. Use [deliver-slice](../cansim-deliver-slice/SKILL.md) for each outcome;
this skill changes continuation, not its implementation or verification rules.

## Establish the batch

Use the user's agreed outcome and plans to identify the ready, in-scope slices,
acceptance evidence, non-goals and decision gates. Clarify only ambiguity that
materially changes the work. The whole backlog is not implicit authorization.
Keep a short batch checkpoint in the existing plan/current-work pointer: target,
completed PRs, next eligible slice, pending decisions and exact resume action.
Honor any user-specified count, time or resource limit; invent none.

## Repeat the existing delivery loop

1. Complete one independently mergeable slice with its focused tests, required
   review and final relevant gate. Do not combine the batch into a giant PR or
   rerun unchanged full suites at every internal checkpoint.
2. Commit, push/create a PR and merge only under applicable authorization and
   the Git workflow. Attach each created PR to the chat. Verify the tested
   head/base, integrate, then synchronize `main` before starting another branch.
   Waiting for integration authority is not permission to stack branches.
3. Update the durable checkpoint and give a concise progress update. A merged
   PR or returned subagent is a checkpoint, not a reason to finish the turn or
   request another routine "go on" while approved ready work remains.
4. Select the next in-scope slice whose dependencies are satisfied. An open UI
   decision can wait while independent, already-approved software work proceeds;
   do not guess the decision or invent unrelated work to stay busy.

At a restart, reconcile the checkpoint with Git, PR state and saved evidence.
Resume the incomplete phase; do not reimplement merged work or repeat unchanged
checks merely because context changed. Revalidate affected evidence when the
head, base, inputs or contract changed.

## Stop honestly

Stop when the outcome is achieved, the user stops/pauses work, a resource limit
is reached, or no eligible work remains without a material decision, missing
authority or external input. Leave a safe resumable checkpoint, not a claim of
completion because budget ran out. Report PRs, checks, non-claims and the next
decision/action once at that stopping point.

Batch scope never grants hardware access, flashing, transmission, actuator
control or fault retries. Route physical work through `cansim-hil-verify` with
current permission/preflight. Diagnose unexpected behavior through
`cansim-diagnose`; repairs still need to be in the authorized scope.

This skill defines a workflow, not a persistent scheduler. If the user explicitly
requests a Goal, use available Goal tools with the same measurable outcome and
constraints; set a token budget only when explicitly requested. Do not create a
Goal, recurring automation or self-messaging loop merely from loading this skill.
