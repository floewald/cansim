# Workbench window shell

## Outcome and scope

First UI-design checkpoint: a compact desktop-style shell with workspace
navigation above a contextual toolbar, a restrained green selection accent,
and System / Dark / Light appearance. Keep the existing tracer views usable
while designing their replacements. Hardware and Bench are explicit empty
workspaces, not pretend configuration editors; Tests comes later.

This is a fast-lane presentation slice. No transport, decoder, command policy,
recording format or firmware changes. No chart library is selected here.

## Accepted design direction

- Hardware describes adapters, ports, capabilities, channel mapping and bitrates.
- Bench describes logical buses, real/simulated ECUs, imported definitions and
  environment/rest-bus models. Binding a bus to hardware joins these concerns
  without conflating them.
- Operate and Analysis describe initial layouts, not exclusive pane types.
  Charts, live messages/raw frames, control panels and inspectors must coexist
  in one main workbench, with optional independent detached panes. The actual
  shell still keeps legacy fixture views separate pending that integration.
- Navigation is a presentation choice, not a session stop or permission grant.
- Use distinct neutral surfaces for chrome, toolbar, content and controls;
  square-edged tool panes and compact controls, without cards, gradients or
  decorative warning pills. The [2026-10-19 appearance refinement](black-workbench-theme.md)
  uses a black dark-mode working background and separate neutral chrome/panes.
  Sage is limited to the brand and explicitly marked primary capture actions,
  not content selections, health or authority. This supersedes the earlier
  brand-only/monotonically lighter dark-surface trial described below.
- The selected activity-bar trial uses a narrow left navigation strip, not a
  permanently opened browser/settings pane. Application Settings is an
  on-demand full-width view reached from the bottom of that strip, initially
  containing Appearance. It does not duplicate Hardware or Bench configuration.
  Opening or hiding it must not replace session-owning content.
- Detached OS windows across monitors are a requirement. Each future view must
  identify its own live session or recording, with optional cursor linking
  only across compatible sources. Session ownership stays inward; closing a
  view must not silently stop acquisition or recording.
- Signal colour, axis scaling, units, display precision and rendering density
  need future per-signal settings. Display precision/density must not alter
  captured values or hide unreported loss. Theme defaults must remain legible.

## Acceptance and evidence

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Navigation precedes a workspace-specific toolbar; existing analysis and motor tools remain reachable. | Focused shell/component regression and frontend build. | Hardware/Bench placeholders offer no configuration/apply action. | Native visual quality and final view composition. |
| System, Dark and Light affect the shell and existing tool surfaces. | Rendered theme attribute and stylesheet token checks; specified text/surface pairs meet 4.5:1 in both palettes; frontend build. | Selected controls and disabled controls remain structurally distinct; no fake health indicator. | Full rendered accessibility and native visual inspection on every OS. |
| Navigating or changing theme cannot issue backend commands or unmount visited physical tools. | Actual App tree regression with fake desktop calls. | Physical tools do not mount before the first deliberate Operate visit; hidden tools retain identity afterward. | Native navigation while an actual H2 session is armed. |
| Existing H2 observation guards stay intact. | Existing H2 presentation regression. | An empty successful poll cannot clear the fault latch. | New HIL proof; this slice does not connect/arm/transmit. |

## Checklist

- [x] Add failing navigation/theme/lifetime regressions.
- [x] Implement reusable shell and theme tokens; retain existing inner views.
- [x] Verify focused shell and H2 regressions, frontend build and docs.
- [x] Commit and push the checkpoint; do not merge main automatically.

### Verification — 2026-10-03

`test:shell` passed navigation order, local-only theme/source selection,
placeholder non-actions, opt-in mounting and stable physical-tool identity
across navigation. It also checks specified theme text/surface pairs at 4.5:1.
`test:h2` passed the existing observation-fault/authority guards. Frontend
type-check/production build passed; `cargo test -p cansim-desktop --quiet`
passed all 12 backend tests. `cargo xtask docs` checked 102 Markdown files.

The inline shell preview uses local-only navigation/theme controls. Its
fragment and interaction logic were checked without browser navigation; it
is not a screenshot or native rendering proof. Native visual inspection,
multi-monitor lifetime, high-rate charts and actual HIL navigation remain
unverified. No serial port was opened and no hardware command was issued.

### Neutral palette and left settings refinement

User feedback narrowed green to the top navigation and requested an
Outlook-like left settings sidebar. Branch `codex/workbench-neutral-sidebar`
implements neutral grey surface/control/selection tokens and a collapsible
left Settings pane, with Appearance moved from the title bar. No new dependency
or backend command is involved. Settings are presentation-only and are not
persisted across application launches yet.

The focused shell regression verifies open/close accessibility state, stable
physical-tool identity while toggling settings, neutral surface tokens and
that only the brand/top workspace rules reference the green accent. Specified
text/surface contrast pairs, the H2 presentation regression and frontend build
pass. Native visual/HIL verification and detached windows remain open.

