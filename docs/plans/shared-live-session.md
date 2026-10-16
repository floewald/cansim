# Shared live session and long-running recording

Updated: 2026-10-10. Base: `10de8b30ec3f13a4b30a8dcd15419e22c3201b6a`.
Planning branch: `codex/shared-session-plan`.

## Status and immediate outcome

**Approved target:** one selected gateway connection supports guarded control,
continuous receive intake, passive live views and recording together. The user
also requires capture without a predetermined duration, including a later
48-hour recording acceptance profile. These are staged outcomes, not implemented
features or permission to access the connected bench.

The initial checkpoint prepared and reviewed the sequence. The user's next
request authorizes S1 implementation as a related checkpoint on the same
`codex/shared-session-plan` branch: one plan-plus-feed outcome, no new branch
stack or unrelated feature. Integrate this outcome before S2. No firmware,
serial ownership or recording format changes are included in S1. UI styling
is deferred until the operator can assess it at the laptop. Keep this plan and
the [current-work pointer](current-work.md) as the resumption entry, not a new
parallel harness or backlog.

S1 is now integrated through PR #9 at `7c30894`. The user approved a bounded
[S2a ownership/stress checkpoint](connection-ownership-foundation.md) before
duplex workers: distinct resolved connection resources can coexist, while
unknown alias equivalence keeps exclusive fallback. Native migration remains
S2/S4; one connection owner is not an application-wide one-adapter rule.

S2a is integrated at `2d0ee65`. The implemented prerequisite is
[S2b incremental H2 state](incremental-h2-state.md): share the existing guarded
lifecycle and retain constant-size diagnostics outside evictable projections.
This removes the finite-history dependency for the future worker, not the
current native path or writer limits. S2's supplied-port
[background duplex component](background-duplex-owner.md) now implements
mailbox/scheduling and passive readers. Real H2 adapter binding remains the next
checkpoint before S3/S4; the native finite path has not migrated.
The [ESP binding](esp-h2-duplex-binding.md) now connects that real codec with
an opt-in bounded terminal bench. Fresh [early HIL acceptance](../../hil/docs/h2-duplex-verification.md)
is required before treating the new path as hardware-verified. It is not
postponed until indefinite recording or UI polish, and does not replace those goals.

## Why this work is needed

**2026-10-16 v2 prerequisite:** the [finite background RX component](session-v2-background-rx.md)
now reuses the explicit v2 session reducer with autonomous supplied-port intake,
passive bounded receipt pages and close-before-release/join ownership tests.
It is not the guarded S2 migration, S3 recorder attachment or S4 native binding;
existing source-retention limits still apply. No v1 control owner is replaced.

The subsequent [finite RX attachment](session-v2-recorded-owner.md) connects a
preflighted storage worker directly to that original prefix. Capture Stop/join
and explicit recording finish stay separate; storage faults do not invent
source loss. This is receive-only whole-attempt composition, not S3's full
guarded audit or independent live recording intervals, S4 or L1.

The native H1 recorder and existing H2 controls intentionally share one exclusive
gateway lease. Two serial readers would consume competing parts of one stream;
removing the lease is not a solution. The limitation is application ownership,
not a limitation of CAN or ordinary automotive ECUs.

The existing H1 background recorder runs independently of UI polling. In
contrast, native H2 still reads inside `poll_live_h2_gateway`. H2 raw/audit
retention is a finite prefix (desktop capacity 8192); capacity exhaustion refuses
new evidence. The private `physical-stream-v1` writer is separately capped at
4096 facts. Neither path supports indefinite capture today. Do not rebuild the
completed H1 owner, relabel its recording worker a duplex session, raise these
limits as a long-duration solution, or silently evict canonical evidence.

## Target boundaries

The [measurement-run policy](../architecture/measurement-run-policy.md) now
separates normal Start/Stop measurement from optional trace recording and
required command audit. Active physical Start will be the deliberate scoped
arming action in the normal product, not a per-frame confirmation. Current
H2 wire grants/bench controls stay unchanged until migration. S3 must not treat
an optional trace failure/Stop as loss of required audit or automatic run Stop.

```text
explicit selected adapter connection, owned by one application worker
  -> ordered typed intake and existing guarded command state
       -> bounded passive display/query projection
       -> bounded recorder admission -> independent storage worker

UI/panel requests -> bounded command mailbox -> same connection owner
```

- Preserve UI -> application -> domain -> adapters. CAN-specific typed facts
  remain distinct from authority/audit facts, fixture decoding and chart rows.
  No universal frame or motor-specific hardware adapter is introduced.
