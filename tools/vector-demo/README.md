# Cansim Vector / ARXML tracer

A portable **experimental command-line integration** for the VN1640A on
Windows. It inspects ARXML, previews one fully specified action, rehearses
through two virtual endpoints, and can explicitly monitor or submit one
reviewed message through Vector XL. It is not installed in the native Cansim
workbench's provider registry. No CAPL, generic rest-bus runtime or ECU firmware
is included. Python is used for this fixed integration, not to execute code
embedded in imported projects.

## Windows setup

Use **64-bit Python 3.11 or 3.12**, with the matching `py311` or `py312`
Windows bundle. Each includes pinned wheels and an installer for that Python
minor version; the two bundles' binary wheels are not interchangeable.
Vector's driver/XL runtime must be installed separately from Vector. No CANoe
runtime is required for this adapter. Do not copy a Mac app binary to Windows.

If using the prepared bundle, run `setup-windows.cmd` in its folder. With no
argument it uses the `py` launcher. If the launcher is absent, select your
existing interpreter explicitly in PowerShell:

```powershell
.\setup-windows.cmd "C:\Path\To\Python311\python.exe"
```

`python-version.txt` records the required minor version. Setup validates Windows,
CPython, version and 64-bit architecture **before** creating a local `.venv`.
It installs pinned dependencies only from bundled wheels, without PyPI or global
environment changes. An existing `.venv` is refused; use it explicitly or extract
a fresh bundle. A failed partial environment is retained, never silently reused.
Setup does not scan, connect or send. Then in PowerShell:

```powershell
.\.venv\Scripts\cansim-vector.exe example --output .\practice
.\.venv\Scripts\cansim-vector.exe preview --project .\practice\demo.json
.\.venv\Scripts\cansim-vector.exe rehearse --project .\practice\demo.json
```

From a source checkout instead (network needed to install dependencies):

```powershell
py -3.12 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements-lock.txt .
```

Run these source commands inside `tools/vector-demo`; substitute `py -3.11`
above when using Python 3.11. All commands below use the same
`.venv\Scripts\cansim-vector.exe`; `cansim-vector` is shorthand if the
venv is activated. macOS/Linux can run every offline command; hardware commands
refuse those platforms.

## Bring in your real ARXML

Keep the original Vector files unchanged. Use a self-contained, resolved CAN
system-extract ARXML: separate ECU extracts or unresolved multi-file databases
need preprocessing/compatibility work. This tracer accepts UTF-8 ARXML up to
32 MiB, 16384 messages and 131072 signals. Successful import is not complete
AUTOSAR semantic support.

Named reference paths must be unique, including `SDG-CAPTION` metadata. Different
SDG `GID` values do not disambiguate a repeated caption path in this importer.
Both reference-index layers reject it, even for identical captions. The
[synthetic regression and reference-rule rationale](cansim_vector/fixtures/README.md)
record this boundary. Validate names/references in the source tool and export a
separate resolved system extract; do not delete or rename referenced content to
force an import. No automatic deduplication or metadata-stripping is performed.

XML parsing, reference-index and vendor-parser failures return `state: failed`,
a stable `code`, `stage`, safe `error`
and `next_step` on stderr with exit status 1. Examples are
`arxml_repeated_metadata_path`, `arxml_ambiguous_path`, `arxml_invalid_xml` and
`arxml_parser_unsupported`. Source paths/names and vendor parser exceptions are
omitted from these diagnostics. Successful catalogues intentionally contain
private definitions and must stay local; `parser_warning_count` reports
suppressed vendor warnings without retaining their private text. An imported
catalogue is separate from per-message `tx_blockers` and ECU compatibility.

```powershell
cansim-vector inspect --arxml C:\Demo\network.arxml > C:\Demo\catalogue.json
cansim-vector draft --arxml C:\Demo\network.arxml --bus Powertrain --message TargetCommand --output C:\Demo\ecu-action.json
```

