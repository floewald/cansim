# First local virtual automation / MCP tracer

Date: 2026-10-26. Branch: `codex/servo-workspace-demo`, checkpoint base
`778d384`, integration base `0ef2118`. User explicitly prioritizes this slice
before WT4b managed recording. No push, merge or hardware action is included.

## Outcome and non-goals

A compatible MCP client can launch a local stdio process, discover its bounded
version1 API, inspect a validated virtual motor workspace, and (only with an
operator-supplied launch flag) explicitly open/start/action/advance/stop a run.
The adapter reuses `MotorWorkspaceSession`, the same application engine as
Bench. It owns a separate session, not the GUI's live owner. No runtime Python,
shell, client-selected files, network listener, serial, Arm, reset, flash,
generic CAN send, physical adapter or cloud upload tool exists.

Read-only is the default. An optional workspace file is selected by the operator
at process launch; inline inert documents use the existing strict16KiB parser.
One current run, process/connection-scoped tokens, running-replacement refusal,
explicit new-run invalidation and last64 original observations bound exposure.
Existing60s/256input limits and1..1000ms explicit stepping remain unchanged.
Finite in-memory call receipts distinguish requested operations from raw CAN
evidence and durable audit. EOF drops the process-owned simulation; it neither
advances virtual time nor claims saved data. Recording remains WT4b.

## Protocol / ownership

MCP stdio uses newline-delimited JSON-RPC2.0, protocol2025-11-25, initialization
then initialized notification, tool schemas and structured/text results.
Input lines are bounded before parsing. Invalid or unknown arguments fail
without invoking the engine. No batch requests, subscriptions, task execution,
server requests or external I/O are advertised. Execution is serialized and
bounded synchronous work; cancellation cannot roll back a completed command or
preempt a running call. No automatic retries. Client disconnect frees memory.
The host decides whether to expose a workspace and whether to permit virtual
mutation; workspace text is untrusted data, not tool instructions. Clients may
send returned content to their model provider: local transport is not a privacy
guarantee for the client. No persisted authority or cross-process ownership.

| Boundary | Producer / consumer | Owner / failure | Composition evidence |
| --- | --- | --- | --- |
| Python JSON → strict reader → API | Existing versions1–3, fixed motor profile | Parse before install; invalid leaves current run intact | Generated cyclic input through real process |
| API → application engine | Explicit token and operation; same session as Bench | Single process owner, stale/refused mutation leaves state unchanged | Equal direct/API sequences, raw timestamps/payloads/status |
| MCP → API → JSON result | Declared tool schemas, bounded original references and decimal clocks | Read-only default, strict args, initialized gate | Real stdio handshake, tool calls, invalid near misses, EOF |

## Acceptance and evidence

1. Read-only discovery/inspection never starts or advances a session; mutation
   tools are absent and refused without launch permission.
2. Current-token-only lifecycle; wrong-order, stale token, invalid actions,
   out-of-range steps and running replacement fail without hidden recovery.
3. Equal engine and API sequences preserve exact observations/status/times;
   omitted raw rows are explicit, never reported as bus loss or saved recording.
4. Real subprocess accepts actual generated cyclic JSON, runs high/100ms/Stop,
   returns five command frames and raw-linked status actual8/target600.
5. Malformed/oversized messages, unknown methods/fields and pre-init calls do
   not mutate; stdout contains protocol messages only. EOF exits successfully.
6. Guide includes generic client launch configuration, trust/bounds/non-claims;
   backlog/status/handoff accurately separate implemented from pending work.

One targeted read-only adversarial review covers transport authority and stale
ownership. Stop after PASS or bounded finding closure. Focused tests first;
final core gate once, reassess at ten minutes. No frontend/native/HIL claim.

## Receipt

Implementation and verification are complete for the bounded software scope.
Application contracts pass3tests, adapter/protocol contracts pass4tests,
and both real-process compositions pass: actual Python-generated cyclic JSON
→ strict reader → MCP subprocess → original timed engine observations and
raw-linked600/8status, plus launch-selected read-only file/unsupported options.
The maximum-run/bounded-response regression passes, including64 retained raw
rows, exact omissions,64 operation receipts and unchanged raw/status links.
Source logs: `target/cansim/automation-application.log`,
`target/cansim/automation-mcp.log`, `target/cansim/automation-mcp-final.log`.

Full `cargo xtask check` passes with exit0:743 executable tests, doctests,
formatting, strict all-target core Clippy and278-file Markdown validation.
Log: `target/cansim/automation-core-check.log`. The separate focused strict
application/adapter lint also passes: `target/cansim/automation-lint.log`.
After the broad gate, only documentation and the New run tool-description copy
changed (`when not Running`, matching existing behavior). The4 MCP contracts
are rerun for that copy change; no other engine, parser, authority, dependency
or test semantics changed. Reuse the unchanged whole-core evidence, not another
full suite for the receipt edit. Final docs/diff results are retained in
`target/cansim/automation-docs-final.log`.

Targeted reviewer `/root/automation_boundary_review`: plan and implementation
PASS, no actionable P1/P2 for transport authority/ownership/bounds. No extra
review gate or hardware action. Input policy is independently enforced by the
application owner, not merely tool visibility. Tokens include a server-instance
prefix externally; opaque numbers are scoped inward to one connection.

No real AI-client settings/UI compatibility walkthrough, desktop attachment,
recording save/reopen or HIL is claimed. Next smallest product slice is WT4b
managed virtual recording/save/reopen, then read-only recording tools over this
API. Fetched `origin/main` still matches integration base0ef2118. Recommend
integration as a **software-only workspace/UX/API milestone**, not acceptance
of the physical servo demonstration or incident#86. The user asked for a
recommendation, not a push/merge; keep that decision explicit. The current full
pass replaces the need to repeat the earlier interrupted WT4a gate on unchanged
code; historical interrupted logs remain incomplete, not retroactively green.

## Cross-cutting delivery rule — 2026-10-26

User elevates AI operability to a core product pillar across the whole workbench.
Related documentation-only checkpoint from `a2c9483` on the same branch: product
vision owns the target; the harness owns one AI/API impact entry per slice;
AGENTS and the PR checklist route contributors to it. Backlog explicitly retains
the separate-owner and broader workflow gaps. No runtime, tool permissions,
HIL authority, skill selection or gate command changes.

Acceptance checks: a new recording feature needs shared-service API access or
an explicit named deferral plus its contracts/examples/tests; a CSS-only change
can record presentation-only without inventing a tool; physical API parity
cannot grant Arm/open/reset authority. These policy walkthroughs and focused
Markdown/diff validation replace any unnecessary rerun of the unchanged743-test
runtime gate. No extra reviewer or presentation rebuild is required for this
workflow clarification. Documentation verification receipt:
`target/cansim/ai-delivery-policy-docs.log`.

Verification: all three policy walkthroughs pass manual inspection; the
278-file documentation check and full diff whitespace check pass. No product
capability/API behavior changed, so the existing runtime evidence is reused.
