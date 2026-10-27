# One normal-main gateway/analyser check — 2026-10-24

User explicitly requests one logic-analyser check after normal firmware
restoration, then approves the revised plan to continue with CAPL/panels before
continuous-recording acceptance. Last operator-reported HIL is untouched:
gateway0001/ECU6, isolated500k/shared GND/termination, servo absent, same eight
probes and PulseView closed. No intervening wiring change is reported or made;
the only intervening hardware mutation is the separately approved
[normal firmware restoration](main-gateway-restoration-2026-10-24.md).
Both endpoints are present/unowned and no PulseView process is observed before
the single check. No owner terminated, reset, reflash, ECU access or motor command.

## Named scope and original evidence

Use installed normal `session-v2-guarded`, source0ef2118/app63f8d9c8. Reuse exact
receive-only observer20b18fc2 and sigrokc91957a7, with the existing bounded
supervisor: one25s/2MHz50M eight-lane acquisition, explicitfx2lafw conn1.4, no
global scan, helper launch near2host seconds/before5s. Only Discover#1/Start#99/
Stop#100;5s receive after Ready,30s hold before resource close. No campaign loop.

Original wave, source transfer log, host read/write/flush diagnostics, helper/
supervisor receipts, tool hashes and derived offline outputs are retained under
`target/cansim/main-gateway-check-20261024-934TWP/`. Saved analyser/verifier code
is reused with its input directory changed, not rebuilt from scratch. Original
scripts and old runs are not edited. Raw physical data remain uncommitted.

## Result

**PASS:** both helper and capture return0; Ready,60observed CAN frames, Stopped,
clean confirmed Stop, first faultNone, omitted records/bytes0/0. Exactly three
accepted host writes total112bytes. Diagnostics finish without truncation;
5478retained read bytes and all112write bytes equal the independent UART decode
in their respective direction, with no decoder warning/stderr.

All50M samples retained,2442completed transfer receipts, no zero-length/error/
source concerns. UART data spans approximately2.044–7.103nominal sample seconds.
GPIO25 and GPIO26 have zero edges/idle high; neither is an active progress or
crash-console lane in this normal image. Do not interpret silence there as a
watchdog/progress test. No new analogue or sample/host causality qualification.

Both endpoints are unowned afterwards; no acquisition/helper remains. Normal
firmware and wiring unchanged, user PulseView preset preserved. This verifies
one bounded paired receive run, not native-window/control/servo acceptance,
bus completeness, long-duration reliability or root-cause resolution. No repeat.

Waveform SHA256:
`0027b8585fc102f5ce1d50f8647731e2413c7d3b4b1e1aa9522bb6e35da79597`.
Next work is the approved CAPL/panel design discussion, not more diagnostic
instrumentation, packaging or another round of connection trials.