Replace `Powertrain` and `TargetCommand` with exact names from the catalogue.
Names are examples, not a mapping to your ECU. Use `<none>` (quoted) only if
the imported bus is null. The draft has null signal values and **cannot send**.
Edit this separate Cansim JSON file:

- `network.serial`: the exact hardware serial; `devices` lists driver-reported
  candidates on Windows without activating a channel. An endpoint is not an ECU.
- `network.channel`: **zero-based local channel** on that serial:0 means CAN1.
  Current hardware family is VN1640/VN1640A, channels0..3. Ambiguity is an error.
- `bitrate`, `fd`, `data_bitrate`: match the known-good CANoe setup. Draft
  500000/2000000 values are editable suggestions, not discovered settings.
  FD uses the pinned backend's default sample-point segments; arbitrary timing
  configuration and hardware FD acceptance remain open.
- `action.signals`: explicitly supply **every** signal as an engineering value
  or an exact named choice. There are no inferred command defaults. The preview
  shows the quantized encoded values and actual frame bytes. Unused bits are zero.
- `action.brs`: explicit FD bitrate-switch choice; Classic CAN must be false.
- `action.reviewed_single_frame`: change to true only after comparing the frame
  with the working CANoe case and confirming values, unused/reserved bits and
  the ECU's single-frame behavior. This is a declaration, not a grant to send.

The SHA256 binds the original ARXML bytes. After any ARXML change, inspect it
and regenerate/review the draft; never silently update the hash to bypass review.
A changed action, database, serial, channel, bitrate or frame invalidates the
preview token. Signal IDs never infer ownership by an ECU.

```powershell
cansim-vector preview --project C:\Demo\ecu-action.json
cansim-vector rehearse --project C:\Demo\ecu-action.json
```

Rehearsal proves encoding and logical delivery to another in-process endpoint.
It does not simulate the target ECU, periodic rest-bus traffic, wire arbitration,
CAN controller behavior or physical effects. The bundled `demo.arxml` is an
unchanged copy of Cansim's `examples/arxml/virtual-servo.arxml`; the FD fixture is
an unchanged copy of `examples/arxml/virtual-fd-probe.arxml`. They are software
fixtures, not instructions to connect the existing powered servo bench through
Vector or a replacement for that bench's guarded ESP policy.

## Later, on an isolated ECU bench

First check the installation without activating a channel:

```powershell
cansim-vector doctor
cansim-vector devices
```

`doctor` omits serials, device labels and local paths. It reports `runtime`,
`discovery`, `supported_family`, and `supported_can_channels` independently.
`physical_readiness: not_checked` means wiring, target, channel ownership,
bitrate and ECU state have not been validated. `devices` includes identities
for explicit local selection; keep that output private. Both commands call only
XL driver open/configuration/close, never open a port, activate CAN or send.

Missing/unloadable runtime returns `vector_runtime_unavailable`; configuration
or cleanup failure returns `vector_discovery_failed`; both exit 1 with safe
remediation text. Successful zero-channel discovery returns `no_channels`
(and `devices: []` for `devices`) with exit 0. A supported family being absent
is a discovery result, not proof that hardware is defective. These results grant
no transmit authority. Driver repair remains a local approved IT/vendor action.

Windows/DLL, VN1640A wiring/transceiver/timing, your ARXML and ECU behavior are
**not yet physically verified**. Identify the exact target/channel, termination,
ground, actuator power/cutoff and connection owner before physical access.
Stop the other CANoe measurement first: this tracer requires channel-init
ownership and refuses to inherit another application's setup.

A bounded receive capture requires no valid transmit signal values:

```powershell
cansim-vector monitor --project C:\Demo\ecu-action.json --seconds 5 --output C:\Demo\capture-001.json
```

