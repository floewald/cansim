# Named values in the virtual trace

Branch `codex/virtual-trace-named-values` from synchronized main `49305ed`.
The user requested a practical demo test guide and authorized continued
software work. [PR132](https://github.com/floewald/cansim/pull/132) adds the
guide. This slice connects the already-supported matrix meaning to the virtual
trace without requiring hardware or a wider UI redesign.

## Outcome

When a virtual trace frame matches the explicitly selected bounded ARXML
definition and a signal's raw value has a `TEXTTABLE` entry, show its label
alongside the numeric raw value and the original frame reference. An unlisted
value or a signal without a table stays numeric, without an inferred validity
warning. Wrong frame form/length stays a rejection. The label describes the
selected source definition, not a measured actuator state or physical movement.
Selection digest/revision and existing stale-selection safeguards remain
visible. Labels are never written into original raw facts or recordings.

Desktop and read-only MCP use the existing application decoder's
`DecodedSignalSample::enum_label`. Preserve current raw values, signal names,
identity and public fields; add a bounded representation for labels. Where
MCP catalog/index compression is necessary, document its field semantics and
exercise its existing bridge size limit against worst-case escaping and
64 observations. No generic ARXML, physical decoding, simulation behavior,
CAN FD/LIN or recorded-trace decode is implied.

## Acceptance and evidence

| Claim | Evidence / near miss | Not proven |
| --- | --- | --- |
| Raw plus correct label from selected definition | Real virtual servo frame and selected definition composition; no-table, unlisted value, rejected frame, selection swap/clear and unchanged raw evidence. | Physical motion or arbitrary ARXML. |
| Desktop and API share semantics | Native producer DTO + frontend interaction; actual read-only shared MCP projection with original frame references and definition identity. | Another OS or all MCP clients. |
| Responses remain bounded | Accepted maximum-size fixture and conservatively escaped maximum retained trace through actual bridge/frame limits. | General traffic-load or unbounded trace behavior. |

AI/API impact: **covered** by extending the existing read-only trace result;
no new permission, execution, filesystem access or hardware authority. Deep
lane: red-first tests, one adversarial review of provenance, stale selection
and response-size bounds; then full core/native/frontend gates with the Python
venv. Update the user guide with the new trace behavior. Native visual review
remains pending while the Mac is locked.

## Checkpoint

The application regression exercises a real `0x100` servo command, preserving
raw bytes and identity as definitions are selected, swapped and cleared. Native
and shared read-only MCP projections expose the existing decoded label; MCP
uses a response-local deduplicated catalog and optional sample index. Focused
application, bridge, native DTO and frontend tests pass, including unlisted
values, no table, stale selection and a maximum escaped bridge envelope.
Independent review passed after a red-first fix made the trace's local UTF-8
loader preserve a BOM like the matrix viewer; otherwise the same file could
have had different source digests. Full core, native tests/strict lint and
frontend gates passed at code commit `417bcd0`. No native visual or physical
acceptance is claimed.
