# Analysis source separation

Branch `codex/analysis-source-separation`, based on synchronized main `682cebe`
after [PR112](https://github.com/floewald/cansim/pull/112). The user wants
clearer workspace separation and authorizes continued virtual-only delivery
with an independent review before integration.

## Outcome

Make the Analysis source selector choose one working surface: saved virtual
recordings, the independent completed motor-v1 example, the development
recording fixture, or the finite fake-source demo. Native Analysis opens on
saved virtual recordings; browser preview keeps its supported example. The
selector and labels identify the selected source; hiding a source does not
unmount its reader, issue an operation, stop a run, change authority or grant AI
access. Existing virtual run status and Stop remain reachable while running.

| Acceptance | Evidence / closest near miss | Not established |
| --- | --- | --- |
| Sources are separately visible | Shell selection and real React navigation, including invalid input and source return | Full analysis redesign |
| Existing owner/reader survives | Same reader and run across source, workspace and Settings changes; no native action from selection | Physical adapter or multi-window behavior |
| Clear startup and source labels | Native virtual and browser preview, default selection and available content | General usability study or other platforms |
| AI/API impact | Presentation-only; existing structured recording tools and permissions unchanged | New catalog/API semantics |

Non-goals: change recording data, fixture execution, background ownership,
physical tools, topology editing, or add hardware access. One bounded reviewer
checks owner lifetime and source identity before the final frontend gate.

## Verification

An independent reviewer passed the source identity, owner lifetime and
Stop/fault visibility checks, then reviewed the browser-preview and existing
motor-example test updates. The frontend report passed install, build and the
aggregate suite in
`target/cansim/validation/1793282378829979000-30637-0/receipt.tsv`. An earlier
aggregate exposed a test that assumed the previous motor default; it now
selects that source through the toolbar before exercising its existing checks.

In a native macOS virtual walkthrough, Analysis started on saved recordings;
discovery and Open showed nine verified original facts. Switching to the
independent motor example hid the reader, and switching back retained those
same facts without reopening. Browser-preview startup is covered by a
component-level regression, not a live browser walkthrough. No physical
adapter or HIL was exercised. This presentation change adds no API operation;
the structured recording tools and their access rules remain unchanged.