### Populated surface-hierarchy checkpoint — 2026-10-04

The engineer-user, visual-design and accessibility role reviews converged on
a darker header/control zone, a visibly lighter workspace and lighter data
panes. The earlier dark palette passed text contrast but made the body darker
than the header: contrast checks alone did not establish the requested visual
hierarchy. Keep large surfaces neutral; distinguish navigation from bounded
command buttons, and identify the source inside each future detachable pane.
Exact shades remain provisional until the user judges a populated view.

Branch `codex/workbench-surface-hierarchy` applies the surface hierarchy to
the actual desktop shell in both themes. Command buttons gain separate hover
and pressed fills, without changing workspace ownership, H2 guards or data.
The conversation preview explores a populated signal browser, position/target
chart, trace and frame inspector. Its local cursor and trace selection are
linked; settings change appearance and signals can be hidden. Its synthetic
`motor-layout-example` data, ID `0x301` and four-byte payload are design-only,
not ESP firmware, ARXML decoding or hardware evidence. Record is disabled.
This does **not** replace the application's existing analysis views yet.

Acceptance and focused evidence:

- [x] A new regression fails against the previous palette and passes with
  increasing surface luminance from chrome through toolbar, body and panes
  in both themes. This proves ordering, not perceptual usability.
- [x] Normal/hover/pressed/selected text-surface pairs meet 4.5:1; command
  hover/pressed rules exclude disabled buttons; green remains top-only.
- [x] Existing shell lifetime/no-command-side-effect and H2 guard regressions
  pass, together with the frontend type-check/production build.
- [x] Preview script/element queries and local selection, signal visibility,
  navigation, theme/settings, resize and invalid-state handling were checked
  with a limited element stub. Preview palette matches the implementation.
- [x] Documentation and whitespace gates pass before committing the slice.

Non-claims: no browser/native rendering inspection, full accessibility audit,
new HIL evidence, capture controls, high-rate renderer benchmark or actual OS
window detachment. No serial port was opened and no CAN command was issued.
Do not select a production chart renderer from this nine-sample SVG mock.

## Next slices

1. Validate the populated preview's hierarchy/proportions in both themes.
2. Chart tracer bullet: stacked signal lanes, time axis, step/linear rendering,
   shared cursor, loss breaks, scaling and light/dark readability; measure
   representative workloads before choosing a renderer.
3. Replace the legacy analysis composition with linked signal browser,
   graphics, trace and inspector over application-owned data.
4. Add selected detachable views with shared application session ownership,
   explicit source labels, close/re-dock semantics and focused lifetime tests.
5. Implement Hardware/Bench editors and reusable panels in their own slices.
   The [read-only Hardware list](hardware-device-list.md) now replaces the
   Hardware placeholder with manual candidate discovery/inspection; it is not
   a configuration editor or operational connection binding.

### Follow-up feedback — Office-style separation and analysis semantics

Excel/Word is the user's clearer visual reference: distinguish application
navigation, a contextual command area and the working document. This does not
select a full ribbon clone. Desktop remains the primary target; the inline
preview reflows on a phone for inspection, not because a mobile app exists.
The optional remote companion is deferred as L9 in the backlog.

The preview's Graphics/Trace buttons toggle pane visibility; Record is a
disabled placeholder. The user rejects their ambiguous visual grouping.
Next revision should put pane visibility/layout in a labeled View/Layout
control, separate from session/recording actions. Do not add a working Record
button without the application-owned lifecycle/health slice. Current software
and the earlier preview are unchanged by this documentation checkpoint.

Analysis should distinguish three complementary views:

| View | Purpose | Bound / evidence |
| --- | --- | --- |
| Live messages | One updating row per scoped CAN identity, with latest payload/decoded values, reception count, last-received time/age and freshness. | Include source/channel, identifier format and frame form; reset/scope changes remain explicit. Node labels come from configured definitions, not a CAN ID alone. UI refresh may coalesce, not capture. |
| Ordered raw trace | Inspect the actual sequence, filters, timing and raw facts around a selected time. | Bounded queries and virtualized/paged visible rows, with pause-follow. Display row numbers are optional; selection uses canonical source/event identity. Never materialize the whole recording in the frontend. |
| Signal graphics | Compare signal history and correlate it with received frames. | Observed-sample markers include unchanged values. Dashed connectors can distinguish a display interpolation/hold assumption from observed points; line style remains configurable. Raw frame-arrival ticks are separate from decoded signal samples. |

A raw frame arrival need not decode to any selected signal, and a sample's
timestamp/provenance need not be a wire-transmit timestamp. Preserve those
distinctions. Known continuity loss breaks curves; a quiet period alone is
not proof of frame loss. At overview scale, dense arrivals/points may use a
labeled count/occupancy or extrema-preserving representation; it must not imply
one rendered marker per frame. Zoomed inspection resolves exact evidence.
Signal visibility or view closing must never change acquisition/recording.

