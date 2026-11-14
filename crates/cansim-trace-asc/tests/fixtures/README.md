# Owned ASC interchange fixture

`python-can-4.6.1.asc` contains five synthetic messages, produced by the pinned
independent writer using `TZ=UTC python generate.py` with python-can4.6.1.
The exact writer output includes trailing spaces on empty payloads; the
path-specific Git whitespace attribute preserves those original bytes.
No vehicle or hardware evidence is included. Timestamp origin is nominal;
expected tuples are asserted by Rust and independently compared after export.
Classic standard data, extended remote, FD12/FD64 with BRS/ESI, two channels,
Rx/Tx labels, equal offsets and zero-length Classic data are represented.

Optional independent verification (isolated Python environment):

```text
cargo run -q -p cansim-automation --example asc -- export-frames-only < crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc > /tmp/cansim-asc-export.json
python crates/cansim-trace-asc/tests/fixtures/verify_export.py crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc /tmp/cansim-asc-export.json
```

The python-can4.6.1 ASC reader misclassifies FD data with zero payload as remote;
that case is tested natively and excluded from the independent comparison.
The writer/reader code is an optional test oracle, not shipped or called by the
Rust implementation. Generated zero timing/CRC fields are placeholders.
Actual CANoe-version acceptance remains pending. See the
[profile guide](../../../../docs/user-guide/asc-interchange.md).
