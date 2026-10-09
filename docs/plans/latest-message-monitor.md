# Latest-message monitor — virtual read-model foundation

Base: `c94c8d5` on `codex/hil-fault-bench`; continue the existing integration
line rather than stacking another branch. No main merge or physical action.
W3 software queue row 3 starts with this inward-owned, read-only checkpoint;
desktop presentation and physical continuity/freshness remain subsequent slices.

## Contract

Query one complete in-memory virtual `CanJournal` with an explicit reference
`VirtualInstant` and a row limit in 1..=128. Return at most that many message
identities, latest-observed identities first in descending journal sequence.
Count only canonical `FrameObserved` entries, never intents, completion facts
or receiver mailbox copies. No motor/DBC/ARXML interpretation is required.

- Identity: endpoint + typed identifier (standard/extended) + frame form
  (Classic data, Classic remote, FD data), within this supplied journal's
  namespace. Different senders sharing that identity share a row; a CAN ID is
  not proof of ECU identity. The latest observation retains its provenance.
- Payload, DLC/requested DLC and FD flags are changing observation attributes,
  not identity fields. Preserve the complete latest raw observation and its
  source journal sequence/time. Unchanged payload observations still count.
- Each displayed row has an exact **observed count in the supplied journal**,
  including earlier observations outside a displayed trace page. It is not a
  physical-bus total, durable recording count, or count across sessions.
- Select the most recently observed identities, then count all their entries.
  Report total observed frames and the number of observations whose identities
  are not represented because of the row limit. Do not pretend that this is an
  omitted-identity count; no unbounded distinct-key set is allocated.
- Age is the integer virtual duration from the latest observation to the
  caller's reference time. No wall clock, stale/offline classification or live
  freshness. Reject a reference before any journal fact, including a lifecycle
  tail, instead of clamping a negative age. Empty journals produce no invented
  row/value/time.
- Stateless recomputation prevents repeated queries or a new source from
  accumulating duplicate counts. The owning caller keeps journal/session
  association; there is no cross-session cursor/cache here.

Use a generic application function plus a small `MotorDemoSession` read method
so the existing completed fixture can exercise the model without exposing its
scenario. No frontend aggregation of paged trace rows and no new runtime.

## Bounds, risks and evidence

Deep lane for count/clock/identity semantics. Read-only plan review before
implementation; red-first application contract tests, then one final relevant
gate. Auxiliary storage O(limit), scan O(journal entries × limit); bounded
output is not bounded scan time. This low-rate foundation is not a streaming
cache or representative-load performance claim. Incremental indexing needs
D3 measurements and an explicit retention/continuity contract first.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Complete typed identity and latest raw evidence are preserved. | Same numeric standard/extended ID, Classic/remote/FD, different endpoints; changing DLC/FD flags/payload and unchanged samples. | Physical boot/config/capture-point grouping and imported message names. |
| Exact observed counts are independent of paging/repeated reads. | Real virtual session/fixture journals, lifecycle rejection with no observed frame, repeated query equality and source immutability. | Physical ingress loss and truncated recording counts. |
| Output and auxiliary keys stay bounded with explicit exclusions. | Limit 1, both bounds, 129 recent unique IDs and older observations of retained IDs; total/excluded frame accounting. | High-rate CPU/memory acceptance. |
| Age is explicit virtual time, never freshness. | Reference later than samples, equal-time tie order, empty journal and pre-tail reference error. | Host/device clock correlation and live silence thresholds. |
| Existing demo can consume the inward model without mutation. | `MotorDemoSession` wrapper test and existing application/core gates. | Desktop DTO/table wiring, HIL or a finished live monitor. |

## Checkpoint

- [x] Bounded adversarial plan review and red-first contract tests.
- [x] Generic application model and fixed-demo read method.
- [x] Focused tests, final relevant gate and documentation.

Delivery stays on the existing branch under the standing commit/push permission;
the final handoff reports the resulting commit and remote status. No main merge.

Focused regression command:
`cargo test --offline -p cansim-application --test virtual_latest_message_contract`.
Next implementation boundary: a thin virtual desktop DTO/view using this model,
not counts derived from whatever trace pages happen to be loaded. Physical
support needs its own scope/loss/clock plan.

### Evidence — 2026-10-09

The fresh-context plan reviewer passed the named identity/count/clock/bounded
storage risks with no P1/P2 findings. Red-first tests failed on the missing API,
then the six initial contract tests passed with the application implementation.
A seventh growing-source regression and latest-sender assertion additionally
check snapshot independence and provenance. Receiver mailbox copies, two
different journals with reused endpoint/ID, and a rejected-intent tail are
explicit near misses. No additional broad review round is required.

The implementation selects newest identities and counts older occurrences in
one reverse scan; it stores only the bounded returned keys/observations. The
generic read model lives in `cansim-application::latest_message` and is exposed
through `query_virtual_latest_messages` and `MotorDemoSession::latest_messages`.
No UI code, physical port, firmware, decoder, persistence format or authority
path changes. All seven focused tests passed. The final `cargo xtask check`
passed formatting, warning-free workspace Clippy, workspace tests/doctests
(excluding the desktop package) and 123 Markdown files' whitespace/local-link
checks. Main-agent diff inspection found no additional repair. No browser,
native rendering, physical capture or representative-load check was needed or
claimed for this Rust-only foundation.

## UI/UX skill discovery note — 2026-10-09

Read-only inspection found no installed skill specifically for dense technical
desktop UX. The official curated catalogue lists Figma design/implementation
skills, but they are not installed. OpenAI documents a general
[frontend skill](https://developers.openai.com/blog/designing-delightful-frontends-with-gpt-5-4)
with an app-workspace section; its wider marketing/art-direction defaults are
not a ready-made engineering-tool design contract. The existing `visualize`
skill can create interactive alternatives, but is not an engineering UX audit.
No installation or Figma dependency was selected. Revisit at the deferred
toolbar discussion, with the accepted dense-workspace, separate chrome/body,
light/dark, keyboard and future docking requirements as constraints.
