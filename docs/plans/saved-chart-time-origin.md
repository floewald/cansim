# Saved virtual chart time clarity

## Outcome and acceptance

The live chart uses virtual run time while saved recording pages show time
since the first status on that page. Make the saved chart's origin clear beside
the legend and in marker descriptions, including assistive labels. The same
raw fact and original virtual timestamp remain selectable. Paging may change
the origin, and other chart sources keep their existing labels and behavior.

This is a presentation-only fast-lane slice. It changes no clock, recording,
decode, engine, transport or physical operation. Check the saved chart's
page-specific labels and marker identity, an unchanged default chart, the
frontend build and relevant frontend gate; inspect the native view if available.

## AI/API impact

Presentation-only: existing recording inspection returns original timestamps
and raw identities; there is no new application operation or changed API
contract. The page-relative plot is a UI projection, not new evidence.

## Evidence

The focused chart and recording tests were red before the wording change.
They now cover the marker's title/accessible label, an unchanged default chart,
two original 100/200 ms statuses displayed as page-relative 0/100 ms, a later
page's reset origin and the selected original timestamp and raw identity.
The saved-page harness uses a chart stub; the shared chart is tested separately.
An independent engineering-user review passed after the paging assertions were
added. A macOS debug app reopened a previously saved virtual recording: the
page-relative legend was visible and the native accessibility tree exposed the
same origin in the marker label and help. This one-sample check is not a
VoiceOver or physical-hardware acceptance.
