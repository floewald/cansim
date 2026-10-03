# UI-independent diagnostic and receive-binding foundations

## Outcome and stop condition

Complete two small application checkpoints before discussing W2 UI strategy:
bounded, typed diagnostics over private physical recordings, then an explicit
receive-intent versus observed-capability assessment. Reuse existing raw facts,
stream/snapshot readers and fixture profile; do not invent another recorder,
discovery registry or generic adapter framework.

Stop for UI decisions once the application exposes virtual project/trace views,
physical recording pages/plots/diagnostics and a read-only channel assessment.
This is enough to discuss Setup, Trace, Graphics, Recordings and the separate
guarded demo panel. It is not a claim that the complete CANoe feature set or
high-rate recording foundation is finished.

## Checkpoint D — recording diagnostics (H3a subset)

- One typed application summary reused by stream and snapshot analysis. Report
  source/recording identity, structural disposition, source-retention knowledge,
  frame-form/TX/capability counts, historical capability and bounded concerns.
- Concerns retain raw local sequence references and exact typed loss quantities;
  unavailable event-stream positions are never labelled lost CAN frames.
  Summaries inspect the entire retained artifact, not only a displayed page.
- Keep the first 16 concerns in append order, report total/omitted counts and
  leave full raw evidence accessible through existing pages. Include explicit
  controller/health failures, unknown TX outcomes and boot/config changes.
- A last historical capability is distinct from capability evidence valid at
  the verified tail. Scope changes, loss/fault/disconnect or unknown outcomes
  invalidate tail evidence; only a subsequent capability report can restore
  it. Unclean artifacts and exhausted retention suppress tail evidence too.
  This is historical continuity, never live freshness, connectivity or arming.
- Firmware build identity and full authority audit are unavailable in these
  containers; report that, do not infer them from filenames or raw TX success.
- CLI stream inspection consumes the typed summary, preserving existing raw
  rows, signal output and limits. No new serialization dependency/API transport.

## Checkpoint B — receive intent and assessment (A2 subset)

- Application-owned immutable CAN receive intent records selected adapter,
  channel and desired nonzero nominal bitrate; the supported profile is
  explicitly Classic CAN. The fixed motor-target profile uses 500000 bit/s.
- Assess typed capability evidence against intent: no report, wrong adapter,
  wrong channel, unsupported Classic, bitrate mismatch, or matching observation.
  Retain complete boot/config scope and raw capability reference.
- No selection, validation or reconnect can open a port, configure hardware,
  return an arm token or enable TX. An observation match is not a grant or live
  readiness proof. FD data-rate negotiation remains explicitly unsupported.
- Expose the historical fixed-profile assessment in stream inspection. Keep
  fake versus actual ESP sources visible. Do not bind the virtual FD-status
  fixture to the physical Classic fixture or persist a project manifest.

## Evidence matrix

| Claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Diagnostic truth comes from application facts | Summary contracts and thin CLI test | Empty finalized run, host-only faults, exact/unknown loss, FD/remote traffic | Source completeness, live freshness, firmware build identity |
| Summary remains bounded without hiding evidence | More than 16 concerns, raw page lookup and exact omitted count | Late concern outside first CLI page | High-rate storage or query performance |
| Historical capability cannot masquerade as ready | Scope/reset/disconnect/loss and unclean-tail tests | Frame on new boot without refreshed report | Native operator readiness or HIL recovery |
| Desired channel/profile is separate from observation | Pure assessment contracts + CLI output | Wrong adapter/channel/bitrate, Classic unsupported, zero bitrate | Generic configuration, physical FD, second adapter, TX policy |

One reviewer covers these semantic/safety risks and stops at a pass or actionable
finding. Red-first tests at each checkpoint; focused tests/format/whitespace and
checkpoint commits, then one full `cargo xtask check` at the completed feature
boundary. Existing ignored real stream may be reopened offline for evidence;
no physical run, Arm, CAN TX, flash or ECU-port open is needed in this slice.

## Progress and resumption

- [x] D: application diagnostics + focused tests and checkpoint commit.
- [x] B: receive intent/assessment + focused tests and checkpoint commit.
- [ ] CLI integration, review closure, final gate and offline bench evidence.
- [ ] Backlog/architecture/getting-started updates, push and UI discussion handoff.

Branch: `codex/pre-ui-diagnostics-and-bindings`.
Next focused command: `cargo test --locked -p cansim-application --test physical_recording_diagnostics_contract`.
UI layout, navigation names, editable setup, signal-definition persistence,
canonical recorder-health records, command-audit export, generic physical TX,
additional protocols and performance optimizations remain separate decisions.

D checkpoint: six deterministic application contracts pass. Initial tests
failed on the missing summary API; the implementation adds no dependency and
reuses both readers. Coverage includes full-artifact counts/FD/remote traffic,
exact versus unknown loss, omitted concerns, late disconnect, empty finalized
artifacts, exhausted snapshot retention, unclean stream tails, gateway and host
boot/config transitions, controller/health faults and unknown TX. The plan
review accepted the scope; completed-diff closure follows B/CLI integration.

B checkpoint: three red-first pure-assessment contracts pass. Desired adapter,
channel and nonzero nominal bitrate remain unchanged by observations; wrong
adapter/channel, missing capability, Classic unsupported and bitrate mismatch
are distinct. Observed matches retain full boot/config scope and raw reference.
Additional FD capability permits only the requested Classic receive assessment;
no FD configuration or H2 authority is implied. There is no adapter handle or
configuration/TX method in this model.
