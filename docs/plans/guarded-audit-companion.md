# Finite guarded audit companion

Base synchronized `26e2ef7` (PR #57); branch `codex/guarded-audit-companion`.
Deep-lane software-only implementation of the approved
[separate audit companion](required-command-audit-contract.md), not dispatch.

## Outcome

Add immutable inward-owned audit values and a private versioned finite file
writer/reader. Reuse existing RX-v2 record serialization and protocol codecs,
not another wire grammar. Separate from optional full traces and unchanged
existing RX formats. No worker, audit ticket that authorizes transmission,
port/firmware/native binding or hardware access.

## Format and boundaries

- Explicit `CSGAV001` magic. Header: synthetic/live source, adapter/channel,
  nonzero audit-run token, complete TX capture/config scope and CRC-32C.
- Indexed length-delimited CRC-chained entries: Intent (Pending original
  write); Dispatch (original settled write plus intent-entry reference);
  GatewayEvidence (original admission plus optional related intent reference);
  HostDecision (optional intent reference, host time, bounded typed reason and
  UTF-8 detail). GatewayEvidence linkage is context, never an ACK/ECU-effect
  claim; actual command matching stays in the existing application reducer.
- Reuse the validated RX-v2 nested record codec. Intent must be codec-valid
  fixed control in the header scope. Dispatch matches exact original bytes/time
  once, with accepted/uncertain outcome and nonregressed finish time. References
  point to earlier intents in this audit run; request IDs cannot be reused.
- At most 128 intents, 1024 entries, 512 bytes/entry body, 256 bytes/detail and
  1 MiB/file. Keep a small terminal-footer reserve. Remaining command-result
  capacity must be reserved by the future owner before dispatch; this writer
  alone neither reserves an entire control transaction nor grants readiness.
- Create-new private file and pending sidecar; read-back/file sync before append
  ACK. First failure latches without retry; close/drop never invents finish.
  Finish verifies the original prefix before a typed close footer, sync, then
  pending-marker removal as final fallible action. File closure is not capture
  Stop, confirmed Disarm, successful controller outcome or audit completeness.
- Reader bounds input and recovers only a contiguous verified prefix. Missing
  footer/pending marker is incomplete, bad index/CRC/reference/trailing data is
  damaged, unknown header/schema refuses. Reopen returns history, not append
ACKs/current authority. No power-loss/directory/load/indefinite guarantee.

Run/source values are supplied labels, not discovered hardware identity.
The future owner must mint a fresh run token; a nonzero token check alone
cannot prove uniqueness across files/processes. Only linked ordinary RX/TX
evidence is scope-checked against the header; unlinked original fault/evidence
may retain foreign identity for diagnosis and never becomes a matched result.
Finish verification and full finite reads retain bounded entries; neither is
an indexed long-duration reader or a representative-load performance claim.

### Private v1 layout

All integers are little-endian; no padding/trailing fields. Header (74 bytes):
magic `[8]`, origin `u8` (0 synthetic C fixture / 1 live ESP), adapter `u32`,
channel `u8`, run `[16]`, boot `u64`, epoch `u64`, nonce `[16]`, config `u64`,
CRC-32C `u32` over the preceding 70 bytes. The header CRC seeds the entry chain.

Each entry: body length `u32` (1..512), zero-based entry index `u32`, body,
CRC-32C `u32` over previous CRC `u32` followed by length/index/body. Data body
tags: 0 Intent, 1 Dispatch, 2 GatewayEvidence, 3 HostDecision. Intent stores a
`u16`-length original RX-v2 Write record; Dispatch adds intent index `u32`
before that nested record. GatewayEvidence stores optional reference (presence
`u8` 0/1, then index `u32` when 1) and a `u16`-length original Admission record.
HostDecision stores optional reference, host µs `u64`, reason `u8`, then
`u16`-length UTF-8 detail. Reasons: 0 Canceled, 1 SourceFault, 2 ScopeChanged,
3 Expired, 4 AuditUnavailable, 5 ConnectionClosed. Nested record version/grammar
is the existing validated private RX-v2 codec, not a newly encoded wire body.

Footer body tag 255, close host µs `u64`, reason `u8` (0 SourceClosed,
1 AuditFault, 2 Abandoned), using next entry index and the same CRC chain.
Reserve 32 bytes for it. Finalized means valid footer, absent pending sidecar
and exact EOF; otherwise expose no close receipt. A fully written but
unacknowledged entry is recoverable history, never an append ACK. The writer's
ACK is an opaque process-writer/run/index receipt; the reader cannot mint it.

| Boundary | Evidence / near miss | Non-claim |
| --- | --- | --- |
| Actual C result → nested codec → audit reader | Original packet/classification/clocks round-trip; mutated classification rejects | HIL or command-specific ECU acknowledgement |
| Intent/dispatch → file | Exact bytes/reference preserved; changed request, scope, duplicate dispatch or invalid reference refuses | Required-audit async barrier or actual port write |
| Verified append → prefix recovery | Reopen before finish; partial/sync/seal failure, truncation/corruption/order/version checks | Universal power-loss or complete bus history |
| Reopened evidence → existing command reducer | Real producer chain yields same historical state; unknown remains unknown | Restored live grant |

TDD first, one targeted read-only plan/diff review of false persistence,
reference identity and recovery truth. Focused storage/application composition
checks, then one `cargo xtask check`. UI unchanged; no repeated frontend gate.

## Checkpoint

- [x] Red-first storage and producer/consumer contracts.
- [x] Immutable vocabulary, finite writer/reader, application read/write facade.
- [x] Focused tests: 10 companion storage contracts, 7 new private failure/
  identity/limit regressions and 9 application correlation contracts PASS.
  Existing storage unit checks also pass (37 total). Actual C results traverse
  the real file/facade and historical reducer; Unknown survives file closure.
- [x] Targeted review closed: exact layout readiness and sidecar P2 resolved;
  no remaining actionable findings. The general marker rule extends the
  existing harness lesson rather than adding another review/workflow.
- [x] Final workspace gate: 572 Rust tests, formatting, warnings-denied lint
  and validation of 201 Markdown files PASS. Log:
  `/tmp/cansim-guarded-audit-final.log`. GitHub integration is the remaining
  delivery step; inspect actual PR state before resuming rather than rerunning
  or rebuilding this verified slice.

Review readiness finding closed by exact layout above. Code review found the
pending-sidecar false-clean near miss: deleted/altered markers are now checked
before footer publication, and dangling symlinks count as pending. Both variants
failed red first. Focused follow-up passes. Prefix partial-tail and
linked raw-scope near misses were also caught and corrected during TDD.

Next: bounded asynchronous audit worker with exact worker/run/record ACK and
revalidation barrier. Required audit remains independent of trace Stop/failure;
no guarded dispatch until that barrier and current live policy are composed.

Resource checkpoint: user reports the usage limit. Do not begin another slice.
Preserve/push this verified head and its evidence; on resume inspect Git/PR,
integrate/sync if still pending, then start the next branch from synchronized
main. No hardware action or new permission is implied by resuming.
