# Native CAN FD configuration without physical activation

Base synchronized main `7939bc3` (PR158), branch
`codex/c5-native-fd-configuration`. Preserve explicit FD intent through the
existing native setup/editor and saved snapshot. No source opening, new capture
UI, physical AI grant, flash, SDK change or hardware test.

The native DTO gains optional `dataBitrateBps`: absent is Classic, present must
be positive and survive real DTO → application → snapshot → disk → fresh store.
Classic serialization omits the field, retaining the existing stored version 1
format. FD entries add this explicit field; older binaries reject it because
their DTO denies unknown fields, so they cannot silently load it as Classic.
Register the fixed C5 policy for configuration only. Existing guarded configured
Connect must still resolve only through the guarded policy and refuse C5 before
opening. The editor shows both rates and supports the C5 fixed profile; the
Classic connection picker must disable C5 with an explicit unavailable message.
No discovery or connection occurs on refresh/edit/save/load/mount.

Acceptance, red first: native FD roundtrip and exact rates, old Classic import,
missing/zero/wrong FD rate and guarded FD rejection, atomic failed mixed load,
strict unknown fields, and C5 refusal from legacy configured Connect. Real native
snapshot fixture → frontend edit/save and selector tests verify no rate loss or
hidden Classic route. UI error/duplicate/uncertain mutation rules remain intact.

AI/API impact: the existing structured native setup operations expose the same
FD-aware configuration used by the editor; public MCP setup/capture activation
remains the named C5 integration gap in the backlog. Its physical grant lifetime
is a pending product decision. This slice does not reuse virtual permission or
expose an AI serial bypass. Follow-up must share these setup and receive services.

Deep lane: bounded profile/serialization/routing review; focused native/frontend
checks first, then full native tests/strict lint, reference frontend install/build/
aggregate, docs/diff. Core implementation is unchanged from PR158's passing gate;
reuse that evidence while native compilation/tests cover its changed consumers.
Native visual/HIL acceptance is separate and not claimed by browserless tests.

## Evidence checkpoint

| Boundary | Observed evidence / refusal | Still unproven |
| --- | --- | --- |
| DTO → application → snapshot | Real native Classic/FD fixtures; absent/null/zero/wrong/string FD rate and guarded FD refused | Device compatibility |
| Snapshot → file → fresh native store | Mixed Classic+FD exact roundtrip; failed mixed load preserves all rows/revision; strict previous DTO refuses FD field | Crash durability, cross-process writers |
| Native fixture → editor/legacy selector | Edit/Save/Load retains data rate; explicit provider switching; C5 disabled even if handler invoked directly | Native visual rendering or C5 capture |
| Selected network → guarded request | Actual configured-request resolver rejects C5 before source construction | Product C5 UI/MCP activation |

Plan review passed. New native test first failed on unknown `dataBitrateBps`;
new frontend regression first failed because C5 could reach the Classic selector.
Focused native setup/storage and frontend tests now pass. Initial frontend test
could not find dependencies; reference Node24.21.0/npm11.19.0 `npm ci` completed
before the meaningful red/green regression. Bounded independent actual-diff review passes (serialization, saved roundtrip
and forbidden Classic routing). Final gates pass: 131 native tests, strict
all-target native Clippy, reference frontend build and full aggregate, docs and
whitespace checks. Core source is unchanged from PR158's passing core gate.
Local logs: `/tmp/c5-native-fd-{final,clippy,build,frontend,docs}.log`.
No native visual inspection or hardware acceptance is claimed. Integrate this
configuration slice. Next capture UI/MCP work awaits the requested product
choice: one selected-channel receive grant until revoked/app close, or one
capture per explicit approval. Neither choice includes application TX, ECU
control, reset or flash.
