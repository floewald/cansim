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
storage locks/publication and no implicit authority. Final core/native/reference
frontend profiles are next; native-window/HIL remains unclaimed.
