# Guarded recording completion workflow

## Authorized outcome — 2026-10-19

Continue functional demo work; leave colours and general cleanup unchanged.
Base synchronized `ad5538621ea5b7ca7c43936d423df18fcb1889dc`, branch
`codex/guarded-file-completion`. This bounded slice reduces missed storage
finishing in the existing guarded-v2 view, without changing the wire or owner.

After deliberate resource Close, one **Finish saved files** action requests the
existing command-audit finish first, then any eligible optional traffic finish.
Each file keeps its own actual receipt. This is a window convenience over
existing native services, not a new lifecycle/sending/storage policy.

## Acceptance and bounds

- No finish on mount, navigation, polling, Stop or Close. Combined finishing
  requires a selected idle joined attempt. It never sends Stop/Close/Disarm,
  Arm, target, reconnect or trace-admission-close requests.
- At most two existing storage calls, serialized under the current view's
  in-flight guard. Exact attempt identity and still-joined/idle receipt are
  checked before a subsequent call. Required audit is attempted first.
- Skip absent/already finished/already attempted files and optional traces
  with explicitly closed admission. Keep individual storage actions available.
  Known failure remains a per-file outcome; it cannot invent overall success
  or prevent an independently eligible file from being attempted.
- Rejected/foreign/invalid replies stop the batch, preserve acknowledged
  progress and require explicit Refresh before another file action. Refresh
  does not clear the existing command-authority fault latch. Unmount cancels
  only remaining window requests, not an already dispatched native operation.
- Show capture Stop, resource closure, audit and optional trace separately.
  An unfinalized prefix is not labelled saved/finalized or loss-free capture.

## Evidence matrix

| Claim | Focused evidence / near miss | Still unproven |
| --- | --- | --- |
| Storage-only dispatch | Real component, existing native DTO, fake desktop calls; live/busy/duplicate/closed-admission/absent cases | Native WebView and disk/HIL behavior |
| Exact bounded continuation | First reply then next file; foreign/invalid reply, rejection, stale handler, unmount | Crash durability or background completion after app exit |
| Honest partial result | One finalized file + failed/prefix/uncertain companion; no command latch reset | Source completeness, indefinite recording |

TDD then one targeted read-only review of identity, partial failures and view
lifetime. Final reference frontend clean install/build/aggregate plus Markdown
and whitespace gates. Backend/wire code stays unchanged; existing native
storage composition is reused, not reimplemented. No hardware run or firmware
action; incident #86 remains open. No new theme, docking, panels, arbitrary
recording paths or global Start/Record lifecycle.

## Batch checkpoint

Current ready outcome: complete and integrate this workflow. Next functional
candidate is reopening a saved guarded recording in the UI; inspect its actual
owned-attempt/read-only boundary before selecting that slice. Generic saved
project/setup, long-running storage, panels/rest-bus and physical servo remain
their separately planned milestones, not an unbounded batch authorization.

## Software verification

- Red-first component check failed without the action. Focused suite passes
  audit+trace, audit-only, closed admission, live-source refusal, duplicates,
  known failures on either file, rejected/foreign/not-joined replies, explicit
  Refresh, unmount and no lifecycle/control dispatch.
- A new stale handler/replacement-attempt test failed before the rendered
  attempt/latest-receipt identity check; both combined and individual file
  handlers now refuse it. Completed files cannot be retried by old handlers.
- One targeted read-only completed-diff review PASS: identity, partial/uncertain
  results, duplicate/stale handlers and unmount; no backend/authority change.
- Reference Node24.21.0/npm11.19.0 clean install, final build and full frontend
  gate PASS, including unavailable-trace wording and either-file failure.
  `cargo xtask docs` (242 Markdown files) and whitespace PASS. Logs retained as
  `/tmp/cansim-file-completion-{ci,build,frontend,docs}.log`.

No native-window, disk/storage composition, HIL or root-cause proof is added.
Existing native services still own finishing and return their actual receipts.
The unchanged lockfile's source-map-js advisory remains separate from this work.
