# Bounded native monitoring without a traffic recording

Base`bdcfdc77f25c1f47c7850b5ff3e9a55a810ec84d`, branch
`codex/bounded-unrecorded-monitor`. UI work remains after the demo. This slice
changes application/native intake only; software/headless verification, no
hardware, real preferences, firmware or GUI actions.

## Outcome

The native guarded monitor must not hit the old8192-record/256KiB lifetime
history limit merely because optional traffic recording is unchecked. Reuse
settled-batch draining and the bounded display cache from growing recordings.
Keep source state, sequence/clock checks, omission counters, pending commands,
one-cycle permissions and independently required audit unchanged.

Add a narrowly named application `start_monitor` attachment returning a compact
actual source receipt, not a whole-run raw Vec. Native unrecorded Connect uses
it without changing frontend controls. Preserve legacy finite `start` and
finite recorded behavior: the headless fixed-cycle example still reads its
bounded whole receipt for its historical fixture-status output. This is an
internal compatibility boundary, not another user-facing recording mode.

Publish/consume only after complete owner operations. Rolling eviction is
display history, not CAN loss or a hidden saved recording; optional raw history
is unavailable after eviction when no recorder exists. Required command audit
still retains its bounded facts and cannot be detached. Stop, source close,
audit finish and actuator-stop claims remain distinct. Initial handshake and
failed-setup original evidence retain their current behavior.

## Evidence matrix

| Claim / boundary | Focused composition and near miss | Still unproven |
| --- | --- | --- |
| Native unrecorded Connect → bounded owner/display | More than8192 synthetic raw reads / old byte cap, then actual C CAN status and clean Stop; no capture.csrs; compact summary, bounded display, unchanged source omission counts | Representative CAN load, RSS and elapsed-time soak |
| Guarded commands/audit survive draining | Growth followed by real C-fixture Arm/Target/Disarm with real audit Intent persisted before dispatch; finite legacy path still retains its receipt | More control cycles or new permission |
| Eviction cannot hide a fault | After rolling growth, injected source failure remains Failed, Stop unconfirmed and authority unavailable; closed resources release before audit join | Hardware fault cause or actuator stop |
| Compatibility and lifetime | Existing finite recorded, pending/cancel/audit-failure and unwind/spawn regressions; rejected monitor display capacity closes source | OS hang/abort and other-platform runtime |

TDD: first native old-cap regression against current Connect, then application
API/growth/near-miss checks using existing fake ports and real C-produced vectors.
Raw delimiter reads are not CAN frame-rate evidence. One targeted read-only
review owns drain ordering, legacy receipt compatibility, fault/authority and
source-before-storage lifetime; stop on PASS or resolved findings. Focused checks
first, final core/native profiles once at completed boundary; frontend unchanged.

## Checkpoint

Plan review PASS. Native regression observed the old byte cap at1029 raw records
before implementation. `start_monitor` now fixes rolling intake at attachment;
native recording-off Connect uses it. Legacy finite APIs retain whole receipts.
Focused application tests pass growth beyond8192 reads followed by the actual
C-produced audited cycle, a source fault after growth and invalid capacity
closure. The native old-cap regression passes with no saved traffic, bounded
display, actual CAN observation/Stop and compact receipt. These paced synthetic
delimiter reads are not CAN load or elapsed-time soak evidence.

Completed-diff targeted review PASS: drain/seen/write ordering, legacy receipt
compatibility, fault/authority invariants and source/lease-before-storage
teardown; no actionable findings. All26 guarded background contract tests and
the native regression pass. Markdown gate checks257 files; diff check clean.
Final gates PASS at runtime commit
`415bfa905e7a952386c81d11e9ee7b740198dbc9`, unchanged integration base
`bdcfdc77f25c1f47c7850b5ff3e9a55a810ec84d`:

- `cargo xtask report core`:683 Rust tests, format/strict lint and257 Markdown
  checks; receipt/log under
  `target/cansim/validation/1792486828489095000-34249-0/`.
- `cargo xtask report native`:88 tests and strict Clippy; receipt/log under
  `target/cansim/validation/1792486829443980000-34309-0/`.
- Both sampled the same clean unchanged Git state. No frontend source changed;
  frontend gate not selected. These receipt/handoff edits are docs-only and
  receive Markdown/diff checks, not repeated unchanged code gates.

[PR#102](https://github.com/floewald/cansim/pull/102) carries this verified
software-only outcome; inspect Git/main synchronization before new work.
Indexed access and selected load/HIL acceptance follow separately. UI is after
the demo. No native visual, hardware, firmware, representative-rate, long-soak
or actuator claim. Incident#86 remains unresolved.