- One reader/writer owns the transport. A window does not own capture or acquire
  another port. UI queries neither poll hardware nor drive disk append.
- In-process session identity, selected adapter/channel, gateway boot/config
  and event references remain explicit. Old-session cursors/actions are refused.
  Display order is not a synchronized clock. Preserve host and device time.
- Display retention is a rolling bounded cache, not canonical storage. Report
  its omitted range to a lagging reader; do not fabricate a physical CAN-loss
  fact. Frozen/closed/slow views must not stop intake or alter recording order.
- Control state and current capability/status must be incremental state, not
  inferred by scanning a truncated display page. Preserve scope transitions,
  discontinuities, the existing fault latch and absence/unknown states.
- Commands retain current H2 selection, capability, grant, payload, correlation
  and no-retry rules. Queue admission is not controller acceptance, and neither
  is ECU effect or measured servo position. Reject a command whose session or
  authority changed while queued, including one invalidated by a preceding
  intake fault. Recording capability never grants TX permission.
- One owner serializes reads and writes; no I/O or join under a presentation
  lock. Bound mailbox/batches, scheduling work and diagnostic metadata. Name
  exhaustion and refusal; do not silently discard commands or control results.
- Recording Start/Stop/Finalize and Arm/Disarm/Disconnect are separate
  operations. Stopping a recording does not close the connection or disarm.
  Disconnect retains the existing confirmed-Disarm rule; link loss, process
  exit and gateway Disarm remain no proof that actuator output stopped.

## Independently deliverable checkpoints

S1 stays with its related planning checkpoint as noted above. Subsequent code
checkpoints get their own bounded branch/PR from synchronized main.
Integrate before the next; do not build a dependent branch stack. Use focused
TDD during each checkpoint and one relevant final gate at its feature boundary.

| Step | Outcome / smallest proof | Still outside this step |
| --- | --- | --- |
| S1 — passive live feed | Inward application-owned bounded feed of typed immutable physical facts with session-scoped cursors, stable raw references and explicit display omissions. Fake input and two readers prove equal ordering, passive queries, lag handling, stale-cursor refusal and continued publication beyond cache capacity. | Transport migration, controller authority, recorder, decoding and desktop DTOs. |
| S2a — ownership foundation | Bounded inward connection reservations and two-source feed composition; different resolved resources coexist, aliases conflict and unresolved resources remain globally exclusive. Existing native wrapper delegates to conservative fallback. | Trusted OS/vendor identity resolver, native multi-adapter maps, duplex workers and protocol support. See the [stress plan](connection-ownership-foundation.md). |
| S2b — incremental state prerequisite | Shared finite/live guarded reducer; bounded raw/response display with capability, status, terminal and first fault independent of cache eviction. See the [checkpoint](incremental-h2-state.md). | No background thread, mailbox, wire reader, native migration or durable recording. |
| S2 — duplex connection owner | Adapt existing H2 control/ordered batch behavior to a single background transport owner with bounded command mailbox. Fake port proves continuous intake without UI polls, valid/error/valid preservation, serialized guarded requests, cancellation/close ordering and no stale queued command after a fault or session replacement. | Generic TX, changed firmware, durable audit and native integration. Existing finite H2 history must not remain an intake stop condition; use bounded incremental control/diagnostic state and S1 projections. |
| S3 — finite guarded recording | Attach recording to S2 without another reader; preserve raw facts plus correlated command intent/results, authority and relevant failures in distinguishable evidence lanes. Scripted transport plus real files proves command -> controller outcome -> later ECU status -> Stop/drain/reopen, exact references and honest failed-prefix recovery. | Long-running container, native UI and hardware proof. Select/version the audit persistence contract before code; current physical-stream-v1 does not encode the complete H2 audit. |
| S4 — native integration | Existing motor controls/chart query S2/S1; recording controls attach/detach S3. Fake native boundary/component tests prove chart pause/navigation does not stop intake, record Stop does not disconnect and an old response cannot replace a new session. | UI redesign/docking and native/HIL runtime proof. Retire replaced native owners only after their regressions remain covered; keep the conservative gateway lease. |
| L1 — long-running storage | Replace the finite container with explicit bounded chunk/index growth, independent writer queue and range reads. Deterministic tests exceed former limits and cover queue/disk failure, interruption recovery and exact versus unknown refusal/loss. | 48-hour or hardware performance claims; no arbitrary fixed-duration stop, full-history load or silent rolling deletion. |
| L2 — workload and soak | Selected sustained/burst workload measures intake/writer latency, memory, bytes/rate and reported loss. Accelerated deterministic sequences plus a real elapsed-time soak verify different claims. Agree rates and disk budget before the 48-hour run. | A synthetic 48-hour timestamp sequence is not a real two-day soak; physical CAN FD needs a capable adapter. |

