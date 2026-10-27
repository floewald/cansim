# Required guarded command audit — storage decision

Status: **approved direction**, option A accepted by the user on 2026-10-16. Base
synchronized `f7136a3` (PR #55); branch
`codex/required-command-audit-contract`. Documentation only: no new schema,
writer, dispatch method, native controls or physical permission is implemented.

## Fixed requirements, not reopened decisions

The accepted [measurement policy](../architecture/measurement-run-policy.md)
requires command audit for the guarded demo, separately from optional full
traffic recording. Stop/failure of an optional trace must not detach that audit.
Required-audit failure inhibits new Arm/target work; protocol-valid explicit
Disarm remains available. Neither audit failure nor Disarm stops a motor.
Already admitted controller work retains its identity and actual outcome.

The [command correlator](session-v2-command-correlation.md) now matches an exact
prepared intent, settled local write and scoped results. It does not write a
port or produce a persistence ticket. Existing RX streams can encode raw writes
and results, but do not define mandatory audit ownership, host decisions or
audit-before-dispatch permission. Reopening one never grants live authority.

## Decision: physical storage, not whether auditing is optional

| Option | Benefit | Cost / constraint |
| --- | --- | --- |
| **A — compact audit companion, recommended for the first guarded demo** | Audit starts before control readiness and remains attached until source/control closure. Optional full traces can start/stop independently. Reuse packet codecs and existing verified-append techniques without first implementing the long-running trace container. | Two artifacts need explicit shared run/source references. A later combined export must include both; a traffic-only trace cannot claim complete command history. The audit still needs its own versioned schema, writer and capacity/failure policy. |
| **B — one session container with independently controlled audit/trace lanes** | One artifact can retain the original total ordering and common metadata. Natural destination for long-running multi-source recordings. | Must implement lane lifetimes now: stopping trace cannot seal/close the file while audit is required. Shared storage failure must report each lane's consequence without treating optional trace policy as audit policy. Broader container/lifecycle work delays the fixed demo. |

Both options can preserve the approved architecture. Distinct evidence lanes do
not inherently require different files. Choosing A must not create two readers,
two permission engines or a second source owner; choosing B must not make trace
Record/Stop control the audit lifetime. The recommendation is a staged storage
choice, not a different safety policy or an indefinitely growing MVP promise.

Option A is selected: compact mandatory audit companion, independently of
optional full traces. The targeted review's ACK/revalidation, uncertainty and
independent-lifetime requirements below remain part of that decision. The
alternative is retained for rationale, not an open implementation choice.

## Contract for the selected direction

One application connection owner supplies ordered facts. Storage remains behind
an inward-owned bounded handoff, never under a source/presentation lock. A
schema/profile explicitly identifies guarded audit, synthetic versus live
origin, audit-run identity, selected adapter/channel and complete capture/config
scope. File offsets, UI row numbers and reused request IDs alone are not links.
Reuse validated protocol payloads; do not persist Debug strings or create a
universal bus frame/permission type. Existing RX file versions/readers remain
unchanged unless an explicit compatible migration is part of the selected slice.

Required evidence is compact command history, not an implicit mandatory copy of
all CAN traffic: exact host intent/target, preparation time, dispatch outcome
and uncertainty, original scoped grant/refusal/Accepted/Terminal/Unknown,
relevant invalidations/faults and selected later raw ECU observations. An ECU
status without a command ID is a later observation, not a correlated ACK or
measured shaft feedback. Missing optional trace links remain explicitly absent.

The ready implementation plan must specify exact record tags/layout/version,
byte/count/queue bounds, complete source/command references, integrity checks,
terminal/pending recovery, and the capacity reserved for terminal/uncertain work.
Do not silently turn finite bounds into long-running acceptance or rotate/delete
history. Actual append/queue budget exhaustion is an explicit audit fault, not
silent truncation. The later [growing policy](python-defined-motor-workspace.md#wt3b2--growing-required-audit-and-bounded-live-command-history)
reserves a full next cycle before Arm: inability to reserve it is a healthy
pre-admission control refusal, not an unsaved in-flight outcome. Capture stays
independent; previously admitted results and protocol-valid Disarm keep their
existing failure/gap treatment.

## Acknowledgement and revalidation barrier

1. Prepare the exact validated intent in the application owner. Queue admission
   is pending, not persistence and not permission to write the command.
2. The storage worker acknowledges that exact intent only after the selected
   verified-append/file-sync boundary. Use an unambiguous worker/run/record
   reference; an old worker's equal counter cannot satisfy a new intent.
3. While waiting, intake/diagnostics continue. Before the sole port writer may
   dispatch, recheck current session/configuration, selected target/capability,
   first fault, audit health, deliberate operator request and applicable
   grant/expiry/one-use guards. A later storage ACK cannot revive canceled,
   replaced, expired or faulted work. Revalidation failure means no write.
4. Preserve the settled local-write receipt, then original controller and later
   ECU evidence independently. Local acceptance is not peer/controller/ECU
   success. No retry after uncertain write or storage failure.
5. Crash recovery exposes only verified historical evidence. A persisted intent
   without a trustworthy dispatch outcome is **uncertain**, not proof that no
   bytes were sent. Reopening never resends or restores permission.

Read-back/file-sync acknowledgement is the defined local persistence evidence,
not a universal directory/power-loss guarantee. Late/failed ACKs and fully
written but unacknowledged prefixes need honest recovery. Audit failure must
not erase in-flight TX identity or prevent protocol-valid explicit Disarm;
if its audit cannot be written, report the audit gap rather than inventing a
saved fact. No new implicit emergency transmit path is authorized by this plan.

## Verification and next slices

Use the existing deep-lane workflow rather than another broad
architecture exercise:

- Versioned records and real writer → reader equality, including exact original
  bytes/clocks and interruption/corruption/unsupported-version near misses.
- Bounded asynchronous audit handoff → command owner: blocked writer does not
  block intake; queue acceptance is not ACK; foreign/late ACK and source change
  during waiting cannot release a command. Real persisted intent must precede
  any scripted port write.
- Combined actual-C request/result composition: audit failure before dispatch
  prevents new commands; failure after controller admission preserves identity;
  optional trace Stop/failure leaves required audit attached. Explicit Disarm
  remains protocol-guarded, not a fabricated stop.
- Only then bind the guarded platform/native path and request a fresh, named
  HIL verification. Servo, UI redesign, generic TX, cyclic fault disposition,
  LIN/FD and indefinite recording remain separate milestones.

The storage feedback gate is resolved. Next implement versioned records and
the finite companion writer/reader, then the asynchronous audit barrier before
dispatch. Approval is not completion of the recorded-control demonstration or
permission to access hardware. The user-selected Arm/Disarm UI vocabulary is
restored by the [presentation follow-up](restore-arm-disarm-labels.md), without
changing wire guards.

## Preparation evidence

One targeted read-only review found no actionable P1/P2 or consequential
clarity issue: both options preserve accepted policy and the feedback gate.
`cargo xtask docs` validates 199 Markdown files; `git diff --check` passes.
No unchanged runtime suites repeated for this documentation-only proposal;
the merged correlation slice's 554-test gate is its separate code evidence.
