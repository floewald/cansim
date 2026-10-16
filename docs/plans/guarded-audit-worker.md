# Bounded asynchronous guarded audit

Base synchronized `35c58c0` (PR #58); branch `codex/guarded-audit-worker`.
Software-only deep lane continuing the approved required-audit foundation.

## Outcome and bounds

Move the real companion sink behind one bounded worker, with passive status
and exact submission → persistence ACK queries. Slow disk must not hold the
caller/status lock. No source owner, command dispatch, permission/grant state,
automatic retry, UI migration or hardware action is introduced here.

- Fresh preflighted sink only; retain its immutable context and opaque writer
  identity. Reuse its entry validation before cloning caller-owned content.
- FIFO capacity 1..64; at most 1024 submitted entries/ACK metadata, preserving
  existing finite file/intent limits. Queue admission returns a sealed ticket
  bound to this worker and the exact copied entry, not a persistence ACK.
- Publish an ACK only after the sink returns an opaque matching writer/run/
  index/exact-content receipt. Equal counters on another worker/file cannot satisfy a ticket.
  Handle queries are passive; historical ACKs remain visible after failure or
  closure but never imply current audit health or transmit permission.
- Full queue, invalid/oversized entry, sink error/panic or mismatched ACK latches
  first failure and refuses new submissions/finish; no retry. An already-running
  append may finish and retain its honest historical ACK after failure.
- Explicit finish closes submission, drains accepted FIFO and seals through
  the real sink. Close/drop drains without inventing finalization. No state
  lock spans sink I/O or join; a blocked external sink can delay close/join.
- Worker lifetime remains independent of optional trace lifetime. The future
  connection owner must revalidate after ACK, reserve in-flight result capacity,
  preserve protocol-valid Disarm under audit failure and keep intake active.
  This worker alone cannot prove those live integration rules.

| Boundary | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Submission → real sink ACK | Blocked wrapper around real storage: status/submission return, no early ACK; wrong-worker ticket and wrong-file ACK refuse | Source scheduling/throughput |
| Failure/close → file | FIFO finish versus incomplete close/drop; overflow, panic, uncertainty retain first failure and verified prefix | Power loss/indefinite retention |
| Actual C evidence → worker → file → reducer | Original intent/clocks/result survive actual writer/reopen; ACK refers to exact copied entry | Live permission, command dispatch or ECU motion |

Red-first contracts, one targeted read-only plan/diff review of false ACKs,
bounded cloning and lock/lifetime behavior. Focused loops then one workspace
gate, not repeated frontend or hardware checks. Include a plain-language status
walkthrough so the user can distinguish implemented components, joined paths
and pending physical evidence. Servo remains optional/deferred.

## Checkpoint

- [x] Red-first worker contracts. Same writer/run/index with a different body
  reproduced a false ACK before adding exact canonical content binding.
- [x] Worker and real provider/consumer composition: six worker contracts and
  ten command-correlation contracts pass, including actual C result → real
  worker/writer → reopen → historical reducer with original bytes/clocks.
- [x] One targeted review: no actionable P1/P2. Review covers ticket/receipt
  identity, bounds, first-fault behavior and lock/lifetime rules. Blocking-sink
  tests have an assertion watchdog/release guard, not a performance guarantee.
- [x] Final gate: `cargo xtask check` PASS, 579 Rust tests, format/lint and
  203 Markdown files. Log `/tmp/cansim-audit-worker-final.log`.
- Integration: [PR #59](https://github.com/floewald/cansim/pull/59), tested
  implementation `8f438970e975cef2cec13ab057f9995216d319eb`. Later receipts are
  documentation-only. Inspect actual merge/Git status; if integrated, sync main
  and move to the owner barrier rather than recreating this component.

No unchanged frontend/native/firmware suites repeated. No port, analyser,
flashing, reset, CAN command or actuator action performed. This proves finite
software handoff/persistence composition, not live revalidation, uninterrupted
intake, throughput, power-loss durability or physical control. The
[learning walkthrough](../learning/current-demo-map.md) explains those limits.

Next: compose exact persisted intent and post-wait current-policy revalidation
inside the sole guarded owner before any live dispatch. No standalone boolean
or historical ACK can be used as authority. Then native binding and separately
authorized HIL; UI redesign and long-running capture remain distinct work.
