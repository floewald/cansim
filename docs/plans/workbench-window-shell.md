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
- Operate contains interactive panels; Analysis contains charts, traces,
  inspectors and historical recordings. They must eventually be combinable.
- Navigation is a presentation choice, not a session stop or permission grant.
- Use distinct neutral surfaces for chrome, toolbar, content and controls;
  square-edged tool panes and compact controls, without cards, gradients or
  decorative warning pills. Green is restricted to brand/top workspace
  navigation, not content selections or authority. Working surfaces and
  controls are neutral grey, not green tinted.
- A collapsible left utility rail/settings pane contains application settings,
  initially Appearance. It does not duplicate Hardware or Bench configuration.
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

## Next slices

1. Validate this shell's proportions/colours with the user.
2. Chart tracer bullet: stacked signal lanes, time axis, step/linear rendering,
   shared cursor, loss breaks, scaling and light/dark readability; measure
   representative workloads before choosing a renderer.
3. Replace the legacy analysis composition with linked signal browser,
   graphics, trace and inspector over application-owned data.
4. Add selected detachable views with shared application session ownership,
   explicit source labels, close/re-dock semantics and focused lifetime tests.
5. Implement Hardware/Bench editors and reusable panels in their own slices.

## Handoff

Branch: `codex/workbench-window-shell`. Focused command:
`npm --prefix apps/cansim-desktop run test:shell`. Window detachment, chart
quality/performance and signal settings remain open, not implied by shell work.