It requests listen-only mode, performs no application transmission and closes
after the duration or4096 observations. Hardware silent behavior needs Windows
verification. Raw bytes/flags/clocks, decoded interpretations and latest-value
rows remain separate. Repeated identities replace the latest row; original
observations retain references. Errors retain a labelled historical prefix.
This is a post-close bounded snapshot, not native recording, a high-rate recorder
or proof of lossless capture. Driver timestamps are host-epoch-mapped values;
clock synchronization across devices is not claimed.

To send **one** reviewed action, first inspect the current preview. Supply its
`review_token` explicitly, with a new audit filename:

```powershell
cansim-vector send --project C:\Demo\ecu-action.json --arm REVIEW_TOKEN_FROM_PREVIEW --confirm-bench --audit C:\Demo\audit-001.jsonl
```

`--confirm-bench` declares the current isolated target, correct wiring, exclusive
ownership and an independent actuator cutoff. It is not stored in the project.
The application persists intent before one driver submission and collects up
to one second/4096 subsequent observations before closing. Admission expires
if open/preflight/audit takes15 seconds. No cyclic sending, re-arm, reset or
automatic retry occurs. A failed/uncertain attempt must be investigated, not
repeated until it passes. The CAN controller may itself retransmit according to
CAN protocol; one API call is not proof of one physical wire attempt.

`driver_accepted` means the XL API accepted one message into its queue. It does
**not** prove controller completion, ECU acceptance or actuator movement. A
receive observation or TX echo is reported with its source/direction; it is not
automatically attributed to a target ECU. Close/Disarm does not prove outputs
stopped or cancel already admitted work. The compact create-new JSONL audit is
separate from optional trace data; it is not Cansim's native recording format.
Missing terminal/close evidence means incomplete/uncertain history. Do not edit
or reuse audit filenames. Driver calls can block; there is no hard wall-clock
shutdown guarantee.

## Supported boundary

The selected message must be ordinary static CAN data with one I-SIGNAL-I-PDU,
zero PDU-to-frame offset and least-significant-byte-last frame mapping. Individual
signal endianness, signed values and supported physical conversions are encoded
by cantools. Classic/FD, standard/extended identity and exact payload length are
preserved. Each selected, uniquely named CAN cluster must have one physical
channel. Other networks may be present in the file; this run owns only one.

Containers, multiplexing, E2E, SecOC, NM messages, update bits, variation points,
transformations, unresolved references and ambiguous identity/mappings are
refused. Conversion support is conservative: identity, one positive linear
scale, or named-value tables; piecewise/mixed/unsupported categories are refused.
Unsupported messages remain inspectable/raw-only where parsing succeeds. This
is deliberately narrower than cantools' file-reading coverage. A new database
needs comparison with known-good CANoe bytes, not just an encode/decode roundtrip.

ARXML periods are displayed metadata. They do not start rest-bus traffic.
If your ECU requires startup sequences, periodic traffic, checksums/counters,
NM or diagnostics, provide the relevant known-good behavior for a next slice;
this tracer cannot yet operate that complete case. The native UI, panel bindings,
shared desktop session, MCP physical tools and generic simulation are follow-ups.
The same CLI/application services return structured JSON for scripts/AI, with
no screen scraping and no additional physical authority.

## Verification

From this package folder, with dependencies installed:

```text
python -m unittest discover -s tests
```

Only virtual endpoints, real importer output and mocked vendor I/O are exercised.
No test opens hardware. Tests cover identity/offset/conversion near misses,
missing values, stale review, audit/open/send faults, controller events, queue
exhaustion and latest-value provenance. Native rendering and Windows/HIL are
separate acceptance, not implied by this suite.

To prepare an offline Windows bundle from a source checkout, with pip available:

```text
python build_bundle.py --python-version 3.11 --output ../../target/cansim-vector-windows-py311
```

Use `3.12` and an output ending in `py312` for the other supported bundle.
The output directory must be new. Building downloads Windows x64 wheels; it
does not run them or verify the Vector driver.
