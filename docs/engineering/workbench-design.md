# Workbench design practice

Cansim is an engineering tool people may use infrequently. A successful design
helps them locate an action, understand the selected source and interpret the
result without memorizing the interface. This practice complements the
[harness](harness.md); it does not change authority or implementation gates.

## Start with a task, not an isolated control

Choose a representative user and concrete workflow, including its starting
state, decisions, expected evidence and failure or uncertainty. Populate the
screen with plausible, explicitly sourced examples. For the virtual motor
exercise use open workspace → Start → target → Advance → compare status and
raw frame → Stop → Save → inspect. Distinguish requested input, reported
simulation, original raw fact and recording outcome. A screenshot cannot prove
the engine or the workflow works.

Map each part of the interface to its job: navigation chooses a workspace;
a dedicated command area offers common and contextual actions; panes contain
the working data; status communicates source, lifecycle and faults. Show
which pane contextual commands affect. Keep urgent state and the relevant Stop
reachable when focus changes. Visibility/layout changes must not silently
change capture, connection, session ownership or permissions. Avoid relying on
triangles, color, hover or memory as the only explanation of an action/state.

## Explore, render, learn

When the structure is open, compare a small number of meaningfully different
populated layouts. Use a neutral prototype and a One Dark–inspired dark option
when appropriate, with a considered light counterpart; neither theme is a
license to copy product assets. Use color consistently for signal identity,
selection and warning/fault, supported by labels, shape or text. Verify actual
text/surface contrast, focus, selected/disabled states and chart readability
in both themes. Preserve critical status in every view. Check realistic desktop
sizes and narrow pane behavior, including wrapping, scrolling and reachability.

Observe a user attempting the task without coaching. Ask what they expect an
action to do, where they would find it, and what the state/result means; record
confusion and time/steps where useful. Compare against the previous experience,
not aesthetic preference alone. A synthetic browser preview is an exploration,
not a native, hardware, accessibility-audit or user-study pass. Mark inert or
unavailable controls explicitly; never simulate successful physical operations.

## Turn learning into a slice

Record the problem, decisions, alternatives, uncertainty, and 3–5 observable
acceptance checks in the relevant plan. Get feedback on consequential open
product choices before presenting a visual concept as approved; preserve the
option to revise it. Implement in bounded slices through existing application
services and verify actual UI interactions, state/authority and applicable
virtual fixtures. Apply the harness's AI/API impact check; presentation-only
changes need no new control API, while new product intent needs structured
coverage or an explicit bounded gap. Recheck native rendering where the visual
claim requires it, and keep physical verification separately authorized.
