# Wire3 finite receive owner and archive

The application `RxSessionV3Owner` composes the [wire3 admission rules](gateway-capture-admission-v3.md)
with a supplied byte port and monotonic host clock. `SessionV3RxSerial` implements
that inward port with strict capture-only output. The [slice plan](../plans/c5-fd-recorded-receive.md)
records acceptance and the pending product/firmware integration.

## Lifecycle and ownership

`RxSessionV3Config::new` validates a caller-supplied fresh nonzero nonce, exact
Classic/FD profile, settling interval (0..5 seconds), reply interval (positive,
at most 10 seconds), 4..8192 records and 259..262144 original I/O bytes. The
nonce is correlation, not authentication; the eventual host factory must
provide freshness. This component neither discovers endpoints nor opens them
on a passive query.

`open` claims the shared application's exclusive fallback reservation before
calling its explicit source factory. It retains the lease on failure until
close/drop; the source is dropped before releasing the lease. An opener error
returns no owner and releases the reservation. Separate registries and processes
are not OS-wide exclusion.

`poll` performs at most one read of at most 256 bytes. Settling retains startup
bytes without output; expiration sends one Discover. Only an eligible exact
profile/Idle-or-Stopped Report can cause Start. Active takeover, Failed state,
transitioning state, exhausted epoch and contradictory reports are refused.
Ready must match the selected discovery configuration as well as admission's
proposal/profile requirements. Report/Ready do not certify the installed image.

Discover, Start and Stop have distinct request IDs within the attempt. There
is one write each, no retry or protocol fallback. Write intent is retained
before I/O; local acceptance is not peer receipt. Clock regression or completion
at/after the reply deadline prevents readiness. The deadline starts before
writing, so a slow successful write can still time out. These checks cannot
preempt a hung OS open/read/write/flush call; adapters must bound I/O. The serial
opener sets a 50 ms read timeout and 115200 baud; actual EOF differs from idle.

All packets from one read are classified before dispatching another request.
A partial reply begun before Discover/Start stays unadmitted through its
terminator. Stop fences pre-existing Stop replies but continues draining
already-current frame evidence. Prefix handling never discards the following
complete packet. Malformed current ingress latches failure. Later bytes in
that consumed read stay historical and cannot restore readiness.

`request_stop` is explicit and permitted only from healthy Capturing. Failure
never dispatches automatic Stop/Disarm or recovery. Stop completion, resource
closure and file finalization are separate facts. `close`/Drop sends nothing.
A receipt retaining Capturing/Stopping/Failed never becomes a clean Stop.

## Bounded evidence

Before a read, reserve a raw-read slot and worst-case one decoder-result slot
per requested byte. The requested read shrinks to remaining record/raw-byte
capacity. Before a write, reserve its exact original-byte budget and record.
Exhaustion faults before that I/O, without eviction or silent omissions.
This is finite capture, not a continuous product worker.

The raw-byte budget counts original reads/writes. Decoded payloads are separately
bounded by 242 bytes per packet and the record cap; diagnostic strings are at
most 256 UTF-8 bytes. Every consumed read is retained before checking its
completion clock/deadline. Late bytes are preserved without current admission.
Raw bytes, decoder results, admitted facts and first fault remain distinct.
The receipt includes the selected full profile and actual terminal state.
No canonical journal, UI projection, fresh-value or physical loss claim follows
from those diagnostic records.

## Private post-close archive

Application `save_rx_session_v3_archive` / `open_rx_session_v3_archive` delegate
to the local adapter. The separate `CSRXV301` format stores host source labels,
ordered original records, decoded classifications and the exact terminal
receipt, including a failed attempt. Payloads are validated by the actual wire3
codecs; a stored classification cannot substitute different derived FD bytes.

The file is bounded to 4 MiB, 8192 records and 1024 bytes per entry body. Header
and indexed entries carry a chained CRC; exactly one terminal receipt must be
last. Existing paths are refused. Full validation precedes creation; write,
flush, file sync and exact read-back precede success. CRC is corruption detection,
not authentication or protection against intentional rewriting.

The reader rejects incomplete, damaged, oversized, legacy or trailing data.
There is no prefix salvage, paging, live persistence, automatic deletion or
universal crash-durability guarantee. Source success and writer success remain
independent: saving a failed receipt preserves failure. Reopening constructs
historical values only and never a connection, current readiness or permission.

## Using the software boundary

An embedding test or future shared worker constructs a validated config,
then calls `RxSessionV3Owner::open(&registry, config, source_factory, clock)`.
The owning loop calls `poll`; views inspect `state`, `frames`, `records` and
`first_fault` passively. Deliberate Stop is followed by polling for its bounded
reply, consuming `close`, then optional archive export. Archive source origin
must explicitly distinguish a synthetic fixture from a live gateway.

`session_v3_rx_contract` demonstrates this complete sequence with real
portable-C Ready/FD64 bytes and fake I/O/time, including save/reopen equality.
The [background service](gateway-background-receive-v3.md) now supplies passive
status/pages, cooperative Stop/shutdown and independent finite archive jobs.
The native provider and MCP now expose this same boundary through the
[capture workspace](capture-workspace-owner.md), including an explicitly selected
incremental recorded extension. Finite receipt semantics above remain unchanged.
SDK images remain separately deployed.
