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

In progress. Common owner and independent SDK probe are underway. Main owns
bridge/MCP/native bindings; frontend agent owns component/tests; application
agent owns common owner/tests. No runtime/HIL or completion claim yet.
