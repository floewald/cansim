# Native finite recording controls — software-only tracer

## Base and outcome

Branch `codex/finite-recording-controls` from synchronized `main` at `9f5f4a0`.
Connect the existing finite application workspace to native commands and a small
Analysis view. One independently useful fake-source recording loop, not a live
ESP recorder, generic input API or product-wide UI redesign.

## Contract

- App-managed state owns the workspace and fixture progress, not a React window.
  All native recording filesystem operations run in blocking workers behind a
  dedicated lock, never the existing hardware/session locks. No cleanup/Drop
  finalization; navigation cannot issue Stop or open/close a source.
- Explicit Start takes no path/port/source/frame argument. Read the persisted
  Settings policy under its lock, release it, then bind the snapshot in the
  application workspace. Malformed preferences fail before creating an attempt.
- Use the existing fake Motor Bench events without writing an intermediate
  snapshot. Expose that same pure four-event sequence from the application
  fixture; the old snapshot hook must retain identical event bytes/order.
- A manual Advance command appends exactly one fixture event. It advances the
  producer cursor only after successful persistence; failure stays latched and
  inspectable. Exhaustion is separate from Stop/finalization/completeness.
  Fixed fake source includes explicit loss; no wall-clock simulation is added.
- Commands accept only a canonical decimal owned attempt token. Unknown/foreign
  handles, wrong state and duplicate Start are refused without changing another
  attempt. Retention remains eight; explicit terminal metadata Forget deletes no
  files. Do not accept arbitrary raw events or artifact paths from the browser.
- Stop closes intake; a separate Finalize confirms writer structural completion.
  Health reports source label, destination, state, admitted/acknowledged/pending
  counts, limit, first failure and fixed-fixture progress using exact strings.
- Reopen returns the existing immutable analysis of this owned attempt: original
  raw facts and segmented motor samples, prefix/finalized disposition and unknown
  source-retention completeness. At most four facts/two samples in this profile;
  no arbitrary-reader API, inspection paging service or persistent catalog.
- Frontend actions are manual, serialized and guarded before rerender. Errors
  retain prior evidence; failed mutations permit explicit health refresh. No
  optimistic completion or silent retry. Late/unmounted replies cannot replace
  newer data. Browser preview refuses all recording commands and has no fallback.

## Evidence matrix

| Claim | Focused evidence / near miss | Not proved |
| --- | --- | --- |
| Settings are bound at Start | Real preferences → Start → settings change → old destination unchanged; malformed preference/no files | Native OS permission/space over time |
| Ownership and failure are honest | Native controller real-file tests: duplicate Start, foreign token, Stop/Finalize, blocked next chunk, preserved health | Live serial intake or high-rate contention |
| Same fixture, exact saved facts | Extracted sequence equals legacy reopened snapshot; manual advance counts/order, loss and prefix reopen | Electrical CAN/timing or physical motor movement |
| Frontend cannot mutate accidentally | Component tests: manual actions, duplicate guard, errors/refresh, remount/late replies, hidden view, preview refusal | Native window/rendering, detached multiwindow acceptance |
| Analysis is read-only | Prefix/finalized DTO tests and chart/raw links preserve sample origin; unknown retention remains null | Persistent import/catalog or generic replay |

## Verification and resume

One targeted adversarial review: source/path/handle ownership, failure versus
completion and window lifetime. Stop at PASS or actionable findings; no broad
repeat review. TDD at the fixture/native/component boundaries. Final relevant
gate: core `cargo xtask check`, desktop tests/Clippy, affected component/bridge/
shell tests and TypeScript/Vite build, Markdown/diff checks. No HIL action.

## Completed checkpoint — 2026-10-10

- [x] Pure Motor Bench input reused without changing the legacy snapshot.
- [x] Native dedicated worker/controller and registered command boundary.
- [x] Start-bound persisted settings, owned tokens and bounded handles.
- [x] Manual Advance, separate Stop/Finalize and immutable prefix/final reopen.
- [x] Analysis controls, honest health/errors, chart/raw selection and preview refusal.
- [x] Targeted adversarial plan and implementation closure: PASS, no P1/P2.
- [x] Architecture, backlog, getting-started and resumption pointer updated.

Red-first native/fixture/component checks failed at their missing boundaries
before implementation. Final code evidence on integration base `9f5f4a0`:

- `cargo xtask check`: passed (format, core lint/tests and Markdown).
- `cargo test -p cansim-desktop --offline`: 29 passed, including five new
  real-file controller scenarios. Blocked chunk append retains the first cause,
  prior acknowledgements and verified prefix; no cursor advance or retry.
- `cargo clippy -p cansim-desktop --all-targets --offline -- -D warnings`: passed.
- Desktop `test:finite-recordings`, `test:settings`, `test:shell`, `test:latest`,
  `test:bridge`, `test:physical-chart`, `test:h1` and `test:h2`: passed.
- Desktop TypeScript/Vite `build`: passed. Component tests include duplicate
  actions, wrong-state/foreign-reply refusal, failure refresh, process-owned
  handle recovery, lifetime replay and preview no-I/O. Shell tests preserve the
  mounted recording pane while switching source, workspace and Settings.

This is **software evidence**, not a native OS-window walkthrough, cross-platform
acceptance, live ESP recording or representative-load proof. No hardware was
opened, reset, flashed or commanded. The fake fixture has four facts/two samples;
source completeness is unknown even after writer finalization.

Next safe action: publish this bounded outcome and request its PR merge approval
before unrelated work. Native walkthrough/live intake and long-running capture
remain separate acceptance slices. Focused resume check:
`cargo test -p cansim-desktop --offline finite_recordings`.
