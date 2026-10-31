# Searchable named values in the servo matrix

Status note: the later [linear conversion slice](arxml-matrix-scaling.md)
extends this historical profile with bounded exact scaling and optional units.

Branch `codex/servo-matrix-named-values` from synchronized main `d09864a`
([PR130](https://github.com/floewald/cansim/pull/130)). The user specifically
wants to find values in the matrix, so extend the existing strict ARXML profile
and explorer with one bounded example of named raw values. No hardware access.

## Outcome and profile

Support an in-document `COMPU-METHOD` `TEXTTABLE` referenced from an
`I-SIGNAL`'s `SYSTEM-SIGNAL` physical properties. Each entry maps one explicit
unsigned raw point to bounded plain text. Accept explicit closed equal decimal
lower/upper limits and a `COMPU-CONST/VT` value; reject other categories,
intervals, duplicate/out-of-range values, unknown content/attributes, bad or
unresolved references and unreferenced methods. Bound entry count, labels and
the total output, including the MCP response envelope. A method reused by
signals must fit each signal's width. Unlisted raw values are not automatically
invalid. Existing files with no method remain supported and retain their meaning.

Extend the owned servo definition with `CommandFlags` values 0 = disabled
command, 1 = enable command, consistent with the
[fixture contract](../fixtures/motor-target-v1.md). These are command meanings,
not measured or simulated movement. Continue to keep original source separate
from Cansim-owned configuration. Do not claim general AUTOSAR, signed values,
scaling, units, CAN FD, LIN, ECU behavior or schema validation.

The narrow closed-point `TEXTTABLE` shape is supported by the official
[AUTOSAR Software Component Template example](https://www.autosar.org/fileadmin/standards/R4.3.1/CP/AUTOSAR_TPS_SoftwareComponentTemplate.pdf)
and [Manifest specification](https://www.autosar.org/fileadmin/standards/R22-11/AP/AUTOSAR_TPS_ManifestSpecification.pdf),
which also describes alternative representations that this slice will reject.
These are semantic references, not proof that our fixture passes an XSD.

Expose the parsed named values in the shared read-only application matrix
projection and existing desktop/MCP operation. In Bench search the textual
label as well as the raw value; show it beside the owning signal and message.
Separate exact numeric-value search from CAN-ID search so a number's meaning is
clear, and never confuse definitions with actual trace samples. Retain exact
source digest, stale-load safeguards and independent owner semantics. Existing
trace raw decoding must not silently change; any trace label presentation is
outside this slice unless separately covered.

## Acceptance and evidence

| Claim | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Named values preserve imported meaning | Red-first parser/real fixture tests, wrong refs, duplicates, unsupported intervals, width/bounds, missing and unreferenced definitions; independent pinned `cantools` comparison. | Complete AUTOSAR schema/industrial matrices. |
| Search finds actual defined values | Real frontend component tests search by label and raw value, no-result/clear, selection and source replacement; values identify owning signal/message. | Native macOS visual and colleague usability acceptance. |
| UI and API use the same bounded data | Producer-generated native fixture, actual read-only MCP composition, encoding-size bound and unchanged owner; unsupported source rejected. | Physical traces, LIN/FD, arbitrary paths. |

AI/API impact: **covered** by extending the existing read-only inline matrix
inspection result; it returns bounded raw/label entries. Clients can search the
same full structured snapshot. No new permission, simulation authority,
filesystem access or runtime Python. Deep lane: focused TDD, one independent
review of reference/semantic and size boundaries, then core/native/frontend
gates in the Python virtual environment. Native rendering remains separately
recorded if the Mac is unavailable.

## Checkpoint

The strict profile now limits each method to 8 entries, each label to 1–64
UTF-8 bytes, and the complete projected matrix to 64 entries and 2048 label
bytes even for reused methods. The owned servo example maps `CommandFlags`
0 and 1 to the two command descriptions. Definition tests compare unchanged
raw values and warnings with/without the table, including an unlisted value.
Pinned `cantools==45.1.2` independently returns the same choices and leaves an
unlisted value numeric; this is not XSD validation.

Focused definition, application, actual read-only MCP bridge, native producer
and frontend tests pass. The MCP tests exercise an accepted maximum shared
method plus a conservatively escaped maximum response. The frontend build and
format/docs checks pass. Independent review passed the reference, rejection,
size and UI/API parity risks; it did not establish industrial ARXML, XSD or
native visual/accessibility acceptance. Full core, native test/strict-lint and
frontend gates passed at code commit `efa08db`. No physical action was taken.
