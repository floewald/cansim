# Shared desktop / MCP virtual workspace

Date:2026-10-27. User authorizes complete implementation using subagents.
Same unmerged `codex/servo-workspace-demo`, base checkpoint `595617f`,
integration base `0ef2118`; no push/merge or hardware permission inferred.

## Outcome / bounded architecture choice

Desktop and an attached MCP client operate the **same** application-owned
virtual motor session. The desktop remains lifetime owner. Extract one shared
application owner; UI/native and local RPC consume the exact same `Arc`, not
equivalent simulations. Keep standalone MCP as a separate explicit mode and
never fall back to it after attachment failure. No physical tools, serial,
file tools, saved recording, daemon, HTTP/public listener or cloud access.

Portable private IPC: explicit desktop opt-in binds only127.0.0.1 on an OS
selected port, with an OS-random256-bit bearer credential. MCP remains stdio;
its attach adapter exchanges bounded private JSON messages with the desktop.
Read-only default; a separately selected virtual-control mode is fixed for
the enabled bridge. A client flag cannot widen desktop policy. This protects
against accidental/unauthorized local access, not malicious same-account code.
The credential is displayed/copied only on explicit request; no automatic
persist/export/log. Client config uses an environment variable, not argv.

One request per local connection, bounded read/write deadlines and allocation,
serialized dispatch,4096 authenticated request IDs per enabled bridge.
No automatic retry. Repeated request IDs refuse before dispatch. Failed/lost
replies are uncertain: inspect current state, never repeat a mutation silently.
Disable synchronizes revocation with the owner; after it returns no queued
request can mutate. A mutation already serialized before Disable may complete.
Network I/O/join never holds the simulation lock. EOF of MCP leaves desktop
run intact; desktop exit closes the bridge. Disable never invents virtual Stop.

## Ownership / concurrency contract

Shared owner starts empty (revision0), stable instance identity and increasing
run tokens. Snapshots carry instance, token and monotonic revision. UI retains
its numeric token plus an explicit `sessionRef` equal to MCP's session token.
Every attached mutation, including Open, supplies exact expected revision;
stale/foreign selections refuse before engine mutation. File/JSON parsing stays
outside the owner lock, followed by revision revalidation. Revisions include
admitted failed control receipts; passive snapshots never change time/revision.
One linearized caller wins a concurrent same-revision mutation. Bounds and
raw/status evidence remain the existing engine's60s/256inputs/64-row projection.

Desktop passively follows current-owner snapshots. External advances/replacement
update charts/controls and clear selection on scope changes. Late old replies
cannot overwrite newer revisions or local mutation results. Polling does not
clear a lost-mutation uncertainty latch; explicit recovery acknowledges it.

## Delivery checkpoints / AI impact

1. Common application owner, compatibility wrapper, deterministic CAS tests.
2. Authenticated bridge, MCP attach mode, shared native owner and explicit AI
   access UI; actual native/RPC composition and frontend race regressions.
3. Independent official MCP SDK + native virtual walkthrough, one named
   transport-authority review, final core/native/frontend gates and docs.

API impact: covered through the existing tool names plus attached-mode revision
arguments and explicit shared identity. Guide/config/examples and capability
messages must distinguish standalone/shared and preserve all non-capabilities.
No permission expansion or physical acceptance follows. Commercial AI-host UI
compatibility remains distinct from independent SDK/protocol client acceptance.

| Boundary / claim | Evidence / closest near miss | Still unproven |
| --- | --- | --- |
| UI and MCP use one owner | Native mutation visible via real stdio→RPC; reverse MCP mutation exact native raw/status/time/ref equality | Physical bus, saved recording |
| Shared selection is explicit | Stale revision, replaced run, foreign instance, same-revision race refuse | Arbitrary multi-workspace/physical ownership |
| Local permission is revocable | Wrong token/read-only/no opt-in refusal; disable then request; lost reply/replay no implicit retry/fallback | Malicious same-account sandbox |
| UI follows without executing | Real React external-advance/replacement/late-response/uncertainty tests | Other OS native rendering |
| Real MCP client can use it | Official SDK subprocess handshake/tools/controls; native app walkthrough when available | Every vendor AI app/model |

Focused checks at checkpoints, full core/native/frontend gate once at completed
feature. Reassess scope/time at ten minutes, retain compact logs on disk. One
read-only review risk: IPC auth/revocation/CAS cannot bypass shared ownership.
Stop after PASS or bounded finding closure, no review cascade. Preserve user's
HIL docs and PulseView changes; app/dev server absent at software preflight.

## Receipt / resumption

Checkpoint1: `df74a38` extracts the common application owner. Seven application
contracts and the private counter-exhaustion regression pass; strict application
lint passes. Native and MCP now delegate that owner rather than retaining a
second session implementation.

Checkpoint2 implementation: optional private bridge, stdio attachment, native
AI-access commands and passive-follow UI are written. Eight focused native tests
pass, including real MCP stdio framing→attachment→loopback→the exact native
owner, both mutation directions and original raw/status/time references. The
three native producer fixtures include shared identity/revision. Reference
Node24.21/npm11.19 frontend aggregate and production build pass. Real React
regressions cover external updates, replacement, late responses, lost mutation
replies, deliberate same-run Stop recovery, secret visibility/copy and lost
Disable replies. Browser preview never invokes this authority surface.

