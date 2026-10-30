# Passive ARXML signal watch for the servo workspace

Branch `codex/virtual-arxml-signal-watch` from synchronized main `6aaa883`
(PR138). The user wants matrix, trace and panel to work together intuitively.

## Outcome and scope

Provide a temporary, read-only watch near the virtual servo panel: explicitly
choose a signal from the currently run-bound ARXML interpretation, then show
the most recent successfully decoded matching sample in the retained virtual
observation window. Present its original raw value, optional imported label and
exact conversion/unit, original frame sequence/time and source identity, plus
an action to focus that original raw frame. A real raw zero is an observation;
no matching retained observation is an explicit absence, not zero or invalid.
Name the retained window/omission count and distinguish stale or rejected later
frames; no inference of freshness, physical position, validity or command.

Identify a signal by selected definition digest/channel, standard CAN ID and
form, message and signal identity—not signal name alone. The existing matrix
explorer is passive and independent; do not silently bind its source to a run.
A selection/source replacement or clear invalidates the watch, as does run
replacement; updates may follow ordinary advances only when the exact owner,
run token, revision and ARXML selection still match. Reject delayed stale
replies. A frame hidden by the raw trace's loaded-ID filter remains selected
with its hidden status made visible, not silently unfiltered. The watch is not
saved panel configuration, a generic signal-control binding, an ECU behavior
or physical feedback.

Use the application-owned projection and existing read-only AI operations, or
a shared read-only query if needed, with equivalent identity/value/absence
semantics. Do not introduce AI filesystem access or new permissions. Retain
raw observations and definition provenance; report the API coverage boundary.

## Verification

Deep lane, TDD and independent review. Test exact signal selection including
the same name in another message, source/channel/form mismatch, before-first
sample vs real zero, valid `ModelPosition` raw10 → 1%, later rejected frames,
retention/eviction, run and definition replacement, stale async replies and
filtered frame navigation. Exercise real application/native producers and
frontend components and real read-only MCP/bridge semantics, including lease
revocation and unchanged active run. Core/native/frontend gates use the Python
virtual environment. Native visual and physical acceptance remain separate.

## Implementation checkpoint

The shared owner validates exact instance, token, run revision and ARXML
selection revision before projecting all defined signals from its retained
window. Focused application tests cover before-first-sample versus real zero,
same signal name across message IDs, raw10 → 1%, selection/run replacement,
retention eviction and later wrong-form/length rejections. Original frame and
source metadata remain attached. Real read-only bridge/MCP tests cover the same
projection, stale requests, revocation, unchanged owner and conservative reply
bounds; the watch does not change the selected definition or run.

The native producer fixture feeds real frontend tests for source display, filter
preservation and passive selection. Independent review found stale navigation
races, including competing later watch and direct chart/raw/ARXML selections;
red-first regressions and a synchronous navigation generation fixed them, and
the reviewer passed closure. Focused native/frontend tests and affected-package
strict lint passed. An initial test fixture lacked a required second action and
was corrected; it was not a production failure. Full gates, native visual
acceptance and physical evidence remain open.

Final core, native and frontend gates passed on clean code commit `de50d53`
with the Python virtual environment on PATH. Local receipts:
`target/cansim/validation/1793396766026127000-30808-0/receipt.tsv`,
`target/cansim/validation/1793396767049373000-30885-0/receipt.tsv`, and
`target/cansim/validation/1793396787730701000-30969-0/receipt.tsv`. The actual
read-only MCP watch also asserts the `CommandFlags` raw-1 label and original
command bytes. Native visual and physical acceptance are not established.
