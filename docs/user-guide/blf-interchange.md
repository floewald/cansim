# Bounded native BLF interchange

The first BLF reader/writer is available through read-only MCP and the command
line. Desktop file selection and native saving are available under **Bench → Offline
trace files**. Export returns bytes until an explicit Save action is confirmed.
It uses native Rust with no Python runtime. Imported data never starts a session
or transmits traffic. Capture fidelity stays unknown and Rx/Tx are file labels,
not acknowledgements or proof of a complete electrical capture.

## Supported profile

At most 32768 input bytes, one container, 8192 decompressed bytes and64 frames.
The profile accepts a 144-byte LOGG header with binary-format version2.6.8.1,
one v1 LOBJ container (uncompressed or zlib), v1 object headers and only
CAN_MESSAGE type1 / CAN_FD_MESSAGE type100. Classic data/remote and FD data,
standard/extended IDs, legal DLC/lengths, BRS/ESI, channel and direction are
preserved. Zero-byte FD remains data. Time-unit flags1 (10 microseconds) and2
(nanoseconds) convert with checked integer arithmetic to exact offset strings;
no system-clock conversion is inferred from the original SYSTEMTIME fields.

Unknown versions/objects/flag bits, multiple containers, malformed lengths,
reserved/unused nonzero padding, backwards time, invalid identity and FD remote
forms refuse. File/container/object sizes and counts must agree. Decompression
uses a fixed8193-byte buffer, requires StreamEnd/checksum validation and exact
input consumption, and rejects output above8192 bytes. The parser does not scan
past corruption. A malformed or partial file yields no partial-success report.
This is not full BLF coverage: CAN_MESSAGE2, CAN_FD_MESSAGE_64 type101, multi-
container files, other bus/event objects and large recordings remain pending.

Reports identify the original binary SHA256 and every frame's container file
offset, decompressed-container offset and object index. A decompressed offset
is not an offset into the original compressed file. Text ASC references remain
source lines; neither import is relabelled as a live Cansim journal observation.

## Export and loss acceptance

Inspect first. Normalized export requires explicit acceptance of the returned
loss list: original producer identity, original start/stop SYSTEMTIME and any
nonzero FD frame-length/bit-count metadata are omitted. The writer produces one
uncompressed container, unspecified origin and nanosecond timestamps. Generated
zero timing fields are placeholders, not measurements. Frame semantics and exact
offsets are retained; original source bytes stay untouched. Structural validity
is not Cansim recording finalization or CANoe-version acceptance.

MCP tools: `cansim_blf_inspect` takes `data_base64`; `cansim_blf_export` takes the
same field and `accept_metadata_loss: true`. These return data only, without
filesystem access. Export includes `data_base64`, `source_digest`, `losses`,
`synthetic_metadata: true`, `saved: false`. Inspect returns frame arrays, exact
`at_ns` strings and typed source references. Unknown/duplicate fields refuse;
revoked bridge access refuses. The encoded input is capped at43692 bytes before
decoding, then decoded length is capped at32768. The normal MCP request bound
also applies. Clients own any explicit saving of the returned bytes.

```text
cargo run -p cansim-automation --example blf -- inspect < sample.blf
cargo run -p cansim-automation --example blf -- export-frames-only < sample.blf
```

Raw BLF goes to stdin; JSON goes to stdout. `export-frames-only` explicitly
accepts the listed metadata losses. Exit failure produces no report on stdout.
Example validation using the owned synthetic fixtures and optional python-can4.6.1:

```text
cargo run -q -p cansim-automation --example blf -- export-frames-only < crates/cansim-trace-blf/tests/fixtures/mixed-zlib.blf > /tmp/cansim-blf-export.json
python crates/cansim-trace-blf/tests/fixtures/verify_export.py crates/cansim-trace-blf/tests/fixtures/mixed-zlib.blf /tmp/cansim-blf-export.json
python crates/cansim-trace-blf/tests/fixtures/verify_cli.py target/debug/examples/blf
```

The independent reader compares six frame tuples including zero-byte FD. Native
regressions additionally check every truncated fixture prefix, forged outer
sizes around an incomplete compressed stream, extra compressed bytes, an
oversized decompression result, count/identity/flag mismatches and time overflow.
Actual selected-CANoe-version acceptance remains a separate joint check.
Reference layout: [python-can4.6.1 BLF implementation](https://python-can.readthedocs.io/en/v4.6.1/_modules/can/io/blf.html).

Desktop binary selection, inspection and native new-file saving are implemented in [Offline trace files](offline-trace-files.md). These use the same bounded profile as MCP/CLI.
