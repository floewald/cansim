# Shared wire3 background receive and export

Base synchronized main `5e24a4d` (PR154); one bounded application slice in the
approved telemetry-first batch. Compose the existing wire3 owner, exclusive
registry and offline archive; no new wire/firmware/physical access or TX route.

The shared service starts a worker and returns immediately. Reserve the shared
exclusive lease before scheduling the opener; snapshots/pages/control never
perform I/O or join a live worker. Stop is an explicit finite operation: if
already capturing, request protocol Stop once; before capture, cancel intake
rather than activate a new capture. Shutdown/drop close resources without
claiming protocol Stop. Source adapters still must bound blocking calls.

Each start explicitly sets a 1 ms..30 s maximum worker lifetime; expiry closes
resources without fabricating a clean Stop. It is a host wall-clock bound, not
a hard cancellation of in-flight OS operations. Source protocol clocks retain
the existing owner semantics. No automatic reconnect, retry or new session.
Finite retained records remain bounded by the existing config; passive pages
are <=256 records with session-specific cursors and no hidden display eviction.
The background owner retains its reservation until completed worker collection;
on drop, any still-running worker retains it until source teardown. No I/O or
storage call under a view lock.

Final source receipt and archive outcome are independent. After closed source
collection, an explicit archive job writes the existing private finite format
on another worker. Status is inspectable while storage blocks; storage failure
cannot mutate source health or hold the connection reservation. No live journal,
prefix salvage, unbounded stream, resumption or restored authority is implied.

Acceptance (red first): return while opener blocks, shared lease excludes another
owner, early Stop/cancel never activates, drop retains a blocked worker lease,
actual C-produced Ready/FD64/Stopped through background owner and archive reader,
foreign/future cursors, source failure and explicit timeout stay unconfirmed,
slow/failing export cannot hold source ownership and preserves failed receipt.
One bounded ownership/lifecycle review and final core/docs gates.

AI/API: shared typed start/status/page/stop/shutdown/collect/export operations
are the application boundary for both clients. No GUI-only implementation.
The named next slice is native provider/tool/schema/UI composition; product
endpoint and current physical preflight are still not supplied by this layer.

## Verified checkpoint

Nine focused background tests and fourteen existing finite-owner tests pass;
strict application lint and docs checks pass. The actual C5 SDK UART transcript
passes through background Stop into a finalized archive and reopens identically.
One bounded review found a separate-operation cancellation gap after Stop write.
The red third-write regression observed one extra read; rechecking Shutdown and
lifetime after the write removes it. Both shutdown and expiry variants now
preserve an unconfirmed receipt and release the port/lease correctly. Reviewer
passed inspection-only closure, without rerunning tests.

Full core gate passes; log `/tmp/c5-background-core-gate.log`.
Focused evidence: `/tmp/c5-background-tests.log`,
`/tmp/c5-background-clippy.log`, `/tmp/c5-background-docs.log`, and the red
`/tmp/c5-background-stop-race-red.log`. No serial/firmware/hardware action.
The next native/API composition must expose source status separately from
archive outcome and require explicit selected physical capture authority.
