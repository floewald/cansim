# Growing RX recording — usable software path

Base`e4eb3e7`, branch`codex/growing-rx-recording`. Continue L1 with one
provider → owner → bounded worker → disk → reopen outcome, not another unused
storage API. Virtual evidence only; no serial open, firmware or HIL action.

## Contract / checks

- Existing finite and guarded entrypoints retain their bounds. Explicit growing
  RX attachment drains only settled records after each owner operation; pending
  write results never mutate after submission. Per-operation limits still guard
  intake. A rolling display is not the canonical journal.
- Reuse the bounded nonblocking recorder queue; growing mode has checked counters
  but no8192 lifetime cap. Queue/disk failure stops optional recording, not RX.
  Source close/join releases the reservation before any storage join.
- A producer-owned bounded accumulator binds run/source/policy, record count and
  canonical encoded-record CRC. Only a successful source close supplies its
  actual summary for explicit finish. Panic/open failure/drop cannot seal.
  This is accidental-integrity/correlation, not cryptographic authentication.
- New `CSRXSG02` records support a terminal frame; `CSRXSG01` remains prefix-only.
  Reserve512 bytes from both trace/run policy before record admission, in
  addition to structural closure. Closed older traces can leave spare space;
  it is not charged as written bytes. Final terminal replaces structural closure,
  must fit the reserve and is verified/synced before pending-marker unlink as
  the last fallible publication action. Missing terminal/retained marker stays
  incomplete; corruption/gaps/foreign metadata cannot finalize.
- Real C discovery/session output plus codec-produced sequential synthetic CAN
  evidence passes the real owner/worker/store. More than8192 total journal
  records reopen in order with a tiny display cache and bounded queue. Failed
  source remains Failed offline. Budget/slow-sink tests leave RX independent.
- Add a runnable software-only CLI example for growth and bounded inspection;
  no misleading Settings control or native/guarded migration yet.

One targeted plan/diff review owns ordering, reservations, uncertain completion
and source/storage separation. Focused TDD first; one final core gate after
the usable path is complete. Representative rates, RSS, indexed access and
real elapsed-time HIL soak remain unproven. Size controls still belong in
Settings when the native path consumes the policy.

## Checkpoint

Storage and owner API tests failed before implementation. Focused composition
passes beyond9000 records with a two-record display, source Failed preservation,
optional trace-limit independence, blocked storage/queue overflow with source
Stop/reservation release, and open failure/clock panic without a sealable receipt.
Storage rejects wrong count/content/run or contradictory Stop claims, and
partial/sync/seal/missing-marker failures plus a valid later tail cannot finalize.
Existing11 finite-owner and8 worker tests pass. Runnable CLI smoke records20
frames/49 journal records, finalizes and independently reopens a bounded page.

One targeted review found that guarded attachment could accept a growing worker
but only had a finite finish path. Its red-first same-source/fresh-mode test and
early rejection pass; reviewer follow-up PASS, no remaining finding. No guarded
mode migration is implied. Final focused checks PASS: four growing-owner tests,
44 storage unit tests and11 segmented integration tests; warnings-denied targeted
lint and254 Markdown checks PASS. Final core report PASS at runtime
`849263b5fb2b0d55f53716df2a76bffd32a0c6ae`:675 tests, format/lint and254
Markdown files. Receipt`target/cansim/validation/1792477607735526000-16867-0/`
records clean unchanged before/after samples and902772ms elapsed. Other profiles
were not selected; no native/frontend/HIL/load/soak claim. The final composition
asserts exactly9009 records and more than262144 charged bytes; no full-history
retention or display-driven recording is used.

Delivery [PR#98](https://github.com/floewald/cansim/pull/98): verify integration,
then synchronize main. No repeated unchanged-runtime gate is needed for this
documentation receipt. Native RX composition/Settings and range indexing are
separate next work; do not attach this mode to finite guarded audit.
