# Python-defined cyclic motor workspace — WT4a

Authorized2026-10-26 on the existing unmerged `codex/servo-workspace-demo`,
starting `0f71644`, main/base `0ef2118`. User requests AI-connectivity priority,
updated presentation/user guidance, then the bounded virtual rest-bus tracer.
No push/merge, physical access, firmware change or fault investigation.

## Outcome and scope

Define one named signal and cyclic message in the existing split Python
workspace, generate strict inert version3 JSON, validate natively and exercise
the existing Bench panel/CLI against `motor-target-v1`. First supported message
is exactly standard Classic CAN data `0x100`, DLC3, target u16 little-endian at
bit0, range0..1000 ticks, byte2=`0x01`. Native fixture encoding owns reserved
bits. Names are authoring metadata, not a general DBC/ARXML codec.

Version3 requires the panel and cyclic command definition. Versions1/2 retain
their immediate one-shot command behavior. Unsupported identities, layouts,
versions and fields reject before session creation. Physical action-map copying
must refuse cyclic definitions rather than silently discard periodic behavior.

## Timing and lifecycle

- Reuse `VirtualCanSession`'s scheduler, no UI/Python timer or second clock.
- Period10..1000 ms in10 ms increments. First deadline is one period after
  Start, later deadlines use previous due plus period. No initial command.
- A panel action stages the latest target. It does not transmit immediately.
  At each scheduled Input wake-up, transmit only if a target has been staged.
  Several actions before a deadline coalesce to the latest target. An action
  after a completed deadline affects only later deadlines.
- Commands retain the fixture rule: receipt applies at the next strictly
  future10 ms plant tick. At equal time: Input, Plant, Publish. Cyclic publish
  never retroactively affects an already completed tick/status.
- Passive reads/navigation do not emit or advance time. Stop freezes history;
  New run starts empty with no inherited staged target. Existing60 s virtual/
  256-action limits remain. At minimum period there are at most6000 cyclic
  command observations per full run. This finite journal is not an indefinite
  bounded-memory recorder.

## Acceptance and evidence

| Claim | Smallest evidence | Near miss | Not established |
| --- | --- | --- | --- |
| Explicit Python config generates supported data | Actual split generator to strict native parser/CLI | Wrong CAN form/layout, duplicate/null/unknown fields, bool-as-int | Arbitrary message codec or Python sandbox |
| Rust cyclic timing has one clock and no drift | Fixture contract across chunked and single advances | No staged target, boundary replacement, invalid period | Real-time/wire timing or physical TX |
| Same panel stages inputs and shows raw-derived status | Application session plus actual native DTO/component composition | Passive reads, stopped run and fresh replacement | Native-window appearance or servo feedback |
| Old behavior remains unchanged | Existing versions1/2 contracts | Version mismatch refuses instead of fallback | Full project compatibility |
| Cyclic behavior cannot be copied to hardware | Application action-map rejection and native path tests | Existing v2 copied map remains valid | New physical permission |
| Saved recording integration (follow-up, not this checkpoint) | Requires managed fixture emission through the existing virtual recorder | Do not copy display rows into a falsely canonical recording | Current Bench remains in-memory, no save/reopen claim |

Obtain one targeted read-only review of timing semantics, schema compatibility
and the physical-copy refusal before the final gate. Use lowest-layer red/green
tests, focused generator/reader/application/CLI/native/component tests, then
affected lint/build/frontend aggregate and the core gate once at the completed
feature boundary. Preserve user HIL edits. Presentation uses the existing
editable source/renderer and separate generated output, with visual inspection.

## Deferred

General message databases, multiple buses/messages, receive-triggered rules,
editable arbitrary signals, real-time pacing, replay execution, native-model
plugins, docking, external automation transport and physical cyclic TX.
The important API/MCP item is in the backlog, not implemented by this tracer.

## Checkpoint decision

The current private virtual writer requires managed transmission from the start;
the motor fixture does not yet expose that recording seam. Do not wrap copied
display rows or a JSON CLI report and call that a canonical recording. WT4a
therefore delivers config/panel/scheduler/raw-derived chart first; managed
record/save/reopen is the next separately verified checkpoint of the originally
proposed end-to-end workflow. Existing physical recording is unchanged.

