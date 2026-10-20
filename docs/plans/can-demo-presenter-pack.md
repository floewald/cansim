# CAN demo presenter pack

Base`3d22f075e8553b80e143b80b59b0708499ae2641`, branch
`codex/can-demo-presenter-pack`. User requested remote preparation and a short
presentation explaining data transmission, expected results and live analyser
observation. Documentation/presentation only; no source, GUI or hardware action.

## Acceptance

- Short editable deck plus versioned presenter checklist/source notes, aimed at
  a5–7 minute technical walkthrough. Baseline receives and records ECU telemetry;
  no Arm, target, reset, flash or actuator demonstration.
- Explain actual ECU payload generation/TWAI submission, gateway forwarding and
  Cansim storage. Nominal periods, payload example and current native button
  labels agree with source. Configured source is not deployed-image proof.
- Correct gateway probe mapping, independent clocks and ACK/CRC limitations.
  Clearly label the historical UART screenshot and all saved-capture fallback.
- Current operator preflight, bounded acquisition, Stop/resource/file closure
  and reopen evidence remain distinct. An unexpected failure preserves evidence;
  no retry-until-green or incident#86 closure.

Verify source anchors and all slides visually, then Markdown/diff/source-builder
syntax checks. No unchanged runtime tests or hardware capture. One focused
read-only factual/procedure review covers role/pin/direction and evidence claims.
Generated deck/previews remain ignored under docs/generated and target; source
notes and presenter checklist are versioned. No original waveforms are promoted.

## Checkpoint

Remote preparation complete. The live artifact canvas failed to retain its
draft, so the final deliverable is a local editable PowerPoint with8 slides,
native tables and speaker notes. Canonical content is in
[deck.json](../presentations/can-demo/deck.json), with the
[renderer](../presentations/can-demo/render.mjs) and
[presenter checklist](../user-guide/live-can-demo.md).

Local output: `docs/generated/cansim-live-can-demo-2026-10-20.pptx`,157372 bytes,
SHA-256`203da1b554b0810b3f3b489d73dcf77c89b14651860b417e48c7f2418a2fc1a6`.
Private previews/validation receipt live under
`target/cansim/demo-presenter-pack/build/`. Final file equals the rendered draft
byte-for-byte. All8 slides inspected at full size. Package/layout/font/native
table and first-party import checks PASS. No native PowerPoint application
inspection is claimed. Font choices are design choices, not user requirements.

One focused read-only factual/procedure review PASS, no material findings:
ECU generation/submission, gateway pins/directions, nominal timing/payload,
native Stop/Close/Finish/Reopen and evidence limits. `node --check` on the
renderer and Markdown/diff checks PASS. No runtime tests rerun for this docs/
presentation-only slice. No original capture promoted or hardware opened.
Native/HIL execution waits for fresh operator confirmation. Panels/CAPL-style
discussion follows the demo. Verify integration/main sync before new work.

## Deferred image follow-up — 2026-10-20

User requested keeping the CAN screenshot on the to-do list. Documentation-only
follow-up on `codex/demo-can-image-todo`, base`79c239a`: the presenter checklist
now names the pending image, provenance and evidence limits. Acceptance: keep
the task unchecked, preserve the existing deck and make no new hardware claim.
Validate Markdown links and whitespace; no runtime or presentation rebuild.