Independent client: official `@modelcontextprotocol/sdk@1.32.2`, Node24.21.0,
MCP2025-11-25. Isolated probe launches a real stdio adapter and real private
bridge sharing an application owner. PASS: bidirectional exact raw/status/time/
revision equality; cyclic high600/actual8 at100ms with five commands; stale CAS,
wrong credential, browser HTTP, replay and old grant refuse; read-only desktop
cannot be widened; EOF/Disable leave the run intact. Probe:
`/tmp/cansim-mcp-sdk.81CbYd/shared-smoke.mjs`; temp host:
`/tmp/cansim-mcp-shared-host.8nwm0A`. No credentials were printed or persisted in
the repository. This proves official SDK/protocol composition, not every vendor
AI application's settings UI or hostile-same-account isolation.

One required named review PASS: auth/revocation/replay/CAS cannot bypass shared
ownership; no actionable P1/P2 remains. Deterministic queued-dispatcher test
revokes while holding the common owner lock before releasing its waiting call.
The initial real Tool request exposed internally tagged Serde/RawValue
incompatibility (Hello alone compiled/worked); externally tagged private
envelope preserves duplicate rejection and both socket/SDK checks now pass.
See the [harness lesson](../engineering/harness-lessons-learned.md#2026-10-preserve-raw-json-through-the-actual-transport-envelope).

Native final gate PASS: all106 tests plus strict all-target lint. Actual macOS
native walkthrough PASS for bundled and generated cyclic workspaces: initial
access disabled/read-only; Enable leaves details hidden; Disable preserves a
Running run and its revision; Start/staged high/Advance100ms shows target600,
model8, five command frames and raw#23 in panel/chart/trace, then normal Stop.
An isolated latest-build `.app` wrapper was used because desktop-control app
discovery otherwise selected the old installed bundle, not `tauri dev`'s
unbundled executable. Installed app artifacts were not overwritten.

One environmental caveat is retained: opening the generated file under this
checkout's Documents directory remained pending. A one-second process sample
locates it in OS `open`, outside the application owner mutex; the user then
confirmed a visible macOS Documents permission prompt. No simulation or decode
failure was observed. A fresh isolated walkthrough using the **same generated
bytes** copied to a temporary local directory loads immediately and passes.
No permission was granted/bypassed by the agent and no speculative code repair
was made. A custom test bundle may require its own macOS folder permission;
the native file-load result is not a failure of shared simulation ownership.
Sample: `target/cansim/shared-ui-load-sample.txt`. The test copy was stopped and
closed normally; its AI grant was disabled. User hardware stayed untouched.

Ten-minute gate reassessment: the single required broad core gate continues
through existing integration binaries without reported failures; focused
shared-owner/transport/native/frontend/SDK evidence is already green. Continue
this gate rather than starting more suites or unrelated backlog work. No
additional feature scope is being added while it runs.

Final broad core gate PASS:758 executable tests across113 binaries, doctests,
formatting, strict all-target core lint and279 Markdown files. Native final
gate PASS:106 tests and strict all-target lint. Reference frontend aggregate
and production build PASS. Logs: `target/cansim/shared-core-gate.log`,
`shared-native-gate.log`, `shared-frontend-gate.log`. A final tool-description
clarification says no **device** access rather than no I/O: attached inspection
does use local IPC. Timeout-report context is test-only. No runtime semantics
changed after the passing SDK/native review or full-workspace test build.
No physical acceptance, saved recording, deployment packaging, push or merge
is claimed.

Final automation recheck: all bridge/protocol/shared-owner cases pass, but two
existing real-stdio subprocess cases hit the unchanged10s reply deadline.
`shared-automation-final.log` preserves those failures. A direct current binary
startup/EOF exits immediately. Timeout diagnostics now retain method/ID/owned
child PID/status (not documents or credentials), and a bounded discriminating
reproduction is running. Do not call the integration passed or widen deadlines
without locating the failed boundary; earlier SDK/focused successes do not erase
this final result. No runtime repair has been inferred from the timeout.

Bounded diagnosis: added method/ID/owned-child status shows both timeouts at
Initialize with a live child; even a missing-credential negative-launch child
was temporarily live before its expected early exit. The same current root
binary passes a new official SDK standalone inspection against a temporary
workspace in22ms (Initialize14ms), and the exact package-test executable's cyclic
composition passes directly in0.10s. Reproducing Cargo's observed
`DYLD_FALLBACK_LIBRARY_PATH` also passes directly, so that variable alone is not
a demonstrated cause. The ongoing full-workspace gate independently ran all
three stdio compositions successfully in0.10s, without widening the10s deadline
or changing runtime behavior. Thus this is a retained package-launch-context
timeout, not an established simulator/bridge defect; its exact OS/test-context
cause remains unproved. No retry loop or speculative runtime mitigation added.

## Delivery / next step

The authorized shared-virtual-session implementation is complete. The
verification caveat above is retained, not relabelled as root-cause closure.
AI/API impact is **covered** for these virtual operations; configuration/panel
authoring, measurement, durable recordings/analysis and physical workflows keep
their named backlog gaps. Documentation/schema/example and existing test
aggregates are updated together; no provider-specific agent file is required.

Recommend this as a software-only integration milestone after user review;
no push/merge permission is inferred. Next product work is WT4b managed virtual
recording/save/reopen plus bounded read-only recording tools, through the
existing reader/emission seam. Do not start physical tests or restart the
parked ESP investigation from this result. Temporary native test apps/dev
server were closed; no serial owner, ESP, probe, servo or CAN wiring was touched.
