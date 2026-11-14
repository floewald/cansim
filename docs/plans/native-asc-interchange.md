# Native ASC frame interchange, first profile

Base fc3e809; branch codex/native-asc-interchange. Deep lane, offline only.
LOCAL-001 integrated in PR162. Bounded plan review passed with closures below.
Outcome: load bounded ASC text, inspect original-line CAN frames, export a
normalized frames-only ASC through one inward application service used by native
UI and MCP. No file execution, hardware, simulation, recording owner mutation,
CANoe-project conversion, BLF or claim of full CANoe acceptance.

New application-owned ImportedCanTrace/TraceRecord and TraceCodec port. New
outward cansim-trace-asc adapter implements bounded parsing/writing using
validated core frame types. Composition roots supply the adapter. Imported
observations carry unknown external capture fidelity, original source digest and
line number; Rx/Tx are file labels, not peer acknowledgement or bus proof.

Input limit 32768 UTF-8 bytes, 64 frames, 256 lines. One block, base hex and
absolute offset timestamps; source headers and text retained unchanged by the
caller. Decimal seconds up to six fractional digits, exact integer nanoseconds;
monotonic nondecreasing including equal timestamps. Reject overflow, relative
(delta) timestamp mode, decimal base, malformed/truncated records and unsupported
events rather than skipping them. Classic data/remote, standard/extended IDs,
legal FD lengths/DLC, BRS/ESI and channel1..65535. Unsymbolized FD profile with
validated known flags and explicit metadata handling; no error-frame support.

Export keeps frame order, channels, directions, identities, payloads, flags and
microsecond offsets. Canonical frames-only ASC uses a clearly documented nominal
epoch origin. Loss report names original date/trigger labels, comments and any
FD timing/CRC metadata omitted, by source line; unknown semantic event types
refuse. Export refuses unless the caller explicitly accepts the reported
metadata losses. Original import remains untouched; no source-fidelity or clean
recording claim. No conversion of .csrs journal/audit facts in this first slice.

UI: offline trace inspector, explicit file load, source-identified table and
export frames-only action with visible losses, no auto-run. MCP read-only tools
inspect and return an export string, no filesystem writes; strict fields,
limits and text/structured parity. New selections invalidate old pending replies.

Evidence: red-first parser tests; owned mixed Classic/FD fixture produced with
python-can4.6.1, Rust export parsed with independent python-can reader; preserve
semantic tuples and exact integer times in native roundtrip. Exercise invalid
identity/DLC/flags, unsupported lines, truncated footer, backwards/sub-microsecond
time, frame/source bounds and export refusal. Real MCP bridge permissions,
native producer/UI fixtures and stale/error loading. Full core, affected native,
frontend and docs gates. One adversarial review focusing on silently lost trace
facts and misleading provenance. Independent test is not actual CANoe acceptance.

Plan review closures: zero-length FD remains data and receives a native roundtrip
regression; the python-can4.6.1 zero-length-FD misclassification is explicitly
excluded from its otherwise independent tuple check. No FD remote grammar is
accepted. Redundant FD/BRS/ESI flag bits must agree exactly with fields; unknown
bits and both contradiction directions refuse. Generated duration/length/CRC/
bit-timing zeroes are placeholders, never measured metadata, stated in the
export receipt and user guide. Source nonzero metadata is enumerated as lost.

## Evidence matrix

| Acceptance / boundary | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Independent ASC writer → Rust adapter → core CAN | `interchange` imports owned python-can4.6.1 mixed fixture; rejects invalid IDs, DLC, flags, lengths, times and missing footer | Arbitrary ASC versions/event types |
| Native writer → independent reader | `verify_export.py` compares five complete frame tuples; native zero-FD test covers documented reader defect | CANoe acceptance, wire CRC |
| Adapter → application → UI/MCP | Real read-only bridge/parity/revocation and native producer fixture; frontend stale-source, duplicate/error and loss-aware export checks | Native visual/save-dialog acceptance |
| Resource and provenance bounds | Maximum64 FD64 frames with metadata through the actual bridge; source limits, exact clocks and original line references | Large trace throughput, capture completeness |

Current implementation returns generated text rather than writing a file; native
save integration is a named follow-up. The original imported source is never
modified. The known independent-reader zero-byte FD discrepancy is not copied
into the implementation. Plan review findings are closed; focused parser, UI
and real bridge tests and independent reader checks pass.

Final verification on code `e19397a` against `fc3e809`: `cargo xtask check`
passes (369 Markdown files), full automation package passes, native desktop
133 tests and strict Clippy pass; reference Node24.21.0 frontend build and full
aggregate pass. Only documentation/Git fixture attributes followed that code.
The independent writer leaves trailing spaces on empty payload lines; preserve
its exact bytes with a path-specific whitespace/line-ending attribute.
No native visual or CANoe acceptance was performed. Logs: local `/tmp/asc-*`.
