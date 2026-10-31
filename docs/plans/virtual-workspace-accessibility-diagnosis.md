# Virtual workspace accessibility-tree diagnosis

## Symptom and boundary

On macOS with the debug app built from PR122's tree (`bf067cd`, integrated as
`679b3bd`), the computer-use accessibility snapshot omits the visible virtual
Operate and saved-recording Analysis subtrees after workspace navigation. The
surrounding heading and toolbar are present. In a fresh launch into Analysis,
the recording subtree and a saved chart's labelled markers were present. After
Analysis → Bench → Analysis, the subtree was omitted even without a loaded
workspace. Bench controls appeared when entering and returning to Bench. Screenshots
show the missing sections visibly rendered.

In Operate, clicking Workspace details, pressing Tab and pressing Return visibly
focused and opened the Layout disclosure, even while the virtual subtree was
absent from the snapshot. This is one keyboard observation, not proof of a
complete keyboard workflow or actual VoiceOver access. All observations were
software-only; no hardware was accessed.

## Hypotheses and evidence

| Hypothesis | Evidence and next discriminating check |
| --- | --- |
| Every native WebKit `hidden` transition loses the newly shown AX subtree | A separate minimal WKWebView probe with two persistent labelled sibling sections, the same `hidden` plus `display:none !important` pattern, and a button toggling them showed the correct section in the computer-use AX snapshot in both directions. DOM-reported `hidden` and computed display agreed. This simple case does not reproduce the symptom; more complex nesting, app integration or timing remain possible. |
| Cansim DOM, styling, WebKit integration or the computer-use snapshot causes the omission | Unknown. Compare the actual section's DOM `hidden` and computed display and a second native accessibility observer at the same transition, or reduce the application structure further in a native probe. Do not infer VoiceOver behavior from this snapshot. |

A second synthetic WKWebView probe added an outer labelled workspace, a changing
heading, three persistent sections, nested details and flex/scroll containers.
Analysis → Bench → Analysis and Operate all produced the expected AX subtree.
This rules out that simplified combination as a sufficient reproducer, not an
app-specific WebKit or inspection-tool issue. In the subsequent
[journey walkthrough](virtual-servo-journey.md), the fresh Bench → Operate
transition exposed the panel in the computer-use tree, but switching to
Analysis still omitted its visible subtree. The variable observations leave
the actual cause open.

The minimal probe is derived synthetic input, not the original application.
No fix is selected. The actual app's workspace owner, run and reader state,
pending jobs, selected evidence, pane layout, current Stop availability and
status/uncertainty visibility
must remain intact across navigation. Remounting the entire owner would not be
an acceptable speculative workaround. Existing React harness navigation checks
do not establish native accessibility-tree or screen-reader behavior.