Two-day analysis is a future storage/query milestone, not just a table widget.
The current physical stream is capped at 4096 facts and is not suitable for
that claim. T2/T4 must prove bounded capture queues, chunked storage, time/range
indexes and bounded projections/caches before promising long sessions. Preserve
source loss and recording failures separately from UI aggregation. See the
[D3 measurement proposal](d3-representative-virtual-workload.md#measurement-proposal-for-t2t4).

Next smallest implementation proposal: W3a observed-sample semantics and one
linked signal/trace cursor over existing bounded virtual application data,
before a generic ribbon, mobile client or long-duration recorder. Acceptance
must include unchanged samples, nearest raw links, known-loss breaks and the
distinction between sample points and inferred connectors. Choose the concrete
chart input/profile in that slice; do not promote the design-only preview
payload into the firmware or definition contract.

Documentation checkpoint checks: preserve desktop priority and explicit
non-claims; reuse W3/W3a/T2/T4 rather than duplicate tasks; add the separately
deferred L9; validate Markdown/local links. No UI, transport or hardware change.

## Handoff

### On-demand Settings slice — 2026-10-04

The user started the real app and still saw the old sidebar. The combined
chart/frames/control-panel design remains a mock; only the shell/palette had
been implemented. This fast-lane correction removes the rail and defaults
Settings to closed. A top Settings entry opens a separate full-width view;
Back or selecting a workspace returns to the retained document. This is not
a native menu bar or a docking implementation.

Acceptance checks before implementation:

- Settings is hidden at startup and there is no permanent utility rail.
- Top Settings opens the settings view instead of consuming document width;
  Back and workspace navigation restore the selected workspace.
- Opening/closing Settings and changing Appearance retain physical component
  identity, analysis source and issue no backend command.
- Existing H2 guard tests, frontend build, documentation and whitespace gates
  pass. Native appearance/HIL are not established by component tests.

Focused command: `npm --prefix apps/cansim-desktop run test:shell`.

Evidence: the startup regression failed on the old `true` default, then passed
with the rail removed. Shell tests exercise top entry, Back, workspace return,
retained source/physical component identity and no fake desktop calls; H2 guard
tests and frontend build pass. Native keyboard/visual and active HIL behaviour
remain unverified. No port was opened, armed or disconnected by this slice.
Branch: `codex/settings-on-demand-view`. The previous conversation preview is
not updated by this implementation; use the actual application for this change.

### Activity bar and View control trial — 2026-10-04

The user selected a VS Code-like narrow activity strip and a View menu to
enable observation panes. Preserve the current Hardware/Bench/Operate/Analysis
destinations for this checkpoint; a combined workbench remains subsequent
integration, not an implied new session. Settings sits at the bottom and is
still closed until requested. The activity highlight is neutral so green does
not spread down the whole interface.

This fast-lane presentation slice adds a local View disclosure for chart and
raw-trace visibility across the existing virtual, fake, H1 and H2 fixture
views. It must not hide H2 connection/authority, controller outcomes, separate
diagnostic concerns or command audit. Raw traces include frames and events;
hiding them hides their displayed details, not captured evidence.
Recording-inspector facts remain independent of the raw-trace toggle.
Live node monitoring is explicitly unavailable pending
W3's application-owned monitor; no invented ECU health appears.

Acceptance before implementation:

- Activity buttons have visible short labels, accessible names and selected
  state; Settings is bottom-aligned. No wide pane opens at startup.
- View toggles affect only identified charts/raw traces, keep source selection
  and visited physical components mounted, and issue no backend calls.
- Restore observation panes resets only presentation. Unsupported node
  monitoring cannot be enabled; hiding traces cannot hide H2 command audit or
  separate diagnostic/authority controls.
- Focused shell/H2 regressions, frontend build and docs pass; no native menu,
  docking, chart redesign, UI persistence, high-rate or HIL proof is implied.

Implemented checkpoint: activity navigation, bottom Settings, default-visible
chart/raw-trace controls, hidden-pane notice, Restore and Escape-to-close View.
Focused `test:shell` and `test:h2`, frontend build, `cargo xtask docs` and
`git diff --check` pass. Shell tests cover menu state, retained component
identity, no command side effects, and the JSX marker boundary across all four
fixture charts/traces. They do not run a native WebView or prove a live physical
session survives navigation. Native visual/keyboard and HIL checks remain open;
no hardware was opened, armed, transmitted to or disconnected by this slice.
Before reloading the development UI, Disarm and Disconnect physical sessions.

Latest presentation branch: `codex/activity-bar-view-menu`. Focused command:
`npm --prefix apps/cansim-desktop run test:shell`. Window detachment, chart
quality/performance and signal settings remain open, not implied by shell work.
