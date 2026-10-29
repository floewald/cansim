# Optional gateway first-fault diagnostics v1

This Rust-experiment extension uses the [v2 envelope](gateway-packet-v2.md).
It reports historical diagnostics, never canonical CAN facts, readiness,
permission, recovery, actuator state or a reset cause. Default C firmware and
default native/MCP paths do not implement/query it. Explicitly selected Rust
R4/R5 native failure paths are described below. Unknown old peers must not
be treated as healthy when a report is absent. DiscoveryReport is unchanged.

## Strict bounded grammar

The nonzero request ID correlates one explicit query and report. Types are
FaultQuery0x30 and FaultReport0x31. All numbers are little-endian. Query payload
is exactly one byte1. Report payload is at most80bytes (within114):

| Ordered field | Encoding |
| --- | --- |
| Schema | u8, exactly1 |
| Boot, configuration, capture epoch | Three opaque u64; epoch is at query time |
| First fault present | u8 flag0/1;0 ends the report, not proof of health |
| Reason, if present | u8:1 CAN alert,2 SDK,3 invalid frame,4 runtime,5 clock |
| Stage | u8:10 UART read,20 alert read,30 CAN receive,40 UART write,70 dispatch,80 clock |
| Handler time | u8 flag0/1, then optional u64 device software µs |
| Error code | i32: raw SDK result for reason2; otherwise internal code |
| Triggering alerts | u8 flag0/1, then optional consumed HAL u32 bitmap |
| CAN status available | u8 flag0/1 |
| Available status | u8 state0..3, then eight u32 counters below |
| Unavailable status | Nonzero i32 SDK status-query result, or documented internal disposition |

Status states:0 stopped,1 running,2 bus-off,3 recovering. Counters, in order:
TX error counter, RX error counter, RX missed, RX FIFO overruns, bus errors,
arbitration lost, queued RX and queued/active TX. They are a separately
qualified **post-detection SDK sample**, not ISR/electrical-event counters.
Internal codes: -1100 Write,-1101 Capacity,-1102 Source,-1103 Clock,
-1104 Exhausted,-1201 invalid DLC,-1000 unavailable monotonic clock.
An alert fault normally uses Source/-1102; its exact consumed alert bitmap,
not that synthetic code, distinguishes the CAN trigger. A nonfatal controller
queue refusal is not a first fatal fault and does not latch this diagnostic.

For Rust guarded firmware built with the fault-latch change, status error
`-1402` means deliberately **not sampled**, not an SDK error. The failure path
avoids the optional CAN status call to preserve the original fault if the
driver is stuck. Older images can report an actual post-detection SDK sample;
use the image revision to distinguish behavior. This does not make a stuck UART
or clock queryable and does not establish why the original fault occurred.
The experimental CLI retains its existing `sdk_code` JSON field for compatibility
and adds `disposition: "not_sampled_or_sdk_error_check_image"` for this value.
The unchanged wire format cannot distinguish a foreign or older peer returning
the same SDK code: the image revision is necessary to interpret it. Older
native projections may show the raw code without that label.

For the pinned ESP-IDF5.5.5/HAL0.47.0, fatal-mask bits are BusError0x200,
ReceiveQueueFull0x800, ErrorPass0x1000, BusOffline0x2000,
ReceiveFifoOverflow0x4000 and PeripheralReset0x10000. Simultaneous Success0x2
and TransmitFailed0x400 is also a source fault. Other enabled bits can appear
in the same consumed snapshot; do not reduce a combined mask to one guessed
cause. PeripheralReset means CAN-controller/erratum recovery, not MCU reboot.

Time is sampled by the first-fault handler, not at the wire event. Missing time
and failed status queries stay unavailable rather than invented zero. A Clock
failure always suppresses handler time even if a later read succeeds. Unknown
schemas/tags/reasons/stages/states, zero IDs, malformed shapes, trailing bytes
and damaged envelopes are refused. No inferred conversion from v1 or C text.

## Single-owner and failure rules

