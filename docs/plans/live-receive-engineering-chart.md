# Shared engineering chart for physical receive views

## Outcome and boundaries

Branch: `codex/live-receive-chart`, based on `8a1be70`.
Replace only the existing H1/H2 receive plots with the shared engineering
chart: actual/target lanes, received markers, legend, grid and raw selection.
Existing application samples own fixture decoding and continuity; the UI adds
no decoder, simulation, capture service, controller configuration or authority.
The static fake Motor Bench remains unchanged.

Physical device clocks can reset and continuity segments cannot establish the
elapsed time between them. Render contiguous segments separately in append
order, measuring milliseconds from each segment's first valid timestamp.
Subtract integer microseconds before conversion to display numbers; retain the
original timestamp and raw sequence in marker evidence. Also split backwards
time within a segment. Never regroup reused segment labels across intervening
segments or connect unknown intervals. This is not a globally correlated clock.

Legend/source text describes retained observations, not historical preset data
or live freshness. On an interruption retain evidence with an explicit warning;
new traffic/control authority remains governed by the existing session.

## Evidence matrix

| Claim | Focused evidence / near miss | Still unproven |
| --- | --- | --- |
| Physical clocks are not stitched or rounded before subtraction. | Pure presentation tests: repeated values, reused segments, backwards time, large absolute timestamps, invalid time. | Gateway clock accuracy or source completeness. |
| Shared chart links real retained raw evidence. | Component tests: click/keyboard marker and raw-row selection, empty input, labels and original timestamps. | Native window rendering. |
| Existing polling drives H1/H2 without control side effects. | Controlled-hook component regressions with fake reports, fault/retention and explicit reconnect cases. | Real serial/ESP communication or movement. |
| Controls and preview boundary are unchanged. | Existing H2 fault guard and browser bridge regressions, targeted read-only review of timing/evidence/authority changes. | New TX, recording, generic sender, ARXML, high-rate performance. |

## Checks and review

TDD: `npm --prefix apps/cansim-desktop run test:physical-chart` and
`npm --prefix apps/cansim-desktop run test:h2`; shared chart/bridge/shell
regressions and frontend build at completion. No Rust DTO/adapter change is
planned. Run the offline docs gate and diff check, not the full hardware/core
suite for a presentation-only slice. One targeted read-only reviewer checks
clock/provenance and unchanged command boundaries, then stops at pass/findings.
No port is opened and no firmware is flashed by this work.

## Checkpoints

- [x] Red/green physical presentation and shared-chart tests.
- [x] H1/H2 integration and fake polling/raw-selection regressions.
- [x] One targeted read-only review: no P1/P2 clock/provenance or authority findings.
- [x] Focused final gates, docs and commit/push on the named feature branch.

The physical grouping regression first failed against an empty implementation;
the H2 integration regression first failed against the old SVG. Green tests
exercise the actual shared component and H1/H2 fake polling, including unchanged
samples, original timestamp labels, keyboard/raw linking and the existing H2
interruption latch/reconnect policy. No Rust DTO/adapter/firmware change.

Final gates passed: physical-chart, shared chart, H1 and H2 regressions,
browser bridge refusal, shell and Hardware-list tests, TypeScript/Vite build,
offline documentation validation (109 Markdown files) and diff whitespace
checks. The shell harness was updated to load/recognize the new chart wrapper;
its navigation, physical mounting and authority/audit visibility checks remain.
No native screenshot, serial connection, physical-CAN or servo verification was
performed. Resume with accepted chart interaction planning, or an explicitly
selected native ESP walkthrough; do not repeat the receive migration.

Next after completion: opt-in native ESP walkthrough (W3b/H2c); accepted chart
interaction controls remain a separate software slice. Rust is the selected
rest-bus engine direction. C authoring/integration is a later decision, not a
second scheduler or a new ABI in this chart slice.

## Independent basic verification follow-up

The [2026-10-09 checks](../../hil/fixtures/esp-stream-2026-10-09-basic.md)
proved short passive real reception/store/reopen (53 CAN frames), browser
preview marker/raw linking and legend visibility, plus focused fake-report
H1/H2 regressions. Eight pre-handshake host faults and one capability retry
remain visible and belong to H3b; the new original-data regression preserves
their analysis, not their serial-level cause. This does not close native
live rendering or guarded TX acceptance.

The user accepted the chart interaction direction. Next software slice: an
explicit follow-live trailing time window, pause/resume following without
stopping reception, and fit-history. The current chart fits loaded history;
it does not yet scroll a fixed-width time window. Keep viewport bounds separate
from recording retention, and retain the existing segment/time provenance.
