# Virtual servo journey

## Outcome

Make the bundled virtual servo exercise coherent from first encounter through
original saved evidence. This is one reviewable UX outcome, not a collection of
PRs for individual wording changes. It builds on the existing
[entry](servo-demo-entry.md), [compact layout](compact-workbench.md),
[status history](virtual-servo-status-history.md) and
[recording](virtual-recording-catalog.md) slices. Branch
`codex/virtual-servo-journey` starts from synchronized main `57511b3`.

## Design assessment

The current native walkthrough works, but a first-time user must find Bench
from an initially empty Analysis screen, interpret repeated run/recording prose,
and discover the collapsed recording reader after Save. At 1180×820 useful
chart and panel content competes with routine status text. The source and
warnings are essential; duplicated routine metadata is not. The simulated model
position is not physical shaft feedback.

Two approaches were considered: a new demo-specific guided mode, or improving
the existing Bench → Operate → Analysis journey. Use the existing workbench:
it exercises the actual engineering surfaces and keeps the generic workspace,
shared owner, APIs and physical session visibility. A broad redesign or a
virtual/physical mode switch would need a separate lifecycle decision; hiding
physical Measurement must never hide an active connection or Stop.

## Acceptance

1. Start the native app on Bench (browser preview stays on its available
   Analysis example), without loading a workspace or accessing hardware. A
   first-time user can identify the bundled virtual servo and understand that
   opening prepares a run without starting time. Keep generated workspace,
   recovery, saved-recording discovery and AI options accessible.
2. Operate clearly presents source, run state, one useful next step, panel,
   graphics and selected original frame. Reduce repeated routine status and
   make recording status intelligible; preserve original run identity,
   evidence bounds and requested versus reported values.
3. Stop, Save and reviewing saved evidence are distinct explicit actions. After
   a confirmed save, navigate to and expand the saved-recording reader without
   opening, discovering, refreshing or changing the selected recording/page.
   Identify each current-process recording by its actual run and state; a
   previously selected recording may differ from the one just saved. Opening
   remains explicit and uses the selected handle. Preserve restart discovery,
   pending/uncertain jobs and finalized versus unclean distinctions.
4. Pending and failed jobs, uncertainty, faults, recording failure, current
   Stop availability remain visible; preserve access to physical Measurement
   and the existing shell note directing users there for physical state. Navigation and
   layout must not operate the engine or replace the mounted owner, run, reader,
   selection or pending job. No silent replay, auto-advance or hardware access.
5. Verify a populated native 1180×820 walkthrough through two samples, older
   raw selection, Stop, Save and explicit reopen; record narrow-window and
   keyboard/AX limits separately. Component tests cover ready/running/stopped/
   saved, busy/failure/uncertainty, an older selected recording and navigation
   without hidden operations. Measure geometry rather than promising all panes fit.
   The unresolved native AX omission and actual VoiceOver behavior are not
   silently marked fixed. A real colleague's feedback remains outstanding.

## AI/API impact

Presentation-only unless implementation introduces a new operation: the same
shared application owner and structured MCP tools already expose the run,
recording and original facts. Retain explicit read-only/control grant and
session/revision/job semantics; no automatic grant or physical capability.
Any identity-sensitive new operation needs its own application/API acceptance.

## Review and validation

Use the existing component and real producer fixtures, frontend build and full
frontend gate, docs check and a native virtual walkthrough. An independent
review should challenge end-to-end findability, status/authority visibility,
recording identity and preservation of the mounted owner. No PR until the
agreed journey is meaningfully implemented and verified; native rendering is
not human user acceptance, accessibility audit or HIL evidence.

Independent design review approved the Bench default and explicit reader
navigation with the above identity and state-preservation conditions.

## Verification checkpoint

- Component regressions cover the native Bench start, browser-preview Analysis,
  explicit review navigation, current run labels, retained older selection and
  original fact, and no recording operation on navigation. A saved-looking
  snapshot while a Save job runs was observed in the native window. A red-first
  regression now requires the toolbar to say `saving` and hides the review
  route until the job settles; failed and uncertain cases remain separate.
- The complete frontend aggregate and build pass with the dedicated virtual
  environment and reference Node 24.21.0/npm 11.19.0. The existing
  latest-message App test needed an explicit Analysis navigation after the
  startup change; its original identity and late-response checks still pass.
- Independent engineering-user review passed the workflow, saved identity,
  warning/authority visibility and state preservation, including the later
  save-transition regressions. The shallow shell check proves no shell command
  on navigation; actual owner mount still performs passive snapshot and graphics
  queries. Existing shared MCP/application contracts are unchanged.
- A separate macOS debug app built from this branch's implementation opened on
  Bench and completed Start → High → two 100 ms advances. Selecting the older
  marker displayed original frame #8, 100 ms and payload `0a 00 58 02 03 00
  64 00`; the latest status was #12 at 200 ms. Stop → Save displayed `saving`
  until completion, then Review → explicit Open showed 13 verified facts and
  selecting the earlier saved point displayed original fact #8 at 100000000 ns.
  At 1180×820 the panel, plotted samples and inspector were visible together;
  raw trace still needed scrolling. At approximately 929×704, the toolbar
  wrapped and the inspector and lower panel content required scrolling. The
  narrower geometry check used the preceding visually equivalent build before
  the save-state guard. No physical hardware or serial access occurred.
- In this route the computer-use tree exposed Operate's panel and markers but
  still omitted the Analysis subtree after navigation, although it was visible
  and usable by coordinate. The contrast with earlier observations does not
  establish a fix or root cause. VoiceOver, a comprehensive keyboard check,
  light-theme native review, real colleague feedback and physical acceptance
  remain open; no user-study or accessibility pass is claimed.
