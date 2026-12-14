# Vector interoperability

The target is broad native, bidirectional interchange with a Vector-based
workflow: open supported external files directly in Cansim and export files
usable in CANoe without requiring manual conversion. Coverage grows through
tested version/content profiles; reading a file does not imply lossless writing
or execution compatibility. Full CANoe project interchange is a discovery target,
not a current capability or an assumption that all project files are binary.

| Artifact | Initial direction | Notes |
| --- | --- | --- |
| DBC | Bounded import exists; export follow-up | Publish supported decoding/writing semantics separately. |
| ASC | Bounded native import/export implemented | [First profile](../user-guide/asc-interchange.md): 64 Classic/FD frames, exact offsets, original source references and explicit frames-only export losses. Full variants, large traces and CANoe acceptance pending. |
| ARXML | Bounded import implemented; export/extension follow-up | Reference validation, scaling/units, named values and [explicit FD data up to 64 bytes](../plans/wide-fd-matrix.md). General AUTOSAR support remains open. |
| BLF | Bounded native read/write and MCP/CLI implemented | [One-container profile](../user-guide/blf-interchange.md): objects1/100, plain/zlib, exact offsets and explicit losses. UI opening/new-file save implemented; additional objects and multi-container files pending. |
| MF4 | Native read/write follow-up | ASAM standardized binary measurement format; select bus/signal profile and metadata. |
| LDF | Later | Add only when a concrete LIN need exists. |
| ODX/PDX | Later | Comes with UDS/diagnostic support. |
| CANoe `.cfg` and project dependencies | Selective inspection/import/export discovery | Need a representative version and lawful examples; no verified public general roundtrip contract. Keep unsupported nodes visible. |
| CAPL `.can` and panels | Source inspection/migration discovery | Displaying source does not implement CAPL execution or panel behavior; compiled artifacts are a separate boundary. |

Vector itself identifies DBC, LDF, FIBEX, and ARXML as network-database formats,
and BLF/ASC/MF4 as important logging interchange formats. Cansim will publish
its exact supported subset and round-trip guarantees per release rather than
claiming broad compatibility.

Imported external artifacts remain immutable inputs. Cansim-owned workspace and
simulation configuration will have a documented, version-controlled format.

## Correctness before breadth

Use owned fixtures, malformed/truncated files, identity/length/flag near misses,
timestamp precision and ordering checks, then actual writer-to-reader roundtrips.
An independent reader/writer must check the selected profile; our own reader and
writer could share a bug. Final CANoe acceptance requires the selected CANoe
version later and must remain marked pending until run.

Export reports must enumerate unsupported records, precision changes, metadata
and Cansim-specific audit facts that the destination cannot represent. Refuse a
lossless-export request if necessary; an explicitly accepted lossy export keeps
the original recording and a loss report. Never silently claim all workspace
behavior is preserved by exporting its bus log. Retain imported artifacts
unchanged and keep any generated Cansim configuration separate.

Both UI and MCP use the same import, inspect, validate and export operations;
opening an artifact must not execute its code or enable hardware. Import/export
is planned where not explicitly marked implemented above.

References: [Vector logging formats](https://support.vector.com/sys_attachment.do?sys_id=db1c8c60879e9e908816dd383cbb3554),
[python-can ASC/BLF implementations](https://python-can.readthedocs.io/en/stable/file_io.html),
[ASAM MDF](https://www.asam.net/standards/detail/mdf/).
