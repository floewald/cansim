# ARXML CAN definition → virtual trace

Status note: the later [virtual FD tracer](virtual-fd-arxml-trace.md) extends
the historical Classic-only profile with one explicitly declared 16-byte form.

Status note: the later [linear conversion slice](arxml-matrix-scaling.md)
extends this historical profile with bounded exact scaling and optional units.

Status note: the later [named-value extension](servo-matrix-named-values.md)
adds one bounded `TEXTTABLE` subset. The first-profile description below
records the original scope and evidence, not the newer extension.

## Outcome and boundaries

Base: synchronized `main` `3d00602`, branch `codex/arxml-virtual-trace`.
The user selected ARXML → executable multi-ECU CAN → virtual LIN → editors,
with SPI/debugger later according to a concrete use case. This first outcome
lets a person load a small ARXML CAN definition and inspect named signals on
the existing virtual servo run, while an AI client obtains the same result
through the shared application owner. The definition is passive input: it
does not configure the ECU, start a run, select hardware, mutate raw facts,
save a project or grant control. HIL and the parked gateway worktree are out of
scope.

## Proposed first profile

Use a Cansim-owned, self-contained AUTOSAR 4 system-description example with a
single CAN physical channel and standard Classic data frames for the existing
`motor-target-v1` command/status bytes. Resolve full absolute package references
and expected `DEST` kinds from frame triggerings through CAN frame, I-PDU and
I-SIGNAL mappings to signal definitions. Accept only explicitly represented,
bounded unsigned little-endian signals and supported identity conversion;
check message length, signal bounds, overlaps, duplicate names/IDs, references
and channel identity. Emit precise unsupported-content errors rather than
silently assuming byte order, encoding, scale, offsets or PDU behavior. Specify
the exact accepted XML structure, defaults, limits and rejections alongside the
owned fixture before claiming the profile; another AUTOSAR version, FD/extended,
multiplexing, cross-file references and LIN are not implied. This is neither
general ARXML compatibility nor schema validation unless independently proved.

Raw data is still authoritative. Each derived signal identifies its definition
digest, CAN channel, session/run, raw sequence and virtual timestamp. Standard
and extended IDs, frame form and exact payload length are distinct. A wrong
form/length is a visible rejection; unrelated frame identities remain raw.
Import and UI projection do not alter fixture behavior or recording data.

The imported physical-channel name/path is a **definition selection**, not an
observed hardware or bus identity. This first virtual-motor profile binds its
single selected channel to the fixed virtual bus explicitly and labels that
interpretation. Multiple channels require explicit binding/selection in a later
slice; never merge identical CAN IDs across channels implicitly.

The selected transient definition and its digest belong to the shared desktop
application owner, so the UI and attached MCP can discover and inspect the same
selection. Loading, replacing or clearing it is an explicit guarded state
change, separate from engine control and recording, with a definition revision
and session identity; stale/concurrent requests refuse rather than overwrite a
new selection. An attached client needs an explicit virtual-control grant for
that mutation; read-only clients can inspect/decode the current selection.
The source stays in memory and is not silently persisted. A new/replaced run
invalidates the old binding or requires explicit rebind; a selection cannot
silently follow another run. Parsing occurs before the guarded install, and
the session/definition preconditions are checked again at install time.
Standalone MCP remains a separate owner. Definitions are not sent to an AI
client unless it explicitly requests them; client/model-provider privacy still
applies to shared metadata and decoded results.

Each output identifies `instance_id`, session token, settled run revision,
definition digest/revision, source virtual time and raw-window omissions. If a
storage job is pending, either refuse or explicitly label the last-settled
snapshot; never claim in-flight state as completed. UI responses are discarded
or labelled historical after run or definition replacement or revision
advancement, never attributed to the current source. Tests must cover these
transitions and actual attached MCP/desktop parity.

## Acceptance and evidence

