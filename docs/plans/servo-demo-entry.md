# Accessible virtual servo demo

## Outcome and acceptance

On `codex/servo-demo-entry`, based on synchronized `main` at `ecc3d92`, make
the existing Python-authored servo panel directly available in Bench without
generating a file or entering a path. This is the first bounded step toward
the user's virtual-to-physical servo demonstration. The existing generic
example and generated-file path remain available.

- Bench explicitly opens the bundled **virtual** servo example in Ready; it
  neither starts, advances, connects, arms nor accesses hardware. Existing
  loading, running, uncertain-owner and revision guards apply.
- The actual authored generator output is embedded as inert JSON and validated
  through the existing native reader and application owner. Test generated and
  bundled definitions agree, the panel/actions are visible, and stale revisions
  and a running owner cannot be replaced.
- The component sends exactly one explicit load request, shows the existing
  error/uncertainty states and refuses loading while the owner is running.
- Guide the user through the bundled example and retain the separate editable
  Python generation path. No real-time pacing or physical position is claimed.

## Boundaries and automation

Deep lane: the Python generator produces the inert JSON consumed by the strict
local reader and the shared application owner; the native DTO is consumed by
the existing panel. No changes to simulation semantics, source identity,
storage, physical authority or the virtual-control grant. The AI client can
open the same published JSON through the existing `cansim_workspace_open` and
operate that shared owner; document the concrete example and existing grant.
No runtime Python or AI code execution is introduced. The generic example is
unchanged. The two existing fixed preset positions are virtual fixture ticks.

Focused generator/native and component checks, native tests and strict lint,
frontend build/aggregate, and documentation validation constitute the final
gate. One independent review checks owner/revision safety and generator/API
parity. A native virtual walkthrough is desirable if the desktop is available;
software tests do not establish physical servo movement or HIL recovery.

## Batch continuation

After integration, reassess the visible servo walkthrough and select the next
ready virtual/UI slice. ESP-Prog, the separate gateway investigation and all
physical work remain paused until fresh user permission and preflight.

## Verification checkpoint

- Focused UI test was red for the missing entry, then passed with duplicate
  click and running-owner refusal checks. Focused native checks cover the
  Ready-only entry, stale/running replacement, byte-for-byte actual Python
  generation, and shared-MCP opening of the same document.
- Reference Node 24.21.0/npm 11.19.0 offline clean install, frontend build and
  complete frontend aggregate passed. Native suite: 110 passed; strict native
  Clippy passed. Full `cargo xtask check` passed, including documentation
  validation. Python subprocesses used the dedicated virtual environment.
- Independent `catalog_review` passed the owner/revision, generator and AI
  boundaries. The component test mocks the native command and therefore does
  not itself prove a native-window click-through.

## Native virtual walkthrough — 2026-10-29

After the user's manual unlock, built a separate debug app from merged main
`64106668aadb24c7dfeb3eff40b84cf5bf6d519d` with app identity
`io.github.floewald.cansim.servo-review`. In the actual macOS window, Bench →
Open virtual servo demo showed the configured virtual topology; Open virtual
operation showed Ready at 0 ms. Start → High preset → Advance 100 ms showed
requested/reported target 600, simulated model position 10 and raw #8 at
100 ms. Stop → Save → Analysis reopened nine finalized facts. Selecting the
chart marker linked it to original fact #8 at 100000000 ns, CAN ID 0x101,
payload `0a 00 58 02 03 00 64 00`. The app was closed after the saved run.

The source is virtual, manually stepped and not physical shaft measurement;
no port, hardware, servo, flash or reset was used. This checks one macOS window
and workflow, not accessibility, other platforms or long-duration behavior.

Observed follow-ups: the one-shot demo chart intentionally shows only the
latest status, so it does not yet show a motion history; the operating view has
substantial vertical content at the default window; and the toolbar labels the
active state `recording recording`. After switching workspaces, computer-use's
accessibility tree omitted the visible virtual panel and Analysis contents,
although screenshot/coordinate interaction worked. That last observation
matches a previously noted omission but does not establish whether WebKit,
application markup or the automation tool is responsible. A screen-reader
check and bounded diagnosis remain open; do not claim an accessibility pass.
