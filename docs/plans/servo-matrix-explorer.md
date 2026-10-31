# Servo matrix explorer

Status note: the later [linear conversion slice](arxml-matrix-scaling.md)
extends this historical profile with bounded exact scaling and optional units.

Status note: the later [named-value extension](servo-matrix-named-values.md)
extends this initial profile and search. The scope below records this slice's
original behavior rather than describing that later extension.

Branch `codex/servo-matrix-explorer` from synchronized `main` `a1527ae`.
The user wants an intuitive servo demonstration and a searchable matrix viewer
that can later inform panels and rest-bus setup, before considering the larger
industrial CAN FD/LIN ECU. No physical activity or gateway-worktree access.

## Outcome and boundaries

In Bench, independently inspect the bundled servo ARXML or a user-selected
local file without opening, starting, replacing or advancing a run. The same
strict bounded importer produces a read-only application projection for both
the desktop and a discoverable read-only MCP operation taking inline source.
Search message/signal names and decimal or hexadecimal CAN IDs, select a
result, and inspect its channel, frame name, ID, byte length and signal name,
absolute frame bit position/length, unsigned little-endian encoding, and
representable raw range. Show this as an encoding range, not an imported valid
range. The bundled offset probe is a definition, not normal servo traffic.

The supported profile explicitly rejects units, scaling, enumerated labels,
declared ranges, ECU ownership, FD, LIN and cross-file references. Indicate
those semantics are unavailable; do not claim they are absent from arbitrary
files, infer behavior or display live signal values. Unsupported sources fail
with useful diagnostics, preserving the previous successful preview. Current
limits are 32768 source bytes, one channel, 16 messages and 16 signals total.
Search of named/physical values requires a separately verified importer
extension and owned examples; it is an explicit next backlog item. No source
is silently persisted; imported material remains distinct from owned configs.
Source digest and profile identify the inspected snapshot; do not promise
durable signal-binding identity until source-qualified paths are modeled.

## Acceptance and evidence

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Real definitions, independently of a run | Strict parser → application projection of bundled source; bit-offset probe, invalid/unsupported source and bounds. | General AUTOSAR compatibility or observed traffic. |
| Find and understand a definition | Bench UI searches names and decimal/hex IDs, selects details, handles no match/clear and clearly labels missing semantics. Failed or stale load cannot replace valid data. | Native accessibility and colleague acceptance. |
| Shared structured access | Actual read-only MCP call returns equivalent bounded projection with source digest; malformed/unsupported input rejects and run owner is unchanged. | Arbitrary filesystem API, FD/LIN, engineering-value search. |
| Demo remains safe | No run mutation or physical access; tests keep virtual owner unchanged. | Physical motion and HIL behavior. |

AI/API impact: **covered** by the same application operation on an explicitly
supplied bounded inline document, without a path, control permission, or source
storage. Result bounds, profile, raw meaning, errors and examples are documented.
Search is presentation filtering over the complete bounded structured result;
clients can filter the identical data. Deep lane: red-first tests, independent
review of source identity/semantic truth, then core, native and frontend gates
with the Python virtual environment. Native UI rendering is checked where the
Mac is available; a locked machine is reported as pending, not a pass.

## Implementation checkpoint

The strict parser produces the standalone application projection and both
desktop and read-only MCP use it. Focused application, definition, desktop,
frontend and MCP tests pass, including rejected source, a nonzero PDU offset,
an unchanged running owner, stale/failed loads and matching source identity.
The complete automation suite initially found an outdated tool-count test;
after correction it passed. Independent review identified a desktop UTF-8 BOM
normalization issue and passed closure after red-first UI, native and actual
MCP regressions established exact input identity.
The Mac was locked at the availability check; native visual acceptance remains
pending. No hardware action was taken.

The full core and native gates passed on code commit `4981d8e`. The first
frontend gate failed in the shell test's custom module loader, which lacked a
stub for the new component. The shell test and separate real explorer test
pass after the test-only loader fix, reviewed independently; the full frontend
gate passed on `96f2bf9`. Actual placement in Bench still needs a native or
integrated visual walkthrough. No HIL behavior is established.
