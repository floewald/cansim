# Finite recording workspace — R2 application checkpoint

## Base and outcome

Continue `codex/hil-fault-bench` from `07d08b3`, without another stacked branch
or main merge. The storage preference is ready; this checkpoint gives a future
desktop host application-owned attempt handles, destinations and lifecycle.

Compose the existing `PhysicalStreamCapture` and `PhysicalStreamRecordingAnalysis`.
Tests use fake gateway events and real temporary files; no serial or hardware
operation, frontend command, replay or new fixture engine is introduced.
This uses the physical-stream container and preserves FakeGatewayTest versus
live source labels; it does not coerce logical virtual CAN into physical facts.

## Contract

- Construct a workspace with a host-chosen bounded ASCII namespace. Construction
  performs no filesystem I/O. Namespace permits only letters/digits/hyphen/
  underscore (1–64 bytes), never path separators or caller-chosen filenames.
- Start binds a copy of the validated effective storage directory and an
  explicit `PhysicalHistorySource`. The workspace assigns an opaque process-local
  attempt/recording ID and creates a new child artifact; no overwrite/retry.
  It may create the selected root. Root/writer errors return the attempted path,
  since a failed creation can leave a partial artifact. No source is opened.
- One unfinished attempt (Capturing or Stopped) at a time; no auto-finalization
  or replacement. At most eight retained attempts; refusal precedes filesystem
  work. No automatic eviction of failures or historical receipts.
- Record, Stop, finish and health lookup take an attempt handle, not a UI path.
  Delegate raw/failure/count semantics to the existing capture boundary.
  Failed/Finalized attempts remain queryable; wrong-state/unknown handles do
  not mutate another attempt or its files.
- Changing storage settings cannot redirect an existing attempt. Subsequent
  starts bind the newly supplied setting. Files are never moved/deleted.
- Reopen by retained handle only after Stopped, Failed or Finalized. Return the
  existing immutable offline analysis. Prefix recovery and source continuity
  stay distinct from writer completion. Reopen does not finalize or retry.
- Explicit forget is allowed only for Failed/Finalized metadata, never an
  unfinished attempt. It deletes no artifact. Handles are not persisted;
  catalog/import/restart discovery and arbitrary file-open remain separate.

This synchronous low-rate checkpoint retains O(eight attempts) writer metadata,
not copies of frame history. Each artifact retains the existing 4096-fact bound;
offline analysis is bounded by that reader. No sustained-load, free-space or
universal power-loss guarantee. Caller-selected settings are trusted local user
intent, not a sandbox against hostile concurrent filesystem mutation.

## Evidence matrix

| Claim | Focused evidence | Near miss | Not proved |
| --- | --- | --- | --- |
| Destination stays bound to its attempt | Two-settings lifecycle/reopen test, exact raw round trip | Settings change during capture; unknown/foreign handle | Desktop preference-to-Start wiring |
| Unfinished/retained attempts cannot be overwritten | Busy/capacity/no-I/O checks; explicit forget and unchanged artifacts | Second Start after Stop, forget unfinished, existing child | Long-running catalog/retention |
| Failures remain inspectable without clean finish | Source refusal and obstructed chunk, health/prefix reopen | Subsequent Record/finish cannot reset failure | Real disk-full/serial/HIL faults |
| Storage preflight fails before accepting an attempt | Root-as-file and pre-existing destination cases | Error retains recovery path and caller bytes unchanged | Permission/space availability over time |
| Offline state is honest | Prefix/Finalized/loss/empty cases through existing analysis | Reopen while Capturing refused | Live freshness/physical motor motion |

## Workflow / resume

- [x] One read-only adversarial review: false success, handle/source/destination
  ownership and filesystem error recovery. Stop on PASS or actionable findings.
- [x] Red-first application contract tests; implement workspace only.
- [x] Focused workspace/capture/settings/analysis contracts, application lint,
  formatting/docs/diff checks. No redundant whole-suite run for this internal R2
  checkpoint; final feature gate belongs to native controls integration.
- [x] Update current work and architecture.
- [x] Prepare this verified checkpoint for commit/push; delivery receipts are
  recorded in Git and the handoff. No main merge.

## Checkpoint evidence — 2026-10-09

Implemented `FinitePhysicalRecordingWorkspace` in the application crate.
Artifact ordinals are workspace-local and consumed even on failed creation;
opaque IDs are unique across workspaces within the process. Neither is a
persistent catalog. Collision errors preserve caller files; no overwrite or
automatic retry is attempted.

- Red-first: the new contract failed to compile because the workspace API did
  not exist. Seven workspace contracts now pass against real temporary files.
- Final focused recording gate: seven workspace, nine capture, three settings
  and four recording-analysis tests passed (23 total), including the existing
  actual 4096-fact rejection test. Classic and 64-byte CAN FD raw events round
  trip without changing source, timestamps, payload or flags.
- `cargo clippy -p cansim-application --all-targets -- -D warnings`,
  `cargo fmt --all --check`, Markdown gate and diff check passed.
- One bounded read-only reviewer assessed the plan, then closed the same review
  against the implementation and acceptance tests: PASS, no actionable P1/P2.
  Ownership uses application health even when the lower coordinator remains
  Capturing after a source refusal. Creation errors expose recovery paths, not
  accepted handles or guarantees that partial artifacts can be read.

No UI, hardware, serial intake, persistent discovery, sustained-load or
power-loss proof. No whole-workspace gate repeated for this internal checkpoint;
the native feature boundary still needs its final relevant gate.

Next safe command: `git status --short --branch`.
Next boundary: native command/worker ownership and fake-source UI controls,
followed by separately agreed physical receive/recording acceptance.