| Boundary | Requirement and near miss | Evidence |
| --- | --- | --- |
| ARXML → typed definitions | Real referenced nodes resolve within one bounded document; wrong `DEST`, missing/ambiguous references, namespace, unsafe XML and unsupported semantic constructs fail, not default. No external entity/network/file access. | Red-first parser tests, including bounds, near misses and independent oracle against pinned `cantools` in a Python virtual environment. Document any oracle/XSD gap. |
| Definition → observations | Decode actual bounded motor virtual observations, preserving sequence/time, complete CAN identity and raw bytes; invalid form/length never produces signal values. | Pure near-miss tests and real engine → application composition for the 600 target / 10 position example. |
| Application → desktop/MCP | Read one shared owner's settled snapshot and derive from exactly that snapshot via one application service. The desktop shows source/limits and linked values; read-only MCP has discoverable bounded inputs/results and equivalent references. Empty, stale, invalid and revoked paths cannot fabricate success or mutate a run. | Native DTO/frontend contract and actual shared-MCP composition tests, then a virtual native walkthrough where available. |

Parsing/output are bounded by source bytes, XML nesting and node counts,
reference traversals, messages, signals and existing raw-window limits. Reject
DTDs, declared/external entities and unsupported encodings while permitting
ordinary XML character escapes. Bound the product of rows × signals, not only
each dimension, and describe any omissions. Encode numeric values losslessly
for JavaScript/AI. A byte-crossing signal and a supported nonzero PDU offset
must be independently checked; byte-aligned fixture agreement is insufficient.
The input bound and JSON escaping/envelope must fit the existing 65536-byte MCP
message or fail clearly at the appropriate boundary. No unbounded input,
implicit file access from MCP, or automatic retry. Before implementation, list
the exact namespace, fields/defaults and benign versus forbidden elements in
the selected profile, including type/byte order, PDU placement and conversion;
add no generic protocol/plugin registry.

AI/API impact: **covered** for explicit bounded inline ARXML selection and
same-owner bounded virtual observations; no API-selected paths or arbitrary
filesystem tools.
Imported artifact persistence, generic trace recording decode, richer schema
authoring, general FD/ARXML semantics and all physical operations are named
follow-ups, not implicit promises. The desktop and API use the same application
decoder. A pinned source digest distinguishes definitions, not trust or schema
validity.

This is a deep-lane decoding change. Use TDD at the pure definition boundary,
actual producer/consumer composition, one independent review of identity,
reference resolution and unsupported-semantics handling, followed by the core
gate and affected desktop/frontend gates. Commit related verified checkpoints
on this one branch; do not integrate an incomplete tracer or issue receipt-only
PRs. Record limitations and next exact action in current-work on interruption.

## First profile and independent fixture check

The owned [virtual-servo ARXML](../../examples/arxml/virtual-servo.arxml)
uses the AUTOSAR 4 namespace `http://autosar.org/schema/r4.0`, and its declared
schema location names `AUTOSAR_00046.xsd`. This combination identifies the
example, not proven XSD conformance. The importer must not fetch the XSD. A
different declared schema filename, another namespace, multiple channels,
unknown semantic elements/attributes or non-UTF-8 input is refused for this
profile, rather than claiming compatibility based on a shared namespace.

The accepted tree contains `AR-PACKAGES`/`AR-PACKAGE` and named `ELEMENTS`;
one `CAN-CLUSTER`/conditional/`CAN-PHYSICAL-CHANNEL` with
`CAN-FRAME-TRIGGERING` entries; named `CAN-FRAME`, `I-SIGNAL-I-PDU`,
`I-SIGNAL`, `SYSTEM-SIGNAL` and `SW-BASE-TYPE` elements. Every reference is an
absolute in-document path with the expected explicit `DEST`; no `BASE` or
cross-file resolution. Frame triggerings provide `STANDARD` and decimal 11-bit
identifier. In this profile the absence of CAN-FD behavior means Classic data;
any FD/extended/remote or unknown behavior is refused. Frame and PDU lengths
are explicit bytes, with one PDU mapping per frame. Both PDU and signal mapping
must explicitly declare `MOST-SIGNIFICANT-BYTE-LAST` and an explicit nonnegative
bit start. PDU start is byte-aligned. Each signal has explicit length 1..16,
an unsigned `FIXED_LENGTH` base type with `BASE-TYPE-ENCODING=NONE` and enough
bits, and a resolvable system-signal reference. This first profile accepts no
physical conversion, unit, `COMPU-METHOD`, multiplexing, invalid value,
update-bit or other semantics; output values are raw unsigned integers, not
engineering units. Duplicate named paths, IDs, signals, mappings, overlapping
fields, invalid lengths and dangling/wrong-kind references refuse the import.
Unreferenced frame, PDU, signal, system-signal or base-type objects are also
refused: this bounded first profile does not silently accept unchecked unused
definitions.
Accept only XML declaration, namespace and the documented schema-location
metadata plus `DEST` on references; no other attributes are silently treated
as harmless. Ordinary XML escapes work; DTDs and declared entities do not.

