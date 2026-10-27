# Optional gateway first-fault diagnostics v1

This Rust-experiment extension uses the [v2 envelope](gateway-packet-v2.md).
It reports historical diagnostics, never canonical CAN facts, readiness,
permission, recovery, actuator state or a reset cause. Default C firmware and
normal native/MCP paths do not implement/query it. Unknown old peers must not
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
| Unavailable status | Nonzero i32 SDK status-query result |

Status states:0 stopped,1 running,2 bus-off,3 recovering. Counters, in order:
TX error counter, RX error counter, RX missed, RX FIFO overruns, bus errors,
arbitration lost, queued RX and queued/active TX. They are a separately
qualified **post-detection SDK sample**, not ISR/electrical-event counters.
Internal codes: -1100 Write,-1101 Capacity,-1102 Source,-1103 Clock,
-1104 Exhausted,-1201 invalid DLC,-1000 unavailable monotonic clock.
An alert fault normally uses Source/-1102; its exact consumed alert bitmap,
not that synthetic code, distinguishes the CAN trigger. A nonfatal controller
queue refusal is not a first fatal fault and does not latch this diagnostic.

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
this query path. Power cycling/flashing loses the retained snapshot.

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
its receipt. No background/native path invokes it automatically.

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
No hardware result, confirmed reproducer or native/MCP integration is implied.

The pure codec and collector expose the same typed data without GUI automation.
The CLI saves request ID/outcome, original serial diagnostics and versioned JSON.
u64 identity/time values are decimal strings, preserving browser/AI precision;
missing values are null. No new physical MCP capability/authority is introduced.
No decoder or report query resets, flashes or sends a motor command. Opening
the USB port is still a physical action that can affect reset lines and requires
fresh ownership/topology/servo-power confirmation. Offline checks and the
[experiment plan](../plans/rust-gateway-experiment.md)
do not establish the actual historical trigger, on-device retrieval or a fix.