The targeted plan review found a same-time Input ordering trap: a new cyclic
frame could enter an older mailbox drain. Receipt-time eligibility batches now
preserve strictly-future plant application. The named period10 A-at10/B-at20
regression must show status targetA at20, targetB only at30. Schema cross-products
and application/native physical-map refusals close the other named risks.

## Verification receipt — 2026-10-26

- Fixture's4 new cyclic contracts pass together with all existing fixture
  contracts: no staged input/no immediate send, latest-input coalescing,
  same-time receipt eligibility, chunked-versus-large advance equality,
  no drift and legacy immediate-command behavior.
- Application/session tests cover strict version/identity/layout validation,
  intent/transmission/received-value separation, passive snapshots, frozen Stop
  and fresh state. The full60s/minimum-period case passes:6000 command frames,
  one admitted input,12120 total raw observations, last64 displayed and12056
  display omissions. This is not a physical soak or performance benchmark.
- Actual Python generator to native CLI validation/run passes. The100ms
  example has5 command observations and one status: target600/actual8, raw23.
  Native schema tests refuse missing/null/unknown/duplicate and wrong-version
  nested input. Five Python authoring tests pass, including bool-as-int near
  misses. A persistent ready example is under
  `target/cansim/cyclic-workspace-demo-cWtClF/workspace.json`.
- Six CLI contracts pass. The first aggregate's FIFO subprocess exceeded5s
  without establishing file-reader entry. The check now invokes the exact
  shared reader in an already-started test worker under the same5s timeout;
  valid/symlink CLI checks remain. Runtime validation did not change.
- All103 desktop-native tests pass, including real generator to owner to exact
  serialized cyclic DTO consumed by the frontend test. Native physical binding
  refuses a cyclic file with no installed map/control output, then accepts the
  legacy workspace through the same existing owner tests.
- Reference Node24.21.0/npm11.19.0 clean install/build/full frontend aggregate
  pass. No dependency/lockfile or install-script approval changes; zero known
  npm vulnerabilities. Chart rendering itself retains its existing dedicated
  tests; the workspace test asserts the real adapter's raw-linked chart props.
- A separate browser visual check bundled the actual component/shared chart
  with a replacement IPC module that only returned the synthetic producer DTO
  for passive recovery and refused every mutation/hardware operation. Position8,
  target600 and5 cyclic commands rendered. Selecting a real chart marker showed
  raw23 in the trace context. This is software/browser evidence, not a native
  Tauri walkthrough. The temporary tab/server were closed.
- The named targeted reviewer closed the same-time timing finding and found
  no remaining actionable P1/P2 in timing, schema compatibility, physical refusal
  or sample provenance. Strict all-target desktop lint passes.
- Full `cargo xtask check` was interrupted at the user's efficiency checkpoint
  after about27 minutes (exit130). Core formatting/strict all-target lint and
  the completed application, CLI and core test binaries passed, with no reported
  failures before interruption. Remaining workspace tests/doc-tests are **not
  run to completion**. This is a focused-verified local WT4a checkpoint, not a
  passed full-feature/integration gate. Logs remain at
  `target/cansim/cyclic-workspace-check.log` and
  `target/cansim/cyclic-workspace-desktop-lint.log`. No descendant gate remained
  after stopping the owned command. Run the full gate at the completed feature/
  integration boundary, not again solely to resume this checkpoint.

## Efficiency clarification — 2026-10-26

User requests reduced gate time/token overhead. A docs-only follow-up aligns
the quality-gate guide's stale every-commit requirement with the harness's
existing checkpoint policy. Three checks: docs-only changes select docs/diff;
timing changes retain focused regression/composition/review; interrupted full
runs cannot become green integration receipts. A ten-minute reassessment and
compact log/receipt guidance reduce repeated logs, rereads and broad reruns.
No test command, test body, safety/authority rule, skill routing or merge
approval changes in this follow-up. Verification is docs/diff checks, not
another runtime suite or review.
