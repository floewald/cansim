# Inert physical-capture workspace definition

Base25309fd, deep lane. First bounded step toward the approved workspace AI
policy and C5 shared owner: a separate Cansim-owned capture workspace definition,
strict JSON roundtrip and read-only MCP/CLI inspection. Never repurpose the
virtual motor workspace or an imported ARXML. This slice opens no ports and
creates no live grant; C5 native settings/owner activation follows next.

Application owns stable workspace ID/name, immutable CanChannelBinding and a
three-value PhysicalCapturePolicy. Validation accepts an explicit installed
provider set, reusing existing CanHardwareSetup validation; no provider-specific
rate rules are duplicated inward. Current public composition supplies only the
C5 receive provider (channel0, nominal500k/data2M). JSON version1/kind physical-
capture-workspace, one target, policy optional for old definitions (read-only).
Typed deny-unknown-fields decoding preserves duplicate-key refusal at every
level. Bound source to8192 bytes before deserialization. No enabled bit, token,
remaining-use counter, runtime revision or hardware claim is serialized.

Shared inspect returns canonical definition, selected policy/target and explicit
configuration-only/disabled/unavailable capture state. Read-only MCP can inspect
or propose a modified document but never replace a live workspace or approve
access. CLI accepts bounded stdin. Future native settings uses the same service;
UI is deferred to the named C5-CAPTURE-OWNER slice with shared lifecycle/grant
admission. This is not completion of the policy's integrated acceptance.

Red-first tests: all policy roundtrips, absent default, malformed/unknown/duplicate
values nested and outer, injected enabled/grant fields, oversized input, bad
identity/endpoint, C5 unsupported rate/provider/Classic refusal. Actual real MCP
bridge parity/revocation, no owner revision change and no opener. CLI boundary.
One named adversarial review of policy data accidentally becoming live authority;
P1/P2 or pass and stop. Final core gate plus affected native fixture check after
source-identity changes; no unrelated frontend or physical gate.

## Evidence matrix

| Claim / boundary | Evidence and nearest refusal | Still unproven |
| --- | --- | --- |
| Saved JSON → inert application definition | Three policy roundtrips/default; duplicate/null/unknown/injected-authority/oversize refusal | Live grant and admission semantics |
| Definition → installed provider validator | Actual C5 provider through shared MCP composition; wrong provider/rates/channel/Classic refuse | Device identity/readiness and physical operation |
| Shared service → read-only MCP/CLI | Real bridge parity, canonical reinspection, revocation, strict arguments, unchanged owner revision; bounded CLI | Native settings and shared runtime owner |

AI/API impact: covered for this inert preparation operation. UI/settings and
actual runtime admission remain explicitly deferred to C5-CAPTURE-OWNER, whose
integrated acceptance is not claimed here. Plan review passed for saved policy
accidentally becoming authority; no P1/P2 found. The implementation exposes no
enable/install/open operation and never serializes live grant state.

## Verification receipt

Full `cargo xtask check` passes against base25309fd: formatting, strict lint,
workspace tests and 375 Markdown files. The earlier automation run caught two
stale catalogue counts (15 actual versus14 expected); both were updated for the
new read-only operation and pass in the final gate. New codec and real bridge
regressions pass; actual CLI accepts the owned example and refuses oversized or
authority-only input with no success output. Native LOCAL-001 producer fixture
and its frontend regression pass after the dependency/source identity update.
No native settings, live grant or physical acceptance is claimed. Local logs:
`/tmp/capture-definition-*`. Plan review passed for the named authority risk.
