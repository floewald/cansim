# Engineering harness

## Principles

- Acceptance criteria before a meaningful behavioral, architectural, or risky
  slice.
- TDD by default for non-trivial domain behavior and all bug fixes.
- Tracer bullets before committing to an uncertain transport, timing, file
  format, throughput, or UI-rendering design.
- Small vertical slices; no speculative plugin or protocol architecture.
- Visible module boundaries, comments explaining *why*, and measurements before
  optimization.

## AI/API impact check

AI-operable workflows are a [product requirement](../product/vision-and-scope.md#ai-operable-by-design),
not a one-off MCP feature. For each meaningful slice, put one short automation
impact entry in its existing plan/acceptance evidence; do not create a separate
review process or run extra full gates merely for this entry:

- **Coverage:** identify the user intent, observable state/result and structured
  application operation an AI/script client needs. Default to delivering that
  access in the same vertical slice. Record `covered`, `presentation-only`,
  `no product capability change` (with a reason), or an explicit bounded
  deferral with a named backlog item and missing acceptance.
  Presentation-only means gestures/visual styling, not hiding configuration,
  panel definitions, analysis or execution behind GUI-only actions.
- **Shared truth:** UI and API call the same application services and resolve
  explicit workspace/session identity. Do not duplicate engine rules or silently
  act on a different run. Existing separate-owner limitations must stay visible.
- **Contract and documentation:** update affected schemas/tool descriptions,
  reference/guide and a small working example in the same change. Describe
  inputs, outcomes/errors, units/clocks/raw references, bounds, ownership,
  cancellation/retry semantics and permissions where affected. Keep unsupported
  capabilities and client/privacy assumptions explicit; do not require RAG or
  embedded chat to understand supported operations.
- **Evidence:** exercise the actual API-to-application boundary for changed
  behavior, reusing existing composition tests. Check equivalent user intent
  gives equivalent evidence, plus the relevant invalid/stale/unauthorized case.
  A manual GUI success does not establish API coverage, or vice versa.
- **Authority:** AI capability is not permission. Keep the same preflight,
  resource ownership, explicit approval, required audit and fault latches as
  human operation. No automatic physical access, Arm, reset, flash or retry is
  authorized by API parity. Pure UI polish needs no hardware/API control tool.

Review this entry during the already-required scope/review and docs checks.
Closing a slice updates its coverage/gap status, examples and backlog together;
do not leave an implemented UI feature indefinitely labelled "AI later".

## Explanatory comments

Code should leave the next maintainer enough context to change it safely.
For new or meaningfully changed code, add concise comments where the reason
cannot be inferred from names and structure alone:

- Explain intent, invariants, non-obvious ordering, units/time provenance,
  safety constraints, and deliberate trade-offs or limitations.
- For guards and workarounds, explain what failure they prevent and, where
  useful, link to the relevant contract, ADR, or regression test.
- In tests, explain a non-obvious scenario's purpose and what defect it detects;
  do not just paraphrase the assertions.
- Keep local reasoning beside the relevant code. Put broader design rationale
  in architecture documentation and link to it instead of duplicating it.
- Update or remove comments when behavior changes. Comments must describe the
  actual implementation, not imply guarantees the tests or hardware have not
  established.

Do not annotate every line or restate obvious operations. Prefer clear names
and small functions first; use comments for the remaining **why**. During an
already-required review, check these explanations alongside correctness. This
does not require a separate review round or a repository-wide comment rewrite.

## Delivery lanes

Use a fast lane for a narrow, low-risk UI or documentation slice: write 3–5
observable acceptance checks, run targeted validation, then one final relevant
gate. Use a deep lane for transports, concurrency/timing, recordings, decoding,
simulation, diagnostics, performance-sensitive paths, or physical transmission:
write a fuller plan, define non-goals and performance expectations, and review
the plan before implementation. A deep lane receives one targeted adversarial
review of its plan or completed diff; it does not automatically justify several
parallel reviews of the same question.

## Efficient evidence discipline

Engineering time and context are finite resources. A slice should obtain enough
evidence to make its next decision, then move forward; it must not turn routine
implementation into unbounded rediscovery.

### Model and context budget

User-selected working preference: use **GPT-6.1 Terra** for scoped implementation,
UI work, tests, documentation and bounded reviews when available. Reserve
**GPT-6 Astra** for a named difficult reasoning risk or a demonstrated failure
of the lighter model; explain escalation before spending another agent pass.
This is a routing preference, not proof of equal quality on every task. Keep
the same acceptance tests and independent-review requirements. Use the lightest
reasoning setting that meets them; do not default every job to maximum effort.

When delegation is authorized, prefer a fresh-context agent with the bounded
task, owning contracts and exact paths instead of cloning the entire chat.
Do not launch agents just to monitor tests. Read stable instructions once,
keep full logs out of chat and return compact evidence rather than repeated
passing output. Waiting on tests is not itself model work; avoid repeatedly
reanalyzing unchanged state. Preserve a concise on-disk handoff before a limit
or session transition. Report measured usage only when telemetry is available;
do not invent a token/cost breakdown or equate API prices with plan allowance.

Compare representative accepted outcomes, rework and elapsed time before
claiming model equivalence. See [official OpenAI model-selection guidance](https://developers.openai.com/api/docs/guides/model-selection).

Start with the [documentation routes](../README.md) and, for resumed work, the
[current-work handoff](../plans/current-work.md). Load the selected contracts,
not the entire documentation tree. Read selected instructions completely and
expand when a changed dependency or safety boundary warrants it. Keep stable
contracts in their owning documents, execution evidence in slice/run records,
and only the next-action pointer in the handoff. Update that pointer whenever
the active track changes; do not copy entire implementation histories into it.
The [repository skills](../README.md#recurring-agent-workflows) route recurring
tasks here; they are not an additional rulebook. Evaluate changes to their
selection/authorization behavior using the [routing checks](skill-routing-checks.md).

- State one immediate outcome, non-goals, and the smallest acceptance checks
  before starting. Keep a short decision record and link to it instead of
  repeatedly re-explaining settled architecture.
- Use the smallest useful loop: implement, run focused tests, inspect the
  result, then run one relevant final gate. Escalate to a broader gate only
  when the targeted result or changed boundary warrants it.
- Split a deep lane into independently compilable checkpoint slices when its
  implementation changes more than one boundary. A checkpoint has one narrow
  outcome, a focused test, `git diff --check`, and a local commit; it does not
  automatically run the full workspace gate. Run `cargo xtask check` once at
  the completed deep-lane feature/merge boundary, or earlier only when a
  change affects the whole workspace or a safety boundary.
- Keep an interruption handoff in the plan or commit message: current branch,
  accepted checkpoint, exact next focused command, and intentional non-claims.
  On resumption inspect that worktree first; do not regenerate an unfinished
  implementation from its broad plan.
- Give every review a named risk and a stop condition. Default to one reviewer
  for a deep lane; add another only when it covers a genuinely independent
  risk or the first review finds a material safety/semantic gap.
- When a review finds a reusable P1/P2 defect, add the smallest regression at
  the layer where it can be proved, verify the repair once in a focused
  follow-up, and record the general rule in the
  [harness lessons learned](harness-lessons-learned.md). That follow-up closes
  the same review finding; it is not an automatic extra review round.
- Do not run parallel agents merely to restate the same architecture. Share
  the current decision and ask each reviewer a narrow, independent question.
- Summarize successful commands by purpose and result. Keep full build logs in
  their ignored build directory; surface only the decisive failure, warning,
  artifact, or final status. Do not spend conversational context on routine
  third-party compilation output.
- Use the optional [compact validation receipts](../development/local-quality-gate.md#compact-local-receipts-opt-in)
  when a final software gate needs saved logs/status. Select profiles explicitly;
  the wrapper does not change acceptance or infer that unrun checks passed.
- Pause for a user decision when it changes product scope or a foundational
  choice. Otherwise make the narrow documented assumption and continue.

The final handoff for a slice records the changed artifacts, acceptance/gate
results, intentional non-claims, and the next smallest useful step. This is the
lessons-learned record for both success and failure.

### Gate scope, time and context budget

Choose the gate before running it, using the current checkpoint's acceptance
boundary rather than the size of the backlog:

| Boundary | Required evidence |
| --- | --- |
| Internal checkpoint | Named focused regressions, the affected producer/consumer composition, formatting/diff and relevant docs checks. Commit only the verified checkpoint with its pending feature work explicit. |
| Completed feature | One risk-appropriate final gate. A completed deep-lane feature normally runs the full core check, plus the changed desktop/firmware surface. Narrow docs/UI-only work does not acquire unrelated Rust/HIL gates. |
| Integration/demo milestone | Current feature evidence against the actual head/base and full integration checks where required by scope. Reuse unchanged evidence rather than repeating it merely for a receipt-only edit. Hardware claims retain separate HIL gates. |

At ten minutes of validation, reassess scope and remaining value. This is a
decision point, not an automatic timeout/pass or permission to skip a failing
test. Continue a required integration gate with a reason, or interrupt only
the owned optional/broader checkpoint run and record it **incomplete**. Do not
kill an unrelated process or hardware owner. If a required gate remains undone,
the feature/integration is not fully accepted; a narrower verified checkpoint
may still be committed. Never alter production deadlines to fit this budget.

Keep the gate's model context compact:

- Read each selected contract completely once; reuse it while unchanged rather
  than repeatedly loading it. Expand only for a newly affected boundary.
- Keep full logs in the ignored validation directory. Use the existing
  [compact receipt profiles](../development/local-quality-gate.md#compact-local-receipts-opt-in)
  for selected final gates. Focused commands can retain equivalent local logs;
  no new runner, dependency or background automation is needed.
- Inspect one decisive failure excerpt, or a completion summary with verdict,
  duration and log path. Do not repeatedly paste passing test names or unchanged
  log tails into context, or rerun a gate solely to get a smaller output.
- Reuse a passing check only while its source/dependencies, inputs, command flags
  and integration boundary remain applicable. Changed behavior gets its affected
  checks again. Not-run/interrupted/failed remain distinct from passed.
- Keep one named risk review for a deep lane and a bounded finding closure.
  A long gate is not a reason for another architecture/review cycle. Give short
  progress updates without narrating every passing case or polling unchanged logs.

This changes execution discipline, not test semantics, source/HIL evidence,
permission, push/merge approval, or the existing definition of a completed feature.

## Test pyramid

For unexpected behavior, use the [diagnostic analysis workflow](diagnostic-analysis.md):
preserve evidence, distinguish fault layers, test a falsifiable hypothesis, and
repair only the demonstrated defect. Record unknown causes as unknown.

1. Many deterministic domain tests for frame semantics, filters, DBC decoding,
   scheduler behavior, recording, replay, and virtual ECUs.
2. Integration and contract tests across virtual transport, serial framing, and
   interchange fixtures.
3. Thin desktop end-to-end tests for essential workflows.
4. Explicitly opt-in ESP32 hardware-in-the-loop tests.

Coverage is a blind-spot detector, not a percentage game. Risky features and
bug fixes must add tests at the lowest layer that proves the behavior.

### Names describe scope, not four mandatory suites

| Scope | Example |
| --- | --- |
| Unit | CRC calculation, one validation rule or reducer transition. |
| Module integration | Framing plus envelope validation; sometimes called unit integration. |
| Component | Gateway runtime with its real queue, session and writer seams. |
| Component integration / contract | Actual C-produced bytes through the Rust consumer, not independent matching fakes. |
| System / HIL | Selected host/firmware/hardware loop; separate native/UI and physical claims. |

A Rust integration-test file is a packaging choice, not automatically system
evidence. One test may cover several scopes. Select the smallest checks for the
changed risks; do not duplicate a scenario at every level or run all levels for
every edit. Verification checks stated rules; validation checks whether those
rules meet the intended engineering workflow. Both need explicit non-claims.

## Provider–consumer integration across boundaries

Dependency direction and passing tests of each half do not prove that
collaborating components agree. For a meaningful change to a provided/consumed
contract, add a short boundary row to the existing slice plan/evidence matrix;
do not create another mandatory document. This applies above transports too:
writer → reader, decoder → application, application → desktop DTO, project
validation → simulation runtime, and future panel/action bindings.

| Boundary | Producer guarantee / consumer assumption | Owner and failure rule | Composition evidence |
| --- | --- | --- | --- |
| Selected interface | Shape/version, identity, units/clocks, ordering and meaning of success | Who owns mutation/lifetime; bounds, cancellation and uncertain completion | Actual producer output accepted or explicitly rejected by the real consumer |

Check only affected assumptions, not every possible dependency. Include
validation/defaults, unsupported versions/values, empty/partial results and
error propagation where relevant. For lifecycle interfaces check startup versus
refresh, host replacement versus device reboot, queued/in-flight data, stop and
unexpected peer disappearance where applicable. Distinguish local write
acceptance, peer acknowledgement, application admission and persistence. Name
what happens to old-session evidence and authority; do not silently discard it
or reuse it in a new session.

Use one focused composition regression for the changed interaction, including
the closest meaningful valid/invalid case. Prefer the real provider producing
the value/bytes/DTO/file consumed by the real next layer, or a versioned
producer-generated contract fixture, over independently handwritten fakes on
both sides. At an upper application boundary, compose the real collaborators
and fake only external I/O/time; do not replace the interaction being asserted.
Assert the consumer's observable result/state as well as provider output.
Reuse existing codecs/test seams; preserve fixture provenance and corpus policy.
Component tests remain useful but must not be the sole evidence for an
end-to-end claim. One representative composition test can cover several rules;
do not repeat every unit case at the upper level or cross unrelated boundaries.

Review that same lifecycle during the already-required review; no extra review
round, dependency platform, universal protocol or routine whole-system suite
is required. Run the selected composition check in the focused loop and the
normal relevant final gate once. Hardware claims still need separately
authorized HIL; a software composition test is not wire/timing proof.

## Recurring transport incidents

For a recurring framing, handshake or reconnect incident, make sufficient
observability a prerequisite to the next diagnostic hardware attempt. Follow
the [diagnostic workflow](diagnostic-analysis.md#transport-evidence-readiness):
bounded original ingress bytes/read boundaries, monotonic host times and
request/write outcomes where relevant, with explicit truncation and provenance.
A decoded event log alone cannot reproduce bytes the parser rejected. If the
capture is unavailable, state that the run checks behavior only, not root cause.

Separate completion claims: **diagnostics repaired**, **fault handling verified**,
and **root cause resolved** each require their own named evidence. A synthetic
scenario or one clean reconnect does not close a historical intermittent fault.
Test fresh host/same device boot and attachment at relevant encoded packet
offsets, with fragmentation, valid near misses and post-handshake faults. Reuse
existing transport/fixture tests; do not create a new simulation framework or
weaken physical authority. Original captures stay local under the corpus policy.
When a source/control fault closes a shared transport path, also check whether
passive diagnostics must survive: name the failure domains that permit a reply
and those (such as uncertain writes) that must stop output. Test fault then
diagnostic request, preserved pending evidence/work and the real consumer's
reaction; a report must never imply recovery or readiness.
On a new HIL finding, update the current-work pointer before switching tasks.
This adds focused evidence, not routine extra reviewers or full-suite gates.

## Protocol-identity checks

For protocol routing, filtering, decoding, or trace enrichment, specify the
complete match key rather than only a convenient display value. For CAN this
includes identifier format, numeric identifier, frame form, payload/DLC, and
applicable CAN-FD flags. Test the closest meaningful near miss and state
whether it is ignored, rejected, or retained as raw evidence.

For example, standard `0x100` and extended `0x100` are different CAN
identities even though their displayed numeric values match. This applies to
future fixture codecs, DBC/ARXML matching, adapter filters, and trace
projections as well as the built-in motor fixture.

A physical-transmit rule that admits a command must also validate its payload
semantics when the bytes encode ranges, flags, or reserved bits. Matching CAN
identity, form, and DLC alone is not sufficient. Test that the closest
malformed semantic payload is rejected *before* it can consume rate capacity
or enter a transmit queue.

## Local-first quality gate

F6a has selected a portable Rust-core command surface in
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md). It uses
a standard-library-only `xtask` binary invoked through Cargo, with no
shell-specific recipes:

```text
cargo xtask fmt
cargo xtask lint
cargo xtask test
cargo xtask test-core
cargo xtask docs
cargo xtask check
```

`check` runs formatting, linting, the normal deterministic Rust-core test
suite, and offline documentation validation. Coverage tooling and hooks remain
deferred; hardware commands remain opt-in. An optional CI mirror is prepared
but disabled to preserve hosted minutes. It is not a passing hosted check.
The low-rate Tauri probe has its own focused frontend
build and Rust-adapter tests, but remains outside the ordinary gate while T4
measures the stack. Hardware remains explicit and opt-in. Native
desktop-window smoke tests will be a separate supported-platform milestone when
they are too slow or environment-sensitive for the deterministic gate.

For a completed frontend slice, use its verified Node/npm reference and run
`npm ci`, `npm run build`, and `npm run test:frontend` in
`apps/cansim-desktop`. Focused scripts remain the inner development loop;
the aggregate is the final browserless frontend gate, not a second Rust gate.
It must include every focused frontend regression and stop on failure. See the
[runtime contract](../development/getting-started.md#frontend-runtime-and-validation)
and [disabled CI mirror](../development/local-quality-gate.md#optional-ci-mirror-disabled).

For H2 presentation/control changes, run
`npm --prefix apps/cansim-desktop run test:h2` alongside the frontend build
and focused Rust boundary tests. It exercises the real component with fake
desktop calls, including fault-latched controls and deliberate reconnection;
it is not native-window or physical-CAN evidence.

The documentation validator scans source Markdown only. It excludes generated
documentation and declared local HIL SDK/build roots before inspecting their
contents, so an optional project-local toolchain cannot break ordinary Rust
development or cause the validator to follow third-party helper symlinks.

## Ready and done

A meaningful slice is ready when scope, acceptance criteria, verification
commands, risks, and non-goals are known. It is done when its criteria pass,
tests exist at the appropriate layer, architecture remains intact, and any
known trade-off is documented.

### Requirements live with their owning contracts

Docs-as-code is the storage/review method, not a substitute for requirements.
Use product scope for user outcomes, ADRs for decisions, owning contracts for
observable invariants, and slice acceptance/evidence for verification. Do not
copy these into a separate monolithic requirements document. For a risky
interface, stable local rule IDs can link a contract row to named tests and
pending evidence; one test may verify several rules. Keep target/implemented/HIL
status distinct. Formal safety/regulatory traceability would be a separately
agreed process, not something this lightweight mapping claims to provide.

## Evidence matrix for non-trivial slices

Every non-trivial slice plan records one short evidence matrix before its final
gate. This is a traceability aid, not a new test framework or a reason to add
duplicate tests:

| Item | Record |
| --- | --- |
| Acceptance claim | The observable behavior or boundary being asserted. |
| Evidence | The smallest named test, build, inspection, or manual check that supports it. |
| Near miss | The closest meaningful invalid input, ordering, identity, or safety case and its expected result. |
| Still unproven | The adjacent claim the evidence does not establish, such as native rendering, representative load, recording durability, or hardware behavior. |

One test can support several closely related assertions, but a claim is not
considered proved merely because a broad command exited successfully. Prefer a
deterministic lowest-layer test for semantic behavior, a thin integration test
for a boundary, and a native/manual check only where it adds evidence a build
cannot provide. Do not add coverage percentages, snapshot churn, or routine
end-to-end runs without a specific blind spot they close.

## Branch, verification, and commit loop

Follow the [Git workflow](git-workflow.md) for branch creation, scope control,
merge readiness/approval, GitHub integration and local synchronization.
Default: one bounded outcome, one short-lived `codex/<outcome>` branch from
synchronized `main`, one PR; integrate before unrelated work. Related verified
checkpoint commits stay on that branch, not on a stack of dependent branches.
Push permission is not merge permission. Preserve shared history.

For explicitly authorized runs covering several slices, use the
[batch continuation loop](git-workflow.md#authorized-multi-slice-batches).
The existing per-slice checks/review remain unchanged; integration is a
progress checkpoint while eligible agreed work remains, not a mandatory
handoff asking the user to repeat "go on".

1. State the outcome, non-goals, and evidence matrix in the plan or issue.
2. For a deep-lane slice, obtain one targeted read-only review before the final
   gate. A second reviewer needs an independent named risk—for example,
   architecture direction plus state/concurrency correctness—not merely a
   second opinion. Resolve findings or record why they do not apply.
3. For each checkpoint, run its narrowest relevant test plus `git diff --check`.
   Run the final relevant gate—normally `cargo xtask check`, plus an explicit
   desktop or HIL command when that surface changed—once the feature boundary
   is complete.
4. Inspect `git status --short`; stage only the files belonging to the
   checkpoint and inspect `git diff --cached --check`.
5. Commit after that checkpoint's stated evidence passes. The commit message
   names the user-visible outcome, not an implementation accident.
6. Before merging a completed deep-lane branch to `main`, rerun the final
   feature evidence against the branch tip and retain the plan's honest
   non-claims. Do not repeat that full gate for each internal checkpoint.
7. Once approved, merge the verified head through GitHub, then synchronize
   local `main`. Do not start an unrelated slice while this integration is
   pending. Record exceptions explicitly; a successful build is not HIL proof.

This is intentionally a documented local workflow, not a mandatory hook or CI
job. It keeps verification close to the commit without consuming hosted CI
minutes or making hardware availability a release condition.

## Useful quality indicators

Use indicators to reveal a blind spot, not to optimize a vanity number:

- **Acceptance evidence coverage:** every non-trivial acceptance claim has one
  entry in the evidence matrix, including its still-unproven neighbor.
- **Near-miss coverage:** a new public action, parser, transport boundary, or
  safety transition has at least one closest-invalid or wrong-order test.
- **Determinism:** virtual simulation tests repeat equal input/time sequences
  and assert stable order, timestamps, and result; wall-clock waits are not
  accepted as proof.
- **Performance:** record latency, memory, row rate, and loss only once D3
  provides a representative workload. Until then, a benchmark number would be
  misleading.
- **Code coverage:** use it on demand for a risky regression, a complex new
  module, or a release milestone. Do not set a repository-wide percentage or
  add a coverage runner to every default check yet: it measures execution, not
  whether Cansim's CAN semantics, safety, or UI claims are meaningful.

For a deep-lane slice, include one read-only adversarial review before the
final relevant gate. The review must name its distinct risk, inspect the actual
acceptance tests/diff, and end once it has a pass verdict or actionable
findings; a second review needs a stated independent reason. Check that the
implementation preserves its stated semantic identities and that current-status
documentation agrees with the exercised acceptance tests. The Markdown gate
validates formatting and links; it does not establish semantic truth.