S1 is implemented and integrated; it supplies a reusable view boundary, not
the complete session. S2a precedes S2, which requires its own ready contract and review of command
scheduling before moving the existing native control path. S3/S4 establish the
combined guarded demonstration; L1 follows without waiting for visual polish or
servo hardware. H1 recording UI-only work is deferred to avoid another isolated
recording screen. Existing receive-only commands/tests stay supported.

### S1 ready contract

Raw identity is the feed's session identity plus its monotonic local append
sequence, never cache position or gateway stream sequence alone. Eviction
cannot renumber a retained fact. A source's device/host clocks remain unchanged.
This feed is a projection of supplied accepted evidence, not a recording sink.

Every bounded page returns a reusable continuation cursor, including an empty
page at the current tail. Later publication can therefore be queried without
replaying previously consumed rows. Do not copy the existing finite
`PhysicalSessionInspection::page` convention of no cursor at the tail.
Queries are non-consuming, so two readers have independent progress. A lagging
cursor reports the exact locally evicted sequence range before the retained
page, while a foreign-session cursor is refused. Omission is display metadata:
it must create neither a CAN-loss fact nor a control/continuity fault.

The first TDD cases are capacity-one eviction, empty-tail continuation followed
by new input, independent readers, foreign-session cursor refusal, stable raw
references, exact omitted ranges and publication beyond cache capacity. Select
positive bounded cache/page limits and explicit counter-exhaustion refusal in
the S1 code contract; no unbounded snapshot or mutation on a query.

S1 code limits: maximum 8192 retained display facts, maximum 256 rows per page,
both positive. Publishing assigns a one-based sequence independent of gateway
sequence and rejects foreign adapter/channel scope before eviction or sequence
mutation. Boot/configuration changes remain raw evidence for later projections,
not a new feed identity. `None` starts at local sequence 1, so a first reader
also sees any already-evicted range. Reserve the final `u64` sequence value for
the tail cursor; checked identity/append exhaustion refuses rather than wraps.
Feed work is bounded by cache/page size, not total run length. No thread,
serial, filesystem, decoding, authority or new dependencies are introduced.

## Decisions before S3/L1, not speculative work now

- Select a versioned persisted envelope for host intent, request correlation,
  raw/controller evidence, authority changes and diagnostic failure. Do not
  retrofit host-only facts with fictional gateway timestamps or stream numbers.
  Preserve old private recordings through explicit readers/version refusal.
- Define recording start/stop barriers against one ordered intake sequence:
  capture only the advertised interval, no unexplained backfill or duplicated
  controller facts. Stop drains already admitted work before Finalize; failed
  capture must not be reported complete.
- Choose recorder queue/chunk/index bounds, disk budget/full and slow-writer
  policy. Never block the connection worker on a filesystem write. Exhaustion
  produces visible failure and a retained verified prefix, not overwritten data
  or a guessed physical frame-loss count. Failure detail must survive reopen
  where the selected persistence contract promises it.
