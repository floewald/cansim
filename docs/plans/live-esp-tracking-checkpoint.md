# Live ESP tracking checkpoint

## Outcome — 2026-10-04

Make the existing H2 live receive path understandable before redesigning the
workbench. Keep the motor decoder/panel explicitly fixture-specific; the raw
receive evidence must not depend on knowing motor IDs. This is a presentation
checkpoint, not a new transport or a generic automotive setup editor.

Initial hardware check: `hil/firmware/tools/h1ctl ports` found no supported
USB-UART device. The user subsequently connected both boards; a passive
five-second run received 60 CAN frames and one capability report, and its saved
snapshot reopened successfully. See the
[run record](../../hil/fixtures/live-esp-receive-2026-10-04.md). Native UI
verification remains open. Do not flash, Arm or transmit as part of diagnosing
receive readiness.

## Acceptance and evidence

| Acceptance | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Serial-open, capability and CAN evidence are visibly distinct. | H2 component starts connected with no capability/frames; Arm stays blocked. Capability-only report has no CAN evidence. | Real USB handshake on this run. |
| Raw CAN reception is independent of motor decoding. | An unrelated CAN ID increases retained frame count without creating motor status or a chart. Capability/controller/loss events do not count as frames. | A general signal database or node monitor. |
| Poll-delivered motor samples update the existing chart. | First and second exact-status presentation reports produce updated status/point titles through the actual component polling callback. | Decoder correctness is covered separately; native render and real CAN remain to verify. |
| Interrupted/refused intake never appears healthy merely because frames remain. | Existing interruption latch plus receive-evidence warnings; unchanged successful poll does not recover controls. | Freshness thresholds, complete capture and long-duration performance. |
| Receive presentation issues no control commands. | Fake-call log contains only polling before existing explicit lifecycle tests. Shell/H2 tests and frontend build. | Native window operation. |

No new UI timers, freshness inference, arming rules, automatic source discovery,
recording controls or firmware changes. Counts describe the bounded returned
report, not all-time capture. A device timestamp is not host wall time.

## Physical walkthrough

1. **Done:** connect both boards; identify gateway versus motor ECU with
   `h1ctl ports`. CLI receive/store/offline reopen verified without control.
2. Start the native desktop, choose Operate and the existing guarded H2 panel.
3. Connect the gateway port only. Verify capabilities, raw `0x101`/`0x102`,
   decoded actual/target and growing chart evidence without Arm.
4. Save the observed trace/diagnostic evidence if any stage fails. Regression
   tests must reproduce that failure at its actual boundary, not guess from a
   screenshot.
5. Only after receive verification, separately approve the isolated Arm/target
   test; servo output/power remains a different hardware step.

Handoff branch: `codex/live-esp-receive-evidence`. Focused command:
`npm --prefix apps/cansim-desktop run test:h2`.

## Software checkpoint evidence

The new regression failed first on the ambiguous connection label. After the
presentation change, focused H2/shell tests and frontend build pass. The tests
exercise empty/capability-only/unrelated-frame reports, two poll-delivered motor
samples, non-frame controller/loss facts, retained-history refusal and the
existing interruption latch. `cargo xtask docs` and `git diff --check` pass.
Transport, backend DTOs and firmware are unchanged; this does not fix an
unidentified hardware failure. Real USB/CAN receive and offline reopen now have
the run evidence above; native-window verification is still open.
