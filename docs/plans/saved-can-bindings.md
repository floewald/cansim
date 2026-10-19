# Explicit local saved CAN bindings

Base: `caa7dba4db4fda65c09c08618b69e970c7438c81` (PR #93 integrated).
Branch: `codex/saved-can-bindings`.

## Outcome

Hardware can explicitly save the current validated CAN bindings to one private
app-config file and explicitly load it after restart. This is a local setup
snapshot, not a portable user-project/import format or Vector artifact.
No automatic startup load, discovery, Connect, TX, new provider, UI redesign
or hardware operation. The connection owner is unchanged.

## Acceptance and evidence

| Claim | Evidence / nearest invalid | Non-claim |
| --- | --- | --- |
| Load atomically replaces validated setup and advances its current revision once | Real application batch replacement; duplicate, collision, unavailable provider, stale revision and capacity refuse unchanged | Stable cross-process revision/identity |
| Save/load persists only desired binding fields | Native restart roundtrip into existing fixture DTO; no caller-supplied path or authority | Full project format, exact hardware identity |
| Invalid files cannot partially change setup | Missing/malformed/unknown schema/oversize/invalid-row tests; 64 KiB bounded reader | Adversarial same-user filesystem races |
| Publication failure preserves previous saved setup | Staged write/sync/close/rename and injected publish failure; fixed regular-file target | Universal power-loss durability or cross-process locking |
| Explicit UI actions retain existing guards | Actual component/fake IPC, duplicates, late/error/browser behavior; exact revision-only requests | Native-window acceptance |

Store `can-bindings.v1.json` in OS app-config. Only explicit Save overwrites it;
explicit Load replaces the current table, never an active connection's copied
intent. Save captures a revision-exact snapshot before disk I/O; concurrent
editing can make its response stale, so native guards still govern later use.
No state/session lock spans filesystem work. A dedicated storage mutex serializes
file operations on blocking tasks. Keep optional trace/audit/authority separate.

Use focused TDD, one targeted review for atomicity/lifetime/implicit authority,
then core, native and reference frontend gates via compact reports. Physical
acceptance and incident #86 remain open and out of scope.

## Checkpoint

Focused application replacement (four contracts), three native storage tests
and actual frontend editor/selector checks PASS after expected red tests.
The native restart snapshot matches the existing real DTO fixture used by the
frontend. One targeted read-only review PASS for atomicity, revision/lifetime,
storage locks/publication and no implicit authority. Completed final profile
results follow below; native-window/HIL remains unclaimed.

## Final software evidence

Tested runtime `51609f0a2bcd9faa2d8cc34d7f15f66bdcc6a9a3` against the base
above. All three explicit report profiles PASS with clean, unchanged before/after
Git samples:

- Core: 643 Rust tests, formatting/lint and 248 Markdown files; 441026 ms.
- Native: 83 tests and strict all-target Clippy.
- Frontend: reference Node24.21.0/npm11.19.0 clean install, build and complete
  browserless aggregate. Existing unchanged-lockfile advisory remains open.

Reports/logs are local under `target/cansim/validation/`; no dependency changes
or automatic audit fixes. One targeted review PASS; later receipt-only changes
do not alter tested runtime. Native window, Windows/Linux runtime, HIL, sustained
load, universal power-loss durability and incident #86 resolution remain unproved.
Next: operator native UI acceptance, not another driver or hardware retry.

Delivery: [PR #94](https://github.com/floewald/cansim/pull/94). Verify live PR/Git
state, integrate the reviewed head and synchronize main before unrelated work.
