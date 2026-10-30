# Configurable virtual motor project

Branch `codex/configurable-virtual-motor-project` from synchronized main
`3d15ca8` (PR135). This is the next authorized software outcome toward a
flexible rest bus. The servo demo remains the immediate benchmark.

## Outcome and boundaries

Create a versioned, Cansim-owned virtual motor project that combines the
existing validated v1 CAN topology with 1–8 explicit `motor-target-v1`
controller-to-motor port bindings and target ticks. Imported ARXML remains a
separate definition, never executable behavior. Validation must reuse the same
rules as the existing motor project runner before execution; preserve duplicate
key and unknown field rejection even in nested topology. Existing topology
files and their meanings remain unchanged. No physical adapter, port, hardware,
LIN or arbitrary ECU behavior is accepted.

Provide a usable desktop route to configure and validate the bindings, save a
new project and reopen it, then run the real existing isolated shared-clock
simulation. Reuse existing project authoring and fixed two-motor presentation
where appropriate. Clearly present the fixed one-command, 100 ms behavior, one
fixture per network, and results with frozen setup and original network/frame
provenance. The run is finite, virtual, separate from the active workspace and
unrecorded. Protect against stale async results and partial/overwriting saves.
Do not imply CAN FD behavior merely because a topology supports FD.

Expose equivalent inline validation and isolated run to AI/API clients through
the application owner; execution requires existing virtual-control permission.
Do not expose arbitrary filesystem access to MCP. Bound request and reply sizes,
including JSON escaping, and reject unrepresentable input explicitly rather than
silently losing setup or evidence. Full frozen project plus bindings accompany
results; authored labels are not content identities. A subsequent slice may
connect this setup to imported definitions and a general simulation lifecycle.

## Verification

Deep lane, with red-first meaningful behavior and near-miss tests: strict nested
parsing and size bounds; wrong/missing/reused/cross-network bindings; two buses
with swapped targets, unchanged active owner and stable frozen input; save-new,
reopen and stale-preview behavior; producer-backed desktop component tests; real
read-only/virtual-control/revoked MCP bridge and reply-bound tests. Independent
review covers identity, deterministic timing, isolation, authority and desktop/
API equivalence; run core/native/frontend gates with the Python virtual
environment. Native visual and physical evidence are separate and not implied.
AI/API impact: covered by shared inline validation and isolated execution; no
arbitrary AI file operations or recording support are claimed.

## Implementation checkpoint

Application validation and runtime share the same binding checks. Red-first
application tests cover invalid ports, cross-network/reused bindings and targets,
plus frozen input, swapped targets and original per-network observations. The
adapter uses raw nested JSON to preserve duplicate-key rejection, saves only to
a new file and reopens the saved project. Desktop and MCP use this same setup.

Read-only MCP validation and virtual-control execution pass over the actual
bridge, with denied and revoked access and an unchanged active owner. An
extreme valid setup with 16 networks, 32 participants, 64 ports/connections,
8 bindings and an escaped name used 31,502 request bytes and produced 35,801
compact / 73,993 legacy reply bytes, below their respective limits. The first
broad automation/local test run exposed two stale tool-count expectations;
after updating them, the identical complete command passed.

Independent review found queued stale draft/destination actions and incorrect
result lookup when one participant has ports on two networks. Red-first
regressions and fixes now bind actions to synchronous draft/path identities and
identify results by validated network and participant; a real native producer
fixture exercises the shared-participant case. The reviewer passed the fixes.
The UI explicitly describes the isolated, finite, unrecorded and Classic-only
behavior; visual acceptance on the Mac and all physical operation remain open.

The first core gate at `eec79cd` failed only on Rust module ordering in the
formatter, receipt `target/cansim/validation/1793394291997799000-8023-0/receipt.tsv`.
After the format-only `74c30e8`, core passed with the virtual environment on
PATH: `target/cansim/validation/1793394364404732000-9511-0/receipt.tsv`.
Native and frontend passed on clean `eec79cd` and remain applicable to that
format-only change: `target/cansim/validation/1793394291997802000-8022-0/receipt.tsv`
and `target/cansim/validation/1793394296412673000-8257-0/receipt.tsv`.
A concurrent frontend launcher initially could not execute the Cargo helper;
no frontend checks started in that attempt. The successful receipt above is
from the subsequent launch.
