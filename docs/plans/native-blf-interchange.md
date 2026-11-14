# Native bounded BLF codec and AI operations

Base b04fae7 after PR163; branch codex/native-blf-interchange; deep lane, no hardware. A headless native
tracer first: import/inspect and normalized export through shared application
ports and read-only MCP/CLI. UI file selection and native export save are a
named immediate follow-up (TRACE-BLF-UI); machine access ships in this slice.

Reuse core validated CAN frames and application imported-evidence types, extend
source references to distinguish text lines from binary header ranges and
container/object offsets. Preserve existing ASC JSON/UI shape. Binary input is
bounded bytes (base64 only at JSON boundary), hashed before interpretation. No
active workspace/session access, filesystem writes or arbitrary embedded code.

Initial profile: 144-byte LOGG header, one LOBJ log container, uncompressed or
zlib method2, object header v1, CAN_MESSAGE1 and CAN_FD_MESSAGE100 only. 32768
input bytes, 8192 decompressed bytes, 64 frames. Reject unsupported objects,
multiple containers, unknown header/flag semantics, truncation, invalid offsets,
length/count/declared-size disagreements, nonzero reserved or unused payload
padding and trailing garbage. Validate exact object boundaries; no scanning for
magic to recover past damage. Check zlib completion/checksum, exact compressed
input consumption and bounded output before accepting any report.

Support both header time units (10 microseconds or nanoseconds) with checked
integer conversion, stable equal-time order and backwards-time refusal. Exact
CAN identifier format, remote/data, legal Classic/FD lengths/DLC, BRS/ESI,
channel and source direction preserved. FD remote refuses. Zero-byte FD stays
data. Object-header variants and CAN_MESSAGE2/FD64-object101 are follow-ups.

Native writer produces one uncompressed container and nanosecond timestamps.
Original absolute-origin SYSTEMTIME, producer identity and measured frame
metadata are listed as export losses; no automatic date conversion or fictitious
wall-clock provenance. Generated header origin is unspecified and FD timing
zeroes are placeholders. Export requires explicit loss acceptance and preserves
the original. Read-only means returns bytes; no output file is silently created.

Acceptance: owned mixed fixture produced by python-can4.6.1 in compressed and
uncompressed variants; native writer reopened independently, exact semantic
frame tuples including zero-byte FD. Red-first tests for corrupt compression,
claimed/actual counts and sizes, every truncated prefix, unsupported object,
contradictory frame identity/flags, clock overflow and decompression limit.
Actual MCP bridge parity, strict base64/schema and revoked access; native ASC
fixture regression after source-reference refactor; full core and affected
native checks. Known external reader behavior is never copied blindly. Real
CANoe-version acceptance, large files and physical fidelity remain unproven.

Named review risk: malicious compressed input causing unbounded allocation or
silently accepted partial evidence; return P1/P2 or pass and stop. Review the
plan once before implementation; close only material findings.

Review closure: reject base64 longer than43692 ASCII bytes before decoding, then
reject decoded input above32768 bytes (the final group can produce one excess
byte). CLI stdin uses a bounded read of limit+1. Exercise these boundaries through
the real bridge and CLI. Existing stdio already uses `take(MAX_MESSAGE_BYTES+1)`
before reading a line and refuses an oversized request; review retracted its
suggested stdio repair after checking the surrounding code. Preserve that bound.

## Evidence matrix

| Claim / boundary | Evidence / nearest refusal | Still unproven |
| --- | --- | --- |
| Independent bytes → native parser | Both pinned fixtures, every truncated prefix, forged lengths/counts, flags and clock overflow | General BLF and real CANoe versions |
| Compressed container → complete original objects | Fixed output buffer, StreamEnd/exact consumption; missing checksum with repaired outer size, trailing data and oversized output | Large-file throughput |
| Native writer → independent consumer | Six complete tuples including zero-byte FD compared by python-can4.6.1 | Measured metadata fidelity after explicit loss acceptance |
| Shared service → MCP/CLI | Actual read-only bridge parity/refusal/revocation and max64 FD64; compiled CLI bounded stdin | UI file selection/save, pending TRACE-BLF-UI |
| Common provenance → existing ASC/native | Unchanged ASC JSON producer fixture and component checks after typed source-reference extension | Native visual walkthrough |

AI/API impact: covered for bounded offline import/inspect/export. Binary fields
are base64 only at the JSON boundary; source and compressed-output bounds apply
before untrusted-size allocation. UI is explicitly deferred to TRACE-BLF-UI.
No physical activity or external publication. Review passed after adding encoded
input bounds; a suspected stdio allocation issue was retracted because the
existing request reader already bounds input before reading a line.

## Final verification

Full `cargo xtask check` passes against base `b04fae7`, including formatting,
strict core lint, workspace tests and 371 Markdown files. Focused ASC/BLF and
full automation tests pass; actual read-only bridge handles all64 FD64 frames.
Native ASC and LOCAL-001 producer fixtures plus both frontend component tests
pass. The compiled CLI refuses oversized raw stdin without emitting a report.
The independent pinned BLF reader preserves all six exported frame tuples.
Plan review passed after the encoded-input bound was made explicit. No native
BLF UI, file save, real CANoe or physical acceptance is claimed in this slice.
Logs remain local under `/tmp/blf-*`; fixtures are owned synthetic bytes.
