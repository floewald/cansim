# Guarded-v2 host command correlation

Base synchronized `da44452` (PR #54); branch
`codex/session-v2-command-correlation`. Software-only deep lane following the
guarded-result observer; no new port/writer, physical dispatch or UI controls.

## Outcome

Implement an application-owned, bounded single-command reducer. It consumes a
real prepared `RxSessionV2Record::Write` (Pending) and its exact settled local
write receipt, then correlates admitted v2 results against that original
intent. Reuse packet/request/result codecs; do not create another handshake or
event-sequence admission engine. This is a prerequisite to a command owner,
not permission to send or evidence that required audit has persisted.

## Acceptance

- Only a valid bounded v2 fixed-target control packet in a Pending write with
  no finish time can prepare the reducer. Preserve request ID, exact original
  bytes, full capture/configuration scope and host preparation time.
- Dispatch settlement must refer to those exact bytes/start time, finish no
  earlier than preparation, and occur once. Local acceptance permits waiting
  for a reply, not a controller/ECU-success claim. Uncertain writes latch failure
  and never permit retry. Results before settled local acceptance fail closed.
- Match result request ID and full metadata scope; match rejection's original
  request context where present. Enable expects Grant, target expects Accepted
  then known Terminal or Unknown with matching TX ID, disable expects matching
  grant ID. Unexpected/duplicate/out-of-order outcomes cannot complete intent.
- Preserve independent supplied host/device times and typed result evidence.
  Source/admission faults and Unknown latch the first failure; a healthy tail
  cannot recover it. Controller-admitted/uncertain work stays identifiable.
  Non-fault RX observations are not command acknowledgements.
- State names describe observed evidence, never live authority, ECU effect or
  motor stop. No automatic Arm/retry, expiry renewal, generic TX, required-audit
  ticket, byte-port operation, native/CLI binding or physical acceptance.

| Boundary | Provider / consumer rule | Evidence / near miss |
| --- | --- | --- |
| Existing request codec → prepared/settled receipt reducer | Exact bytes/scope/correlation, no completion from Pending | Valid fixed command versus malformed/changed write, uncertain write and result before dispatch |
| Actual C results → real guarded admission → command reducer | Match original operation/request, then accepted TX ID and terminal | Enable/target/disable chain, wrong request/scope/context/TX ID, Unknown-at-tail and healthy tail |
| Observer/recording → command evidence | Original accepted results/clocks survive storage, not optimistic panel state | Real owner receipts and existing real writer/reopen in composition where applicable; no persisted host-intent schema claim |

TDD first; one targeted read-only plan/diff review for false success/permission,
first-fault state and compatible real-producer composition. Stop at closed
findings. Focused contracts then one `cargo xtask check` at the merge boundary;
no unchanged frontend/firmware/HIL suites.

## Checkpoint and continuation

- [x] Red-first correlation contracts and prepared-write validation.
- [x] Pure reducer and real producer/consumer composition.
- [x] Targeted review: no blocking findings; 8 correlation and 4 observer
  contracts pass, including owner → writer/reader → reopened result consumer.
- [x] Final workspace gate: 554 Rust tests, format/warnings-denied lint and
  198 Markdown files PASS; log `/tmp/cansim-command-correlation-final.log`.
  Initial lint found one collapsible conditional in a test, corrected without
  changing behavior; the completed gate is green.
- [x] Integrated via PR #55 at `f7136a3`; main synchronized and its tree matches
  the verified head `5a5cda5` before the next branch.

The reducer retains one bounded encoded packet, one typed result and a constant
snapshot. All observation times must be nondecreasing on the supplied host
clock; device times stay independent. Its first-fault snapshot does not ingest
a healthy tail as recovery; original admission/owner records remain external
evidence. A matched rejection is refusal, not a grant. No-context InvalidRequest
is valid wire evidence but not a correlated completion. The fixture's missing
context variant must use that reason, not the invalid StaleScope/no-context
combination; the real codec rejects the latter before correlation.

Next: select/version persisted host-intent/audit records and the asynchronous
acknowledgement/revalidation barrier before adding actual control dispatch.
Optional trace Stop/failure must not detach mandatory audit. A separately
prepared protocol-valid Disable control remains available under the eventual
session fault policy; a fresh correlation object is not fault recovery or a
new authority grant. No new hardware action authorized.
