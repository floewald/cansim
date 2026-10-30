# Servo demo Bench hierarchy

Branch `codex/servo-demo-bench-hierarchy` from synchronized main `c40b457`
(PR139). The user values a convincing, intuitive Mac servo demo and asked for
continuation toward it; the workbench-design skill and design practice apply.

## Task and observed problem

A presenter opens the virtual servo demo, confirms the loaded workspace and
network, opens virtual operation, selects a target, advances time, compares a
status and raw frame, then stops, saves and reviews. Current source order puts
the loaded topology after several independent editors/examples, so confirming
the active setup may require navigating past unrelated material. The latest
matrix watch also depends on a run-bound ARXML selection, not merely browsing
a matrix in Bench. This is a source-level usability finding, not a native
visual or user-study result; the Mac was locked at the last attempt.

## Intended bounded change

Bring the active virtual workspace identity/topology adjacent to its open and
operation actions. Organize secondary matrix, project/panel authoring and
isolated protocol examples into clearly named discoverable areas, without
changing or remounting session-owning components or hiding active owner,
recording, busy, fault or uncertainty states. Preserve unfinished drafts and
results while navigating. Clarify that only the active fixed servo topology is
read-only; separate virtual project and protocol examples remain available.
Make the watch's run-bound source path legible. No backend, AI/API, hardware,
execution or permissions change; AI impact is presentation-only and existing
structured operations remain unchanged.

Use populated synthetic data for a rendering check of desktop/narrow sizes and
light/dark as feasible; explicitly label this as browser/synthetic evidence.
Native visual review and uncoached user/colleague feedback remain pending, not
silently waived or presented as approved design. Compare findability and state
visibility, not just styling; keep the approach revisable.

## Acceptance

1. First launch → open servo → see named virtual topology and operation action
   together, with setup distinct from connection or Start.
2. Matrix, configuration and protocol examples remain discoverable and
   explicitly separate from the active run. Drafts/results remain mounted and
   pending/errors/uncertainty remain reachable while navigating.
3. Opening/collapsing/navigation does not start, stop, replace, reconnect or
   alter the current workspace; Stop and relevant warnings remain reachable.
4. The watch gives a clear route to select the run-bound interpretation;
   inspecting Bench alone does not imply a binding.
5. Component tests exercise hierarchy, state retention and no unintended
   commands. One independent review and the relevant frontend gate follow.
   Native visual, keyboard/accessibility audit and actual user feedback remain
   open, and no hardware access is authorized.

## Implementation and review checkpoint

The active servo topology and its open/operate controls now precede the other
setup tools. Three native disclosure groups retain their mounted children and
show pending/error summaries while closed. Active run, Stop and recording
warnings remain outside the groups. The watch names the run-bound ARXML route.
A real-React focused test checks order, draft retention, collapsed pending and
error status, unchanged commands and Stop reachability; independent review
passed state, authority and hierarchy risks.

A synthetic browser review used the real shell/components/CSS and a native-
produced running virtual fixture with an inert allowlisted bridge. At 1180×820,
topology, operation action, controls and all groups fit in both light and dark;
at 720×820 controls and labels wrap, with scrolling for the lower groups. No
blocking geometry issue was observed. Local images are
`/tmp/cansim-bench-review/{desktop-dark,desktop-light,narrow-dark,narrow-light}.png`.
The synthetic preview adds a banner and uses an inline toolbar, not the native
portal; it is not a Mac visual, keyboard/accessibility audit, real-user test or
hardware evidence. The full frontend gate and uncoached user review remain open.

The final frontend install, build and aggregate tests passed on clean code
commit `8fe354f`, with the Python virtual environment on PATH. Local receipt:
`target/cansim/validation/1793397502317558000-35800-0/receipt.tsv`. Native
visual, full keyboard/accessibility review and uncoached user acceptance remain
open; browser synthetic observations do not prove them.
