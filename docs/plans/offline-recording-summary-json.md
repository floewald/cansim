# Offline physical recording diagnostic summary

Base: synchronized main `02fd8dd` (PR #23). Branch:
`codex/offline-recording-summary-json`. Preserve unrelated backlog edits.

## Outcome

Implement backlog H3a's smallest read-only diagnostic export for the existing
private `physical-stream-v1` reader. Add:

```sh
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input EXISTING_RECORDING --summary-json
```

Emit one JSON document to stdout, errors only on stderr with nonzero exit.
No serial enumeration/open, hardware action, network server, MCP integration,
UI change or artifact write. Shell redirection is an explicit caller action,
not an overwrite-capable output-file option. Keep ordinary text inspection
unchanged. Reject duplicate flags, wrong format families and `--limit` combined
with summary output: this summary has no raw page and does not truncate counts.

## Private diagnostic schema v1

CLI owns serialization of the existing inward application diagnostics, not
storage parsing or new readiness policy. Use `serde_json`, already in the
workspace lockfile, only in the outer CLI. No domain/application dependency.

- `schema` = `cansim.physical-stream-diagnostic-summary`, `version` = 1.
- Explicit offline/read-only context and non-claims: no live readiness, TX
  authority, complete-bus guarantee, complete authority audit or firmware build
  identity. Unknown source retention is null, never false/zero.
- Recording ID, source kind/adapter/channel and structural disposition:
  finalized versus recoverable unclean prefix, with exact append references.
- Counts cover all retained facts, not a page or inferred wire traffic.
  Encode identifiers, sequences, timestamps, quantities and counts as decimal
  strings to avoid JavaScript integer rounding; version/booleans stay typed.
- Up to the application's existing 16 typed concerns, with exact raw-fact
  reference, actual/unknown loss quantity and unit `eventStreamFacts`. Preserve
  total/omitted counts. Unit-enum labels remain explicit reason/state codes;
  never serialize complex Rust Debug objects as the diagnostic structure.
- Last historical capability and continuous verified-tail capability remain
  separate. Preserve original scope, both clock domains and timestamp
  provenance. They are not current connectivity or command permission.
- Optional continuity-valid historical fixture actual/target values, explicitly
  simulated ticks, not shaft feedback/live freshness. No raw payload page,
  local input path, serial endpoint or raw UART bytes in this summary.

This is a versioned private projection, not a canonical trace format or public
automation API. Consumers must check schema/version and tolerate unknown
reason labels. It cannot reproduce rejected UART bytes or a complete incident.
No automatic upload or anonymization guarantee; source identifiers and derived
values can still be sensitive. Original traces remain local under corpus policy.

## Evidence matrix and gates

Deep lane for diagnostic truth and machine boundary. Red-first binary/parser
tests, one bounded independent review of exact integers, unknown versus known
evidence and no false readiness, then the final core `cargo xtask check` gate.
No frontend/firmware/HIL suite for unchanged surfaces.

| Claim | Focused evidence / near miss | Not proved |
| --- | --- | --- |
| Output is one JSON document and no effects. | Actual CLI subprocess, repeated byte equality, unchanged artifact bytes, missing/corrupt input fails without stdout. | Hardware, raw UART capture or external AI API. |
| Exact identity/clock/quantity meaning survives. | Values above 2^53, host-only fault, exact/unknown loss, scope change, capability and both clocks. | Clock synchronization or ECU sender identity. |
| Bounds do not conceal later faults or imply completeness. | More than 16 concerns, full counts, finalized/unclean and absent capability/status. | Full audit, high-rate capture or indefinite files. |
| Grammar stays explicit and text-compatible. | Existing text tests, summary flag order/duplicates, invalid family, limit conflict, path containing quotes. | Another input format or a path-writing export command. |

## Checklist

- [x] Red-first parser/binary regression.
- [x] Outer JSON mapping, explicit schema and CLI dispatch.
- [x] Review, focused/final gates and user documentation.
- [x] Verified commit and PR receipt; GitHub merge confirmation remains external.

HIL/UI feedback on PR #23 remains pending. This work does not advance S3/S4
audit persistence, change fault latches or fix historical startup causes.

## Implementation evidence — 2026-10-15

- Initial five subprocess contracts failed before implementation (unsupported
  flag and parse-error help contaminating stdout). The completed six-test suite
  passes, including all concern branches, wrong-family/limit near misses,
  exact values above 2^53, absent evidence, unclean prefixes, deterministic
  output and unchanged original artifact bytes.
- One independent bounded review found a P2 bitrate scalar inconsistency.
  Added explicit assertions red-first, fixed the mapping to decimal strings,
  and added a whole-document numeric convention assertion. Same-finding
  follow-up PASS; all six focused tests PASS after repair.
- Full CLI suite passed before the final scalar repair; the final core gate
  below covers the repaired implementation. No frontend/firmware code changed.
- Offline smoke on existing local
  `hil/artifacts/recordings/2026-10-14/run-RVJqSa/trace`: corrected
  `summary-v1.json` contains 61 facts, 59 CAN frames, one capability and one
  original host-only `EventBeforeCapabilities` concern. Both bitrate fields
  are decimal strings. Initial derived summary retained as
  `summary-v1.pre-review.json`; original trace files unchanged. These ignored
  artifacts are not promoted fixtures or physical verification of new code.
- User guide documents the command, schema/unknowns, limits, privacy and
  non-claims. Harness lesson records whole-document scalar contract testing.
- Final `cargo xtask check` PASS: formatting, Clippy, deterministic Rust tests
  (including all six new contracts) and 158 Markdown files. Log retained locally
  at `/tmp/cansim-summary-final-gate.log`; `git diff --check` PASS. Native UI,
  Windows/Linux runtime, performance/load, firmware and physical hardware
  remain unproven by this slice.

## Delivery receipt

Tested implementation commit: `766c7284d6680a8b16f8d58e7f7e42e0454ab320`,
base `02fd8dd607aefca1319409e46e3a674836ff7bb1`.
[PR #24](https://github.com/floewald/cansim/pull/24) contains only this slice.
This receipt/current-work update is documentation-only; Markdown/diff checks
apply, with no repeated core gate for unchanged code. Under the applicable
standing approval, merge only this verified PR head after checking the base,
then fast-forward local main. Query GitHub for actual merge status/hash rather
than treating this pre-merge receipt as confirmation. Existing dirty backlog
edits are excluded from both commits.