Initial resource bounds: 32768 UTF-8 source bytes, depth 48, 2048 XML elements,
16 messages and 16 signals total, and the existing 64 retained observations.
At most 1024 derived signal samples can result; values and raw sequence/time
serialize as decimal strings. The MCP protocol's existing 65536-byte envelope
also applies after JSON escaping, so a source under the byte limit can still be
too large for a particular encoded request; document that separately.

Reference check: `cantools==45.1.2` installed in an isolated Python virtual
environment reads the owned example's command, status and offset-probe
messages. For status bytes `0a 00 58 02 03 00 64 00`, it reports position 10,
target 600, flags 3, counter 0 and movement rate 100 ticks/s. Its output for the nonzero
PDU-offset frame `00 a0 15` reports 256 because this reference path did not
apply the PDU's offset; this is a **disagreement**, not a passing oracle. For
the payload bytes `a0 15` positioned after the first frame byte, the explicit
little-endian bit calculation and cantools on those PDU bytes both give 173
for start bit 5/length 9. The [AUTOSAR 4.4.0 system template](https://www.autosar.org/fileadmin/standards/R18-10_R4.4.0_R1.5.0/CP/AUTOSAR_TPS_SystemTemplate.pdf)
defines the PDU start relative to the frame and its packing order; use that
independent semantic check and retain this disagreement in tests/docs. This
does not prove XSD conformance or compatibility with a colleague's K-matrix.
An independent review caught an incorrect initial label for the fixture's rate
byte and a probe ID collision with the real heartbeat; the fixture now uses an
8-bit movement-rate value and unused ID `0x103`. Validate the PDU inside the
frame and each signal inside the PDU independently. The cited template is
semantic evidence, not XSD validation of this fixture.

## Implementation evidence and current status

The owned fixture decodes the actual virtual status `0a 00 58 02 03 00 64 00`
to position 10 and target 600, linked to its original sequence and timestamp.
Red-first definition and application tests cover reference errors, unsupported
semantics, bounds, invalid input and stale run/selection revisions. A real local
bridge and a real MCP stdio subprocess exercise selection and decoding; an
attached read-only client can inspect, while virtual-control permission is
required to select. A blocked worker test checks Busy refusal; a revoked bridge
cannot access the owner. For a large response the MCP projection sends names
once in a per-response `signal_names` array and gives each sample a zero-based
index. A real bridge test and a conservative synthetic all-decoded 64-row
envelope check exercise the maximum-length signal and message names. This is a
bounded encoding check, not proof of arbitrary future transport capacity.

The independent integration reviewer identified desktop refresh recovery,
missing observation provenance and coverage gaps. The recovery control,
original capture/provenance/transmit link, and regression tests were added;
the reviewer rechecked those changes and the bounded response representation.
On macOS, the isolated debug app selected the bundled ARXML, ran the virtual
servo to target 600 and position 10 at 100 ms, displayed both raw and decoded
rows, and highlighted raw frame #8 when its interpretation was selected. The
virtual run was stopped and its test recording saved. This does not validate
physical hardware, the K-matrix, VoiceOver or another operating system. The
trace view currently requires scrolling and remains a candidate for UI polish.

Reference Node/npm `npm ci`, build and full frontend tests passed; after the
snapshot label was added, the build and focused virtual-workspace tests passed
again. Native Rust
tests passed 112 tests and strict clippy. The first core gate overlapped other
checks and timed out in existing background recording tests. A test-only clippy
style error was then corrected. A subsequent core gate passed those recording
tests but two existing shared-tool tests reported local bridge read errors on
attachment. Those six shared-tool tests passed when repeated with one test
thread and in 117 normal-thread focused runs. The 118th focused run failed
with a different client response timeout-setup error after 0.08 seconds; a
further 400 runs with temporary, sanitized OS-error diagnostics passed, so no
error kind or OS code was captured. The temporary diagnostics were removed.
Full one-thread and normal-thread core gates passed on repeat. The
failed runs are retained, not relabelled as passes. Read-only diagnosis located
the error on the server's request-read path, which collapses the OS error kind;
the brief failing test run makes a full 500 ms timeout unlikely for those two
attachment errors. Interrupted I/O is possible but unproved. The separate
client error occurred while setting the socket read timeout, before reading;
the underlying OS cause is unknown. A separate local loopback probe rejected
an exactly zero timeout with `InvalidInput` and accepted 1 ns, 1 µs and 5 s;
the observed fast test does not establish that its remaining timeout was zero.
The earlier
background-recording deadline failure is separate and has no established
connection to those errors. No HIL was accessed.

## Bridge investigation and bounded repair

After the user chose to investigate before integration, an isolated temporary
source copy added sanitized error and timing diagnostics. Four concurrently
running shared-tool suites reproduced server request-read `WouldBlock`, OS code
35, after 3–4 µs, with about 500 ms remaining and zero bytes received. A
separate loopback probe on this Mac confirmed that accepted sockets inherit the
nonblocking listener's mode. The installed Rust Darwin accept path does not
clear that mode. This explains the newly observed early read failures; the old
logs omitted error kinds, so it does not prove the exact cause of every prior
failure.

The repair explicitly sets the accepted stream to blocking mode before the
existing absolute read/write deadlines; setup failure refuses without admission.
A real-socket delayed-request regression failed before the repair and passed
after it, with explicit nonblocking setup for cross-platform coverage and a
revocation-before-request near miss. This test uses a short timing window; it
is not a proof of scheduler behavior under every load. The partial-request test
checks bounded refusal and unchanged ownership. An isolated experimental copy
with the same socket-mode change completed 2,000 concurrent suite iterations;
that is stress evidence, not a universal reliability guarantee.

The exact cause of the recorded client read-timeout setup failure remains
unproved because its underlying OS error was not retained. Both read
setup and read errors now report only bounded error kind, OS code, elapsed and
remaining time, and received-byte count, without request content or credential
values. A partial-request test checks that diagnostic content is not leaked.
This provides evidence if the client error recurs; it does not claim that error
is fixed. After the repair, the previously affected client attachment test also
passed 2,000 runs across eight concurrent workers; absence of recurrence does
not identify the historical OS error. No deadlines, permission rules or request
retries were relaxed.
AI/API impact: the same bridge and structured tool operations remain in use;
socket read failure text now contains diagnostic metadata, so clients should
not compare the full error text as a stable protocol value. The stdio and
attached-client tests cover the affected path; no other client host or OS is
claimed.
Independent transport review passed the mode change, lease/revocation tests,
bounded timeout and diagnostics privacy; it notes the scheduling limitation of
the delayed-request test and that other operating systems remain unproved. The
focused automation suite, 112 native tests, native strict clippy, and the
normal-thread core gate passed after the repair.

### Further investigation of the client symptom

The user asked to continue investigation. On this Mac, a synthetic loopback
probe exercised the old sequence: an empty nonblocking server read fails, the
server sends an error response, the complete synthetic request arrives, and
the server closes normally without consuming it. With no deliberate delay after
close, 191 of 500 client timeout-setup calls failed with macOS `EINVAL`; after
250 µs, 500 of 500 failed. A control that consumed the complete request before
closing had zero timeout-setup failures in 500 cases at either delay. An
independent reviewer ran the stable probe and observed the same direction
(116/500 immediate, 500/500 delayed, zero in both drained controls). Two
earlier probe runs stopped with an input-readiness harness error and are not
counted as successful trials. These synthetic cases contain no credentials.

This demonstrates a plausible chain from the repaired early server read to a
client timeout-setup error, and the regression now exercises framed server
response and client read for both valid and revoked requests. The historical
client error's OS code was not recorded, so the exact historical cause is not
proved. A request arriving after the genuine deadline or another OS failure can
still fail; the repair does not promise every client error is eliminated.
Separate loopback probes found no errors in 1.6 million valid timeout settings
and no interrupted calls in 500,000 settings under synthetic signal load; these
negative tests do not rule out other causes. Independent review passed the
strengthened response regression and the reproduced chain; the full core gate
passed again after the test change.
