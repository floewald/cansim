# C5 FD receive wire foundation

Branch: `codex/c5-fd-wire-v3`, from synchronized main `0a1baf2` (PR147).
Authorized batch: bring the verified C5 FD reference into the shared product
transport/session, then desktop and AI/API. This is its pure-codec prerequisite.

## Outcome and boundaries

Explicit wire 3.0 envelopes carry full 64-byte FD receive evidence with existing
57-byte identity/clock metadata. Legacy v1/v2 bounds and admission remain intact.
No TX operation, serial opening, runtime admission, flash, UI activation or HIL
in this slice. Start/Ready vocabulary alone does not implement a session.
Raw reported fields remain distinct from admitted current facts.

## Acceptance and evidence

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Bounded 256 decoded / 258 encoded / 259 framed bytes | C/Rust codec tests and actual C-produced vectors | 259 non-delimiter bytes, malformed COBS and CRC | Throughput |
| Explicit version and receive-only operation vocabulary | Cross-version and reserved-tag tests | v2 or TX packet in v3 | Negotiation |
| Exact Classic/FD frame semantics, identity and provenance | Full DLC/flag matrix and C-produced 64-byte frame | FD RTR, Classic BRS/ESI, invalid IDs, truncation/trailing bytes | Current session admission |
| C failures do not publish partial output | Sentinel and capacity tests | invalid wide enums and short buffers | SDK behavior |
| Recover after oversized/fragmented input | Both language stream tests | discard through delimiter | Serial I/O |
| Capability evidence states Classic/FD and rates | Valid and invalid combinations in both codecs | absent/zero rate mismatch | Controller readiness |

Deep lane: bounded parser/semantic risk. Initial plan review by Terra passed;
its refinements cover exact COBS boundary, inactive flags, mutable C validation,
and evidence versus authority. Final diff/test inspection before integration.
Focused C tests plus Rust composition tests precede one final core gate.

## AI/API impact and next slice

No product/API capability changes here. The next eligible slice is a C5
receive-session owner and serial adapter feeding the same application facts for
desktop and MCP; no separate AI serial owner or private bench ASCII protocol.
That slice must define identity/readiness/order/loss/close behavior before I/O.

## Checkpoint

PR147 merged: first physical FD exchange and audited tools. Wire 3.0 in progress.
Hardware remains untouched. Existing Classic fault is unresolved.

## Verified codec checkpoint — 2026-11-14

Red-first Rust contract tests failed on the absent v3 API; the C test failed on
the absent evidence header before implementation. Final evidence:

- Seven focused Rust integration tests and two envelope unit tests pass.
- All 33 portable-C CTest entries pass, including the live C-produced fixture
  consistency check and legacy runtime/codec regressions.
- New C framing/evidence checks also pass ASan/UBSan with strict warnings.
- Strict all-target `cansim-physical` clippy and `cargo xtask check` pass.
- Final bounded Terra source/test review: PASS, no actionable findings. Reviewer
  did not independently rerun gates; execution results above are from this worktree.

The capability/frame/health/loss codecs and shared bounded primitives changed;
no deployed firmware or endpoint was touched. The next dependency is wire3
session-control grammar (34-byte Report, 74-byte Ready, receive-only Stopped),
then admission/runtime/recording and shared product integration. Its plan review
found no product decision blocking that pure grammar; no hardware permission is
created by this checkpoint. Full product transport remains pending.
