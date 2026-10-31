# Filter the virtual servo trace by CAN ID

Branch `codex/virtual-trace-id-filter` from synchronized main `0659294`.
The user asks for useful additional software work toward the intuitive servo
demo while real-user visual feedback and hardware remain pending.

## Outcome and checks

In the existing virtual raw-trace pane, filter the **currently loaded**
standard Classic CAN observations by exact ID, accepting clear decimal or
`0x` hexadecimal input. Make an invalid/out-of-range ID explicit, provide
Clear, and show visible versus loaded counts alongside the existing omitted
history notice. Preserve frame order, original sequence, chart/inspector
selection, active run, recording and control state. If a selected original
frame is excluded by the filter, indicate that rather than suggesting it is
outside the loaded window; clearing the filter restores the same selection.
This filters the raw table only; the ARXML interpretation and chart remain
unfiltered and are labeled accordingly. It is not capture filtering or search
of saved/older history.

The representative walkthrough searches `0x100` for commands and `0x101` for
status. Component checks cover both, empty/no-match, invalid/out-of-range,
clearing, a selected filtered frame, new snapshots and unchanged passive data.
Run the frontend gate with the reference Node/npm and Python venv; obtain one
independent review of filter/selection truth. Native rendering and user
acceptance remain separately pending. No physical action is authorized.

AI/API impact: **presentation-only**. The existing read-only session snapshot
already exposes the same bounded original observations and omissions to MCP;
a client can filter them locally without a new action or privilege. No API or
recording semantics change. This is not general CAN FD, LIN or archive search.

## Checkpoint

Red-first real-component tests now cover valid IDs, malformed/no-match input,
counts, retained selection, actual window eviction and newer snapshots,
unchanged evidence, and no mutating native calls. Independent review identified
an ambiguous filter scope and passed closure after the raw-only label, adjacent
placement, explicit unaffected-view notice and ARXML interaction test were
added. Focused tests and the full reference frontend install/build/test gate
passed at `c803dd4`. Native visual review remains; no physical work was performed.
