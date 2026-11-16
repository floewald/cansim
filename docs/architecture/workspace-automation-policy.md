# Workspace automation policy and live physical grants

Status: approved product direction, 2026-11-14. The user chose a policy selectable
in workspace settings rather than a single application-wide grant lifetime.
The separate [finite capture UI/MCP profile](../user-guide/c5-capture-workspace.md)
implements this policy; legacy virtual-only grants remain unchanged. The
[inert definition codec and MCP/CLI inspection](../user-guide/capture-workspace-definition.md)
are implemented. The [shared runtime owner](capture-workspace-owner.md) now
enforces grants and evidence lifecycle in native/API composition. Physical
acceptance of that integrated route remains separately pending.

Clarification: AI operation covers all supported product workflows, including
configuration, panels, scenarios, analysis, file interchange and authorized
hardware control. This document specifies only the first physical-capture grant
profile, not a permanent AI capability ceiling. Hardware access remains a
separate authorization boundary shared with human operation; future supported
TX/control workflows need equivalent UI/API access and their own scoped grants.

## Saved workspace settings

The default settings surface is **Run → Finite capture**. The legacy shell
retains **Bench → Physical C5 capture workspace** over the same component and
application commands. Each native process still owns its own runtime. It offers:

| Policy | Effect after an operator explicitly enables access |
| --- | --- |
| Read-only (default) | Inspect exposed state and existing evidence; no port open, capture Start or Stop. |
| One capture per approval | Admit one finite capture attempt on the reviewed channel; a failed or uncertain attempt does not replenish it. |
| Selected channel until revoked | Admit successive explicitly requested finite captures on the reviewed channel during this enabled session. No automatic retry after failure. |

This policy concerns physical capture. Virtual-control permission remains a
separate scope. Application transmission, ECU commands, reset, flash and debugger
actions are excluded from all three choices. Future scenario transmission needs
its own allowlist, bounds, audit and explicit active-run authorization under the
[measurement policy](measurement-run-policy.md). Monitor-only does not imply
an electrically silent controller; ACK/error activity is a separate capability.

Save the selected policy with the workspace's Cansim-owned configuration, not
inside an imported ARXML and not as a machine-global preference. Do not repurpose
the existing virtual motor definition as a physical workspace. The first C5
workspace definition/owner must carry this policy and its explicit identity.
A settings file contains policy only: no enabled bit, credentials, live grant,
remaining-use counter or current device ownership. Old workspaces without a
policy default to read-only; malformed/unknown values are rejected explicitly.

## Runtime grant and shared enforcement

An operator enables physical access separately after reviewing the current
workspace, selected provider/endpoint/channel, both bitrates and applicable bench
state. Bind the runtime grant to that workspace instance/revision and immutable
resolved channel intent. A matching USB name is not device identity; the existing
handshake and common connection reservation still apply.

Loading/reopening/importing a workspace, reading a ticket, parsing ARXML or
connecting an AI client never enables hardware access. Neither virtual-control
permission nor a permissive setting in an imported file can widen a live grant.
An AI client may inspect the policy and propose an edit; it cannot approve its
own physical access or expand its target. Host-side policy enforcement is shared
by UI and API; a disabled UI button alone is insufficient.

Revoke new admission on Disable, a policy/target change, actual workspace
replacement/closure, or app exit. Switching a pane, docking a window or viewing
another workspace does not itself replace the source owner. A source fault
blocks further starts under that grant; it cannot be cleared by a new request,
settings reload or a successful tail. Recovery remains explicit and scoped.

A single-use grant is consumed at attempt admission, before the opener can run,
and is never restored after an uncertain result. Preserve what failed before or
after admission. Successive-capture grants still require each explicit Start and
normal ownership/preflight checks; they do not run a campaign automatically.
Serialize admission with revocation and bind queued calls to the exact scope so
old requests cannot act on a newly selected workspace or device.

Revocation does not erase a running receipt or retract already-dispatched work.
Finite captures retain their own bounds and explicit Stop/resource-close rules;
report their actual outcome. Disabling access must not claim a confirmed device
Stop. App/workspace teardown follows the source owner's bounded cancellation
contract; a blocked OS call may outlive a cooperative cancellation request.

## First integrated acceptance

Deliver one C5 receive workspace with persisted settings and a shared native/API
owner, then expose that same finite capture through UI and MCP. Test:

- Policy roundtrip, old-workspace default, malformed/duplicate/unknown settings;
  loading a permissive policy still leaves access disabled.
- UI and MCP report the same workspace, policy revision, reviewed target and
  enabled/consumed/revoked/faulted state. AI cannot self-enable or widen scope.
- One-use versus repeated explicit capture; duplicate, stale, wrong-target and
  concurrent revocation requests refuse before opening a source.
- Policy/target/workspace changes invalidate grants without retargeting existing
  evidence; passive pane navigation does not change ownership.
- Actual SDK fixture bytes through the common worker, full FD receipt, Stop and
  saved reopen; source faults remain distinct from archive-job success.

The [integration receipt](../plans/capture-workspace-integration.md) records
software evidence against these requirements, not permission for another
physical run. A HIL walkthrough remains separately scoped. This resolves
the grant-lifetime product choice; implementation order requires no new choice.
