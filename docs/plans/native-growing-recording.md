# Native recording-size Settings and growing traffic

Base`a8a1ec9867c106da90a326805b795198caa1b4a7`, branch
`codex/native-growing-recording`. Software/headless only; no serial open, GUI,
flash, reset or HIL action. Follows the
[one-workflow checkpoints](long-running-recording-foundation.md#native-integration-clarification--2026-10-20).

## Outcome

Existing Settings stores maximum trace size, total recording budget and
stop/linked-next behavior. Existing guarded native Record consumes a snapshot
of that policy, writes growing traffic and reopens bounded pages through the
existing owned inspector. No separate RX/control recording mode. Mandatory
audit, command permission and source Stop remain independent.

Desktop defaults are64MiB per trace,1024MiB total, stop at trace limit. These
bounded preference defaults are not hardcoded domain/writer policy. UI sizes
use positive whole MiB as canonical decimal strings, converted with checked
integer arithmetic. Existing version1 folder preferences retain their folder
and acquire these defaults in memory; read does not rewrite them. Explicit
Save writes version2. Invalid/unknown/oversized input refuses before publication
or opening a source. Folder reset must preserve edited/saved size policy.

Native growing files remain under the owned `capture.csrs` location (now a
directory). Inspector distinguishes the owned directory from legacy finite
files and keeps128-record pages, exact u64 offsets and original typed data.
Limit reason is visible and distinct from I/O failure or source Stop. Setup
failure preserves an incomplete prefix; successful explicit finish requires
the actual source commitment. Neither path invents confirmed Stop.

Non-goals: arbitrary artifact access, live record restart, time-range index,
unlimited command/audit cycles, legacy H1/finite-tool migration, unrecorded
monitor growth, representative load/RSS, crash durability or HIL soak. Those
remain separate; size controls apply to guarded-v2 optional traffic only.

## Evidence matrix

| Boundary | Composition / near miss | Non-claim |
| --- | --- | --- |
| Settings → immutable application policy | Actual v1/v2 read/save → checked byte policy; unknown fields/zero/alias/overflow/failed publication preserve prior settings | Disk free space or hardware capability |
| Real component → native DTO | Settings save carries exact sizes/behavior; folder reset preserves sizes; duplicate/late/failed calls and browser refusal | Native rendering |
| Bound policy → native owner → growing store → inspector | Actual fake-I/O native session reaches configured limit or linked trace, closes/reopens truthful prefix/summary; later settings cannot retarget active writer | Physical CAN, long elapsed duration or representative throughput |
| File lifecycle → permission/audit | Limit is not source Stop/failure; audit/control guards unchanged; setup-failure prefix, late trace close and uncertain finish remain incomplete | Actuator-stop proof |

TDD with existing native fake peer/actual C vectors, preference temp files and
component harnesses. One targeted read-only review: preference snapshot/precision,
format/terminal truth and independent failure policy; stop at PASS or resolved
findings. Focused checks first; final affected core/native/frontend profiles once
at completed slice boundary. No user-machine GUI/HIL claim.

## Checkpoint

Initial application API test failed before implementation; native preflight
directory assertion failed against the old finite writer. Focused checks pass:
four application Settings contracts, eight real preference/DTO tests, existing
21 native guarded lifecycle/control checks, new trace-size limit and saved-policy
composition (over8192 original delimiter reads,1MiB traces/3MiB total), plus
actual component Settings/limit/inspector regressions. The latter writes a new
preference after Connect and proves the old writer retains its smaller budget.
Read-only legacy finite inspection remains supported. Source/audit/control
policy, setup-failure prefix and explicit finalization remain independent.

One targeted plan/completed-diff review PASS, no actionable P1/P2 finding.
Final gates PASS at`1d843288238e000139574b80806e38ba2df24302`, all with clean
unchanged before/after samples:

- Core:680 Rust tests, formatting/strict lint and256 Markdown files;
  `target/cansim/validation/1792484901282723000-28999-0/` (1083668ms).
- Native:87 tests and all-target strict Clippy;
  `target/cansim/validation/1792484952403482000-29298-0/`.
- Frontend: clean install, TypeScript/Vite build and full browserless suite with
  Node24.21.0/npm11.19.0;
  `target/cansim/validation/1792484952403502000-29299-0/`.

The install repeats the unchanged dependency advisory/install-script warnings
already recorded in [F6d evidence](devops-local-gates.md). No dependency or script
approval policy change; passing this gate is not security proof. No real user
preference, GUI or hardware was used; temporary test storage only. Subsequent
receipt/status edits are docs-only and need only Markdown/diff validation.

Delivery [PR#101](https://github.com/floewald/cansim/pull/101); verify integration
and synchronize main before new behavior. Next proposed small software slice:
remove the remaining unrecorded-monitor lifetime/history cap, then indexed range
access. Representative load and real-duration HIL soak require a named workload
and fresh physical authorization; incident#86 stays open.
