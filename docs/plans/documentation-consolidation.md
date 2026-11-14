# Current documentation consolidation

2026-11-15. Authorized documentation-only slice on `codex/docs-current-roadmap`,
base main `99ae425` after PR170/171. Use the existing fast lane. No code,
configuration, firmware, hardware, dependencies or authority changes.

Outcome: a short accurate resumption pointer, one current ordered backlog,
current capability/status and milestone/decision pages, and consistent default
UI routes. Preserve exact historical narratives in labelled sibling archives;
retain detailed plans, legacy backlog identities and diagnostic evidence.

Acceptance:

1. Current pages distinguish implemented bounded profiles, remaining work and
   proposed order; no claim of general ticket execution, live Jira, configured
   recording/shared AI parity, CANoe compatibility or physical fault closure.
2. The old backlog/handoff/roadmap/decision text is byte-preserved after each
   archive notice. Incoming historical anchor links still resolve to that text.
3. Default UI instructions use Bench → Tickets (optional) → Run; legacy-only
   guides are labelled explicitly instead of silently describing the default.
4. Handoff is a short current pointer; backlog owns priorities, capability map
   owns status, slice plans own exact evidence. Existing permissions stay intact.
5. `cargo xtask docs`, `git diff --check`, archive digests and targeted stale-route
   searches pass. No runtime gate or HIL run is warranted by prose-only changes.

AI/API impact: no product capability change. Correct the documentation of
embedded workflow discovery and the current distinction between shared motor
recording and isolated configured-network MCP execution. Do not change schemas,
permissions, skills or harness instructions. No independent agent review needed
for this bounded low-risk prose edit; manually check status against owning plans
and source routing. Integration follows the existing verified-slice policy.

## Verification receipt

The four archive payloads match their original `99ae425` files byte for byte
after the new historical notices. Old incoming triage/servo/October-roadmap
anchors have forwarding targets; the R2L anchor remains on the current roadmap.
The active handoff shrank from 1,092 to 48 lines and the backlog from 1,066 to 72;
all historical item IDs and investigation details remain in their snapshots.

Checked product status against PR170/171, configured measurement, ticket and
C5 plans plus the actual default/legacy component routes. The old demo and
legacy-only C5/trace controls are labelled; default AI settings use Project →
Settings. Added UI-TOOLS to expose the remaining shell migration instead of
claiming those backends absent. Recommended feature order is labelled as such,
not a new implementation/architecture authorization.

The documentation gate passed for 397 Markdown files; diff whitespace and
targeted stale-current-route searches passed. No runtime, hardware, account or
permission change, so no Rust/frontend/HIL suite was repeated.

Delivery: [PR172](https://github.com/floewald/cansim/pull/172), documentation
checkpoint `24503c6` against `99ae425`. The final handoff receipt changes prose
only and passes the same Markdown/diff gate. Git records the merged revision.