The first runtime/platform fault wins for the lifetime of this boot instance;
later failures and queries cannot replace it. Record cause/context before the
continuing diagnostic loop can overwrite the live phase. No persistent/NVS
write, recovery task, automatic reset or watchdog change is added. Initialization
failure before a usable UART and the terminal clock-error park remain outside
this query path. The schema1 first-fault latch is RAM-only and is lost on reset;
the separately enabled R5 RTC progress record below has different limitations.

The guarded owner handles healthy queries through its existing bounded outbox.
They cannot Start, Arm, change epoch/grants or enqueue CAN. After a non-write
source/reducer fault, only the one-slot passive lane serves Discover or
FaultQuery; original pending/Accepted/Unknown evidence stays frozen and live
controller identity remains retained. Read-only reporting never clears the
original fault. Repeated requests cannot replace an occupied diagnostic slot.
Uncertain ordinary or diagnostic writes permanently close output, even if the
first retained fault is non-write. That independent fence cannot be reopened by
calling source_failed again. Existing CAN failure guards are not relaxed.

The explicit host collector retains at most8192 input bytes and one correlated
typed reply. Wrong IDs, conflicting reports or malformed envelopes latch its
failure; a later good reply cannot erase it. Original I/O remains separate.
The CLI sends exactly one query and never retries a partial/error write. Its
2-second/256-read loop assumes the selected50ms serial read timeout; it does
not prove bounds on OS open/write/flush. Raw export occurs after port release.
Create-new local outputs preserve prior evidence. Failed/missing replies are
errors, not readiness, recovery or absence of the underlying problem.

## Automation and evidence

### Experimental same-open receive harness

The explicit `same-open-diagnostics` example composes the actual application
receive owner with a capture-only port. Its opt-in `single_attempt()` policy
keeps the current reply deadlines but suppresses identical discovery/Start
retries; default owners retain their existing behavior. The consuming
`close_with_diagnostics` seam first freezes the original receipt, then runs a
caller-bounded inspection against the same owned port, before transport drop
and reservation release. It never resumes that consumed session or modifies
its receipt. Ordinary close/background/Drop/panic paths do not invoke it.

After discovery/Start/intake/Stop failure, that harness requests one historical
report. No new CAN control, reset, re-open or cleanup Stop follows failure.
Uncertain writes or unusable reads inhibit the query. A partial old frame is
discarded through its delimiter only in the diagnostic parser; original bytes
remain in the raw attachment. Wrong IDs, conflicting/malformed reports,
different known boot identity, byte/read/time bounds or silence produce
unavailable diagnostics, never recovery. A healthy stopped run sends no query.
Diagnostic success cannot change original failure or the nonzero exit status.

The harness saves a separate unchanged owner archive, full bounded serial
attachment and versioned `observation.json` after source release. `source_ok`
describes capture; overall `ok` additionally requires successful raw/archive
exports. Failed source receipts can be structurally finalized archives without
becoming healthy. The standalone `fault-diagnostics --decode` reader can decode
a clean original prefix, but is not a general damaged-capture resynchronizer;
the same-open parser's tail disposition is separate from the untouched raw log.
No hardware result, confirmed reproducer or MCP integration is implied.

### Explicit native startup attachment

Launch the experimental desktop with `CANSIM_RUST_FIRST_FAULT=1` only when the
Rust R4 image is explicitly selected. Unset/0 disables the extension; other
values are refused before opening. Normal bounded serial diagnostics must be
enabled. This launch configuration is not permission to Connect or transmit.
It does not infer capability from USB identity or change discovery/Start retries.

Discovery/Start startup failure invokes the optional adapter inspection,
through both retained native port wrappers, with the original lease still held.
At most one query uses the same 2s/256-read/8192-byte limits and uncertainty,
correlation, framing and known-boot fences. The explicit non-panic background
source-failure boundary also inspects the same owned port before release.
Healthy Stop, ordinary close, worker-publish errors, Drop and panic cleanup send
no query. A read or write already known unusable inhibits the query. Silence
alone does not necessarily transition the source to Failed, and no reply is
possible after a device/output failure has made the UART unusable.

### R5 reset and progress extension

`CANSIM_RUST_FIRST_FAULT=2` explicitly requests schema2 from the separately
built `physical-guarded` R5 image with `--breadcrumbs`; `1` remains the exact
R4 schema1 request. Older peers are not upgraded or inferred from USB identity.
The request payload is byte2. The report keeps all schema1 fields in order,
replaces the first byte by2 and appends exactly32 bytes:

| Field | Encoding |
| --- | --- |
| Current boot reset reason | u8, pinned ESP-IDF enum0..15 |
| Retention disposition | u8:0 excluded,1 missing,2 invalid,3 valid |
| Previous stage and phase | u8 stage, u8 phase:1 entered,2 completed,3 failed |
| Previous sequence | u32, nonzero |
| Previous boot identity, software time | u64 each; time `u64::MAX` means unavailable |
| Previous error code, consumed alerts | i32 and u32 |

Absent previous data uses 30 zero bytes. Valid is refused for an excluded
reset reason, invalid stage/phase, zero sequence, invalid clock or nonzero
error/alerts outside a Failed entry. Unknown tags, noncanonical absence, wrong
schema/ID/known boot and trailing bytes are rejected. Maximum report is112
bytes within the114-byte envelope payload. The current boot's reset reason is
not a cause assigned to the previous record. A previous record identifies the
last **committed instrumented boot**, which might not be the immediate previous
boot if a reset happened before instrumentation started.

An opt-in two-slot100-byte RTC no-init journal records task progress and freezes
the first handled failure. Commit-last plus CRC32C detects interrupted/corrupt
entries; a single boot gate invalidates both old slots before publication of a
new boot. When the current reset is power-on, brownout, unknown or otherwise
excluded, no retained data is marked Valid. The reason classifies only the
current reset: an intervening uninstrumented cold/brownout reset cannot be ruled
out if a boot reset before its first invalidation store. Valid means the gate,
checksum and fields validate, not proven electrical provenance or absence of
an intervening reset. RTC is not NVS or proof of power-loss retention; CRC
is not proof of electrical integrity. Sequence exhaustion freezes recording.
This adds no automatic reset, CAN control, watchdog change or per-loop flash
write. The R5 diagnostic GPIO32 marks deliberate failure, and GPIO33 is high
around selected SDK calls. Marker initialization/write errors are debugger-
visible; pin availability and levels require independent bench verification.
Measured overhead, actual RTC retention and pin wiring remain pending HIL.

If no fault is reported during startup, a separate explicitly approved
`fault-diagnostics --query ... --restart` can read the previous-boot snapshot;
opening a serial port may affect the target and is not an implicit recovery.
`--decode ... --restart` is offline. Neither operation changes authority.

The source stays Failed regardless of query success. After transport drop and
lease release, the native diagnostics owner writes private create-new
`first-fault.json` (`cansim-native-first-fault-v1`) alongside the original serial
and connection attachments. A passive `serialDiagnostics.firstFault` DTO exposes
request ID, status/report/error, independent export status/error and historical
provenance. UI polling only reads this result. Identities and times are decimal
strings; no report, failed query and failed export are distinct. The bounded
raw prefix may already have expired before the query; a typed report does not
claim its bytes exist in that prefix. A sanitized support summary includes only
diagnostic/export statuses, not the private report payload.

See the [Rust usage guide](../../hil/firmware/rust-gateway/README.md#native-startup-diagnostics-opt-in)
for launch instructions. Producer/consumer and UI regression tests are offline
evidence. One [healthy native run](../plans/rust-gateway-experiment.md#r4c-healthy-native-path-acceptance-2026-10-28)
additionally verifies no query,post-close export/rendering and saved source
reopen. Fault-reply rendering,on-device fault retrieval,reproducer and root-cause
fix remain unproven. Physical MCP access remains unsupported.

The pure codec and collector expose the same typed data without GUI automation.
The CLI saves request ID/outcome, original serial diagnostics and versioned JSON.
u64 identity/time values are decimal strings, preserving browser/AI precision;
missing values are null. No new physical MCP capability/authority is introduced.
No decoder or report query resets, flashes or sends a motor command. Opening
the USB port is still a physical action that can affect reset lines and requires
fresh ownership/topology/servo-power confirmation. Offline checks and the
[experiment plan](../plans/rust-gateway-experiment.md)
do not establish the actual historical trigger, on-device retrieval or a fix.