- Add Start-bound recording settings for maximum trace segment bytes and
  stop-versus-linked-next-trace behavior, distinct from total run disk budget.
  Rotation preserves run/source identity and exact boundaries and never implies
  free disk space or automatic deletion. Accounting/finalization overhead,
  schema and fault tests are L1 gates; see the [approved direction](connection-ownership-foundation.md#recording-limits-and-rotation--approved-direction-not-implemented).
- Apply the accepted required-audit policy for the fixed guarded demo: latch
  new Arm/Move off when its mandatory audit sink fails; continue bounded
  observation/diagnostics and preserve explicit protocol-valid Disarm. Optional
  full trace failure/Stop alone does not inhibit the run or detach that audit.
  No automatic recovery/retry or actuator-stop claim. Review the schema and
  actual admission/acknowledgement barriers before S3 code; the current runtime
  has not acquired this behavior from the planning decision.
- Session shutdown and recorder detachment need separate barriers. A slow/hung
  writer must not be joined under the transport lock or block observation and
  guarded Disarm dispatch. Bound shutdown behavior and expose uncertainty; no
  forced thread termination or claim of canceling an OS write.

## Evidence matrix and review

| Claim | Smallest check / near miss | Not proved |
| --- | --- | --- |
| One connection supports read/control/record | Fake-port open/read/write counters; attempt a competing reader; exact ordered recording comparisons | Native serial behavior, electrical CAN or arbitrary automotive ECU interoperability |
| Display is not the evidence pipeline | Run with no queries, frozen reader and cache eviction; recorder input remains unchanged; explicit reader-omission range | Representative high-rate rendering/capture |
| Existing guarded faults survive ownership change | Mixed valid/error/valid batch; fault then queued target; foreign handle/scope/correlation; no new request escapes latch | Physical recovery, safe actuator stopping |
| Long capture is bounded and failure is honest | Input beyond former caps; bounded buffers/index memory; disk/queue uncertainty and interrupted-prefix/range reopen | Real two-day soak, universal power-loss durability or losslessness |

For the initial planning checkpoint, one independent read-only adversarial reviewer
checks single-owner migration, false evidence and scope creep; stop at PASS or
actionable findings. Validate Markdown and diff only; no full code suite for
unchanged software. Each later deep-lane code slice names its own focused
concurrency/evidence risk and tests rather than inheriting this plan review as
code acceptance.

## Checklist and resume

- [x] Plan review closed; backlog/roadmap/current-work agree.
- [x] Planning Markdown/diff checks (137 Markdown files); local commit checkpoint.
- [x] S1 passive live-feed implementation and focused TDD evidence.
- [x] S2a ownership foundation and architecture stress checkpoint (software component only; native multi-adapter binding still open).
- [x] S2b incremental H2 state and shared guarded reducer (PR #11).
- [x] S2 background duplex component with scripted transport; real H2 adapter/native binding remains open.
- [ ] S2 single duplex owner and guarded fault regressions.
- [ ] S3 finite recorded guarded loop and persisted evidence contract.
- [ ] S4 native shared session integration.
- [ ] L1 bounded long-running capture and range inspection.
- [ ] L2 selected load and real elapsed-time soak.
- [ ] Separately authorized native/HIL combined-loop acceptance.
- [ ] Servo preflight and separate movement evidence.

Restart/resume: inspect Git and [current-work](current-work.md), then this
checklist. Do not rerun old hardware checkpoints or recreate completed H1
recording layers. S1's proposed focused test target is
`cargo test --locked -p cansim-application --test live_physical_feed_contract`.
It now exists; do not recreate the completed S1 component.
Generic physical TX, panels/rest-bus authoring, LIN and other protocols remain
in the [backlog](../backlog.md). No hardware action is required to start S1.

## Planning evidence

One independent adversarial review of ownership migration, evidence truth and
scope returned PASS with no P1/P2 findings. Its S1 clarifications (tail cursor,
stable session/sequence identity and exact projection omissions) are now part
of the ready contract above. This is plan review, not implementation acceptance.
Documentation and whitespace checks are the only relevant gate for this branch;
code/firmware/frontend/native/HIL/load/soak checks are not rerun or claimed.

Initial docs-only evidence: `cargo xtask docs` PASS (137 Markdown files),
`git diff --check` PASS. Commit `cd49941`, subject
`Plan shared live session and long-running recording`, on the branch above.
That checkpoint did not push, create a PR, merge or act on hardware. The S1
continuation below supersedes its integration-before-new-branch return point.

## S1 software checkpoint

The user authorized implementation after the planning commit `cd49941`. S1 is
a related checkpoint on the same branch, superseding the original suggestion
to integrate a separate docs-only PR first. No dependent branch was created.
Before S2, integrate this bounded plan-plus-feed outcome through the Git workflow.

Seven original contract tests failed behaviorally against the publish/page
scaffold before implementation. Eight contract tests now pass, plus two private
unit tests for identity/append exhaustion. They cover empty/live tail progress,
independent readers, capacity-one eviction, immutable old pages/raw references,
exact display omissions, foreign adapter/channel/session refusal, known/unknown
host scope, cache/page bounds and 10,000 publications through a three-row cache.
The latter checks append/cache behavior, not gateway stream validation or an
elapsed-time recording soak. No clocks or physical loss facts are manufactured.

Code review risk: stable references, cursor/eviction ordering, scope refusal and
counter exhaustion. Independent code review PASS, no P1/P2 findings; all ten
focused checks and whitespace check were independently verified. Final feature
gate: `cargo xtask check` PASS (format, core Clippy/tests, 137 Markdown checks).
`git diff --check` PASS. Frontend/desktop
and firmware are unchanged, so their suites are not rerun. Native integration,
RX/TX/record ownership, disk capture, load, Windows/Linux runtime and HIL remain
unproved. No connected board was opened, reset, flashed, armed or commanded.

Local commit subject: `Add bounded shared physical live feed`. Product code and
tests match the reviewed/final-gated tree; only documentation receipts follow
that gate. Resume by verifying this clean checkpoint and integrating the
plan-plus-S1 branch before S2. Push/PR/merge remain separate authorized actions.
