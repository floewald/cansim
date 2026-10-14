# Physical latest-message monitor — bounded feed foundation

Base: synchronized `main` at `84b6454` (PR #21).
Branch: `codex/physical-latest-monitor`. Preserve unrelated backlog edits.

## Outcome and contract

Add one passive application query on the existing `LivePhysicalFeed`. Return
at most 128 latest raw CAN observations, one row per complete identity:
gateway scope (adapter/channel/boot/configuration), capture point, identifier
including standard/extended format, and frame form. Source and process-local
feed identity accompany the snapshot; no ECU sender is inferred from CAN ID.
Changing payload, DLC or FD flags updates a row, not its key. Bus capture and
local transmit echo never combine. Return newest append references first.

Each row counts only observations currently retained in this feed cache.
Repeated identical observations count; queries do not accumulate counts or
consume trace cursors. Return retained fact/observation counts, excluded
observations due to the row bound, and the exact number of locally evicted
facts. Evicted facts are not a guessed CAN-frame count or physical loss.
Never label these counts as a session total or a complete-bus measurement.

Keep the full latest observation and its stable feed/append reference, including
both original clocks and timestamp provenance. No wall-clock age, update-period
estimate, stale/offline status, continuity-valid current value or authority is
introduced. Old-scope observations remain historical rows, never readiness.
Diagnostics and loss facts stay in the separate trace and existing fault latch;
this projection must not replace or clear either.

Output/auxiliary rows O(limit); scan O(cache capacity × limit), bounded by the
existing 8192-fact cache rather than total run duration. No unbounded key set,
transport read, filesystem operation, timer or new dependency. This is a
low-rate component, not high-load acceptance or a streaming full-run index.

## Evidence and review

Deep lane for identity/count/eviction semantics. Use failing deterministic
application tests before implementation, then one fresh-context read-only
review of identity separation, misleading completeness and passive-query risks.
Stop review at PASS or actionable findings. Final gate: `cargo xtask check`;
no frontend, firmware or hardware changes, so no UI/HIL suite needed.

| Claim | Test / closest near miss | Not proved |
| --- | --- | --- |
| Complete identities remain separate. | Standard/extended same number; Classic/remote/FD; boot/configuration; bus/echo; independent feeds. | Imported ECU labels or multi-adapter native binding. |
| Latest bytes/counts are retained-cache truth. | Changed/unchanged payload, different DLC/FD flags, eviction, repeated query and row limit. | Whole-run totals, complete bus capture or count across known loss. |
| Display metadata does not alter evidence. | Independent trace cursor before/after query, immutable snapshots, fault/loss facts remain raw, publication beyond capacity. | Native detached windows or recording ownership migration. |
| Resource bounds are explicit. | Empty/non-CAN cache, limit 0/129, 129 identities, tiny cache with thousands of publications. | Representative high-rate CPU/memory or rendering. |

## Checkpoints and next boundary

- [x] Red-first application contract tests.
- [x] Bounded query and typed snapshot.
- [x] Independent risk review and final gate.
- [x] Documentation/handoff; verified commit recorded in Git history.

Next: integrate this component, then add a thin desktop DTO/view through the
shared-session migration boundary. Do not make the UI aggregate loaded trace
pages, open another serial reader or pretend the old finite native owner has
already migrated. Live age/silence thresholds and full-run incremental counts
need explicit clock/continuity contracts. Styling, docking, recording controls,
generic TX and firmware changes are outside this checkpoint.

## Implementation evidence

The typed scaffold compiled after correcting test-only ID/payload type mistakes;
five of six contract tests then failed on absent projection semantics. After
implementation all six pass, alongside eight unchanged live-feed contracts.
Tests cover changed/unchanged bytes, DLC/FD flags, full identity separation,
raw references and original clocks, independent trace progress, row-bound
exclusions, cache eviction and immutable snapshots, independent sessions,
empty/non-CAN input and 10000 publications through a three-fact cache.
No raw hardware trace was promoted or reconstructed as a synthetic fixture.

The independent read-only reviewer returned PASS with no actionable P1/P2
findings for identity, retained counts, eviction metadata and passive ownership.
It independently ran all six focused tests and the diff whitespace check.
No additional review round or speculative change was needed.

Final `cargo xtask check` PASS: formatting, workspace core Clippy/tests/doctests
and 156 Markdown files' whitespace/local-link checks. `git diff --check` PASS.
No desktop/frontend, native-window, firmware or physical HIL test was run or
claimed. The low-rate bounded query does not establish high-rate performance,
full-run counts, live silence/freshness, native migration or recording capacity.
