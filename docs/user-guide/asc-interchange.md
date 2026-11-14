# Inspect and export a small ASC trace

Open **Bench → Offline trace files**. Choose an `.asc` file or paste its text,
then **Inspect ASC**. The table shows original source line, exact nanosecond
offset, one-based channel, direction label, complete identifier/form, DLC,
payload and FD flags. Selecting/editing a new source clears the old report;
a late response cannot restore it. This tool does not alter the active workspace.

The first native profile supports at most 32768 ASCII bytes, 256 lines and
64 frames. Use the [owned fixture](../../crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc)
for a small example. Supported input is one trigger block with a `date` header,
`base hex timestamps absolute`, an internal-events declaration, a `Begin
Triggerblock` label, `0.000000 Start of measurement` and `End TriggerBlock`.
Comments beginning `//` are accepted. Absolute means nonnegative offsets within
that block, not a timestamp converted to a system clock. Equal offsets keep
file order; backwards timestamps and more than six fractional digits refuse.

Supported frames: Classic data/remote and CAN FD data (including zero bytes),
standard/extended identifiers, channels 1–65535, Rx/Tx labels, legal lengths and
matching DLC/BRS/ESI. Unsymbolized FD lines require the eight-field trailer used
by the independent fixture. Unknown flags, contradictions, decimal numeric
base, relative/delta time, multiple blocks, symbolic names, error/event records
and truncated input refuse the entire import. Nothing is silently skipped.
This is a bounded profile, not support for every Vector ASC variant or a large
recording viewer.

## Frames-only export

Inspect the **export losses** before choosing **Export frames only — accept
listed losses**. The native writer returns normalized ASC text in a read-only
text area. Use **Save new ASC file…** to save it without replacing an existing file.
MCP and the command-line example return the same generated text and loss report.
Original source text remains unchanged.

Export preserves frame order, channel/direction labels, standard versus extended
identity, data versus remote form, payload, DLC, BRS/ESI and exact microsecond
offsets. It replaces original date/trigger labels with a nominal epoch, normalizes
the internal-event declaration, drops comments and explicitly lists any nonzero
FD trailer metadata omitted by source line. Generated duration, length, CRC and
bit-timing zeroes are placeholders, not measured bus values. Formatting changes
are intentional. A request that does not accept metadata loss is refused.

External capture fidelity stays **unknown**. Rx/Tx labels do not establish
transmission, acknowledgement or a complete electrical capture. An ASC footer
is not a verified Cansim recording finalization marker. Exporting `.csrs`
recordings/journal audit facts, preserving arbitrary metadata, native save dialogs
and actual CANoe-version roundtrip acceptance remain follow-up work.

## AI and scripts

Read-only MCP clients can call:

```json
{"name":"cansim_asc_inspect","arguments":{"document":"<complete ASC text>"}}
```

After inspecting the returned `losses`, call `cansim_asc_export` with the same
`document` and explicit `accept_metadata_loss: true`. Input is text, never a
filesystem path. Unknown/duplicate fields refuse. Export returns `document`,
`source_digest`, `losses`, `synthetic_metadata: true` and `saved: false`.
Inspection returns profile, SHA256 source identity, unknown external fidelity,
source-line references and exact decimal `at_ns` strings. Tools do not execute
code, open a session, replay traffic or write files. Revoked bridge access refuses.
The usual encoded MCP request limit also applies; output is bounded by the same
frame/source limits and checked through the real bridge.

```text
cargo run -p cansim-automation --example asc -- inspect < sample.asc
cargo run -p cansim-automation --example asc -- export-frames-only < sample.asc
```

Both commands print JSON; choosing `export-frames-only` explicitly accepts the
listed metadata losses. UI/native/MCP/CLI compose the same application service
and Rust ASC adapter. The independent python-can4.6.1 reader verifies the owned
mixed-frame export; its known zero-length-FD misclassification is excluded from
that comparison and covered by native tests. No Python is required in production.

Desktop file selection and new-file saving are now available in [Offline trace files](offline-trace-files.md). MCP export still returns text without saving.
