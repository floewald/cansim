# Gateway wire3 portable receive runtime

The production portable C owner `h1_v3_rx_runtime_t` implements the
[wire3 session grammar](gateway-session-payload-v3.md) and full CAN FD evidence.
It pairs with the shared [host owner](gateway-receive-owner-v3.md). An explicit [C5 SDK binding](../../hil/firmware/c5-fd-reference/receive/README.md)
now has software acceptance; it is not deployed or enabled in the product. V1/v2 are unchanged.

## One serialized owner

Initialize once per boot with stable boot/configuration identifiers and a valid
selected capability profile. Reinitializing to recover or on USB opening would
erase history and is forbidden. After initialization the component owns its
fields; platform code must not mutate them or call concurrently. An interrupt
must enqueue its observations elsewhere for this owner, not call it directly.
Writer callback reentry into receive/observe/fail/write is refused unchanged.
Initialization is a lifecycle operation, never a callback or recovery operation.

Storage is fixed: four observation packets, one ordinary control reply, one
Failed discovery reply, stream parser and typed immutable Ready/Stopped caches.
A full queue fails closed; nothing evicts an accepted observation. The optional
`omitted_observations` flag is only a lower bound of one, never an exact loss count.
No allocation, CAN transmission callback, timer thread or retry exists here.

## Session boundaries and ordering

| Input | Eligibility / effect |
| --- | --- |
| Discover | Reports current immutable profile, boot/configuration, epoch and state; no readiness or bus action |
| Start | Idle/Stopped, exact boot and predecessor epoch, nonzero fresh nonce, nonexhausted counters; reserves Ready before changing identity |
| Ready write | Only complete local byte acceptance activates observation admission; not peer receipt or hardware-enable proof |
| Observation | Capturing only, valid Classic/FD flags and DLC, compatible selected profile, nonregressing software clock; enqueue with exact next sequence then increment without wrap |
| Stop | Exact active identity; fences new observations immediately, snapshots next sequence/time, drains accepted prefix before Stopped |
| Stopped write | Complete local acceptance marks Stopped; no actuator-stop, controller-disable or storage-finalization claim |

The same pending request/identity returns DuplicatePending without another slot.
An exact cached Start can replay its immutable Ready only while that capture is
still active. It cannot reset a sequence horizon or reopen a stopped capture.
An exact Stop can replay its immutable Stopped only while Stopped; an old Stop
in a later capture is refused. Different requests cannot replace a pending reply.
A fresh Start during capture is Busy: wire3 deliberately forbids active takeover.
After a clean Stop, another fresh nonce advances epoch and preserves sequence.
A passive reply drains only the queue prefix present when prepared, so later
observations do not indefinitely postpone it. Source queue capacity is still
finite: scheduling/throughput are platform responsibilities, not hidden drops.

Malformed/legacy control bytes do not create a session. Stream overflow discards
through a delimiter before resuming. Caller timestamps are one monotonic device
microsecond clock; accepted evidence and newly created Ready/Stopped boundaries
must not regress. Passive reports and immutable duplicate receipts do not rewrite
that clock. Delayed observation timestamps behind a boundary therefore fault.

## Failure visibility without recovery

The first cause is retained: Write, Capacity, Clock, Sequence, Config or Source.
Invalid/profile-incompatible bus observations fail Source instead of silently
vanishing. Platform source uncertainty must call `source_failed`; it cannot be
reported as a clean empty capture. Every failure fences ordinary output and
admission, retaining the queued prefix, ordinary pending reply and caches.
No later callback, Start, Stop, diagnostic query or parser reset clears it.

**Wire3-specific exception:** a fresh passive Discover can report Failed after
source/clock/capacity/sequence failure if configuration is valid and UART output
has not become uncertain. Its separate one-packet slot cannot overwrite retained
ordinary evidence; another request while occupied is Busy. A partially received
request existing at first failure is discarded through its delimiter, then a
fresh Discover may be accepted. This differs from older guarded-v2 policy.
The wire grammar carries Failed state, not the local first-cause enum; detailed
fault retrieval remains future protocol work, not an inferred host diagnosis.

Any short, excessive or failed UART write makes output permanently uncertain.
No further output is attempted, including Failed reports. If this happens after
a source failure, the original cause remains and a separate output-closed flag
records the additional restriction. Local writer acceptance does not establish
peer receipt, physical UART drain or deadline compliance. A platform binding must
bound I/O and supervise controller operations; this portable function cannot
preempt a blocked SDK call. These limitations are explicit integration work.

## Evidence and current limits

The C tests exercise partial input, same-request duplicates, stale/active starts,
prefix draining, callback reentry, counter/clock boundaries, capacity, failed
Ready/Stop prefixes, fresh Failed reports and permanent write closure. The
checked `hil/fixtures/gateway-rx-runtime-v3.hex` is produced by that runtime,
not by hand-assembling replies. CTest checks it byte-for-byte. The real Rust
owner compares its emitted Discover/Start/Stop against this transcript, admits
FD64 after its Stop request, and saves/reopens both clean and failed receipts.

This establishes software composition only. No controller timing, sustained
throughput, electrical behavior, hardware reliability or resolution of the older
Classic CAN incident follows. Physical SDK-profile acceptance, live recording jobs, desktop and MCP
activation remain pending; all clients must share the application owner.
