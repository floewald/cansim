# Workspace analyser check — 2026-10-25

## Scope and preflight

The user explicitly confirms unchanged gateway0001/ECU6, isolated500k CAN,
shared GND/termination, servo disconnected and unpowered, same eight probes,
and PulseView closed for one25-second analyser capture around one receive-only
gateway opening. No Arm, motor command, reset, ESP flash, ECU access or retry.
Both serial endpoints are unowned before and after the run; no owner is killed.

Execution head is `c2ee1a8` on `codex/servo-workspace-demo`, with no tracked
changes. The prepared wrapper's `source_head:1c1422f` names its preparation
checkpoint, not the execution head. Installed gateway identity remains the
last restored normal-main image, source0ef2118/app63f8d9c8; it is not reread or
reflashed. ECU6 is unchanged. GPIO25/26 have no diagnostic witness semantics
in this normal image.

Acceptance checks: retain the original acquisition and supervisor receipts;
distinguish acquisition from a completed gateway opening; report reset evidence
only within the measured window; leave resources closed and perform no retry.

## Actual result — passive capture only, opening not performed

Executed once:

```text
python3 target/cansim/watchdog-check-20261025-7y5eI0/check_once.py --approved-single-rx-check
```

The supervisor refuses the opening at2.002host seconds (`source_fault:true`).
No helper is launched, no gateway serial endpoint is opened, and no Discover,
Start or Stop request is sent. The analyser finishes with return0; the wrapper
returns1 because the required helper completion receipt is absent. This is
**not a passing paired receive/handshake check**.

The saved supervisor classifies any log text containing `failed` as a source
fault. Sigrok first cannot find its FX2 firmware in the user search directory,
then successfully opens the same filename from the prepared sigrok prefix,
uploads it and reacquires the analyser. This normal search-path fallback is
the demonstrated false-positive trigger. The analyser only reopens at about
2.035log seconds, after the supervisor has already refused. Do not change the
historical logs or label this a gateway/ESP failure. Normal analyser RAM-firmware
initialisation is not an ESP firmware flash or ESP reset.

Offline-only reuse of the saved analyser confirms:

- All50M samples retained at nominal2MHz:25seconds, eight named lanes.
- 2442completed nonzero transfers; zero non-completed or zero-length transfers.
- The only reported concern is the unsuccessful first firmware search path;
  the following log lines document successful fallback and upload.
- EN and GPIO0 remain digitally high with zero transitions. UART TX/RX each
  have zero edges: no UART boot/reset/watchdog output is observed.
- CTX has600edges and CRX13214edges. These are digital activity observations,
  not decoded CAN-frame counts, physical-bus completeness or servo evidence.
- GPIO25/26 remain high with zero edges; silence is not task-progress proof.

No watchdog/reset evidence is observed in this passive window. Because there
was no serial opening, this does not test the requested opening-triggered fault,
prove its absence or close incident#86. No analogue voltage or timing-causality
claim is made. No further physical run is performed.

## Evidence and next step

Original waveform, analyser log, parent receipts, empty opening stdout/stderr,
invocation/tool manifests and derived `analysis.json` remain local under
`target/cansim/watchdog-check-20261025-7y5eI0/`. Existing scripts and earlier runs
are unchanged. No paired-byte verifier is run without a serial opening.

Waveform SHA256:
`d18fcd14101c4a4d95fb1f3f9a0500c87a6b0c555ebb1fd873b62fa4861e7428`.

Before another approved paired check, prepare an offline regression for the
successful firmware-search fallback versus an actual acquisition failure, and
repair the bounded readiness classifier without allowing genuine transfer errors
or missed deadlines. That tooling repair and any new physical opening are not
performed by this receipt. Product/servo HIL acceptance remains pending; the
separately recorded native form walkthrough is unaffected.

## Offline readiness repair

The subsequent user request authorizes the classifier repair, not a new physical
run. Related checkpoint stays on `codex/servo-workspace-demo`, starting from
`ec186bc`; no ESP firmware/product/runtime code changes. Versioned
`hil/host/analyser_readiness.py` and `analyser_opening_gate.py` prepare the repaired
decision and actual one-shot consumer without editing saved originals.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Completed startup fallback may qualify | Red-first fallback test fails with old substring rule, passes with matching open/upload; unresolved/wrong-file/permission-denied cases cannot qualify | Physical capture/startup success |
| Real faults and deadlines remain refusal | Non-completed/zero/malformed transfers, generic errors, post-data search failure, exited capture and parsing past5s | Historical watchdog cause |
| Supervisor uses the actual classifier once | Fake-process/time composition launches one exact RX helper only after readiness; busy owner, attempt reuse, capture deadline and uncertain helper covered | New paired HIL run or byte match |

Final focused gate:13offline Python tests pass. One targeted read-only adversarial
review of classifier, supervisor and tests reports no P1/P2 findings. No live tool
or serial device is executed by tests/review. Markdown/diff validation passes.

Offline replay of this run's original log prefixes gives Wait at2.0log seconds
(no transfer receipts), Ready at2.5(44clean receipts) and Refuse beyond5seconds.
Those are classifier inputs, **not** host/sample clock-alignment evidence or a
claim that the old physical attempt actually opened. Original receipt still
records no opening and remains failed/incomplete for its paired acceptance.

Next physical use needs fresh operator preflight and a new one-shot wrapper
recording these source hashes. Its final source check must classify retained
raw concerns rather than reuse the old verifier's empty-concern assertion;
all sample/transfer/byte/Stop checks remain required. No wrapper execution,
gateway opening, retry, reset, flash, Arm or motion occurred in this repair.

## Paired wrapper and final verification preparation

The user notes that the watchdog has not been captured again and asks to
continue. This follow-on is software preparation only, starting at `7b9b735`
on the same demo branch; no fresh physical permission is inferred. The watchdog
is not newly observed, reproduced or declared fixed by this work.

`hil/host/paired_analyser_check.py` connects the existing repaired supervisor to
`analyser_pair_verification.py`. It records the actual execution revision,
tracked dirtiness and source hashes, requires a fresh ignored output directory
and explicit invocation flag, and reports failure without retry. Final source
assessment shares the classifier but has no opening-clock/liveness claim.
Raw concerns remain alongside that assessment, not rewritten out of originals.

| Acceptance claim | Evidence / near miss | Not established |
| --- | --- | --- |
| Valid fallback may pass final verification without warning erasure | Red-first source test and typed assessment retaining unchanged original concerns; actual-log error refuses even with an empty concern projection | New physical opening |
| Original paired checks remain mandatory | Full sample/rate/transfer, helper completion, exact requests, Stop/omissions, original bytes and both UART-lane comparison tests; warning/mismatch refuses | Watchdog root cause or long-run reliability |
| Wrapper composes real verification once | Fake physical boundary plus actual wrapper/classifier/verifier; reused output and changed saved-source identity refuse | Hardware ownership/reception on a new run |
| Saved metadata checks cannot vanish under optimization | Review P2: child inherited PYTHONOPTIMIZE could disable assertions. Real Python subprocess regression fails before forcing child optimization0, passes after | General safety of arbitrary scripts |

Final focused suite:24tests pass normally and under `PYTHONOPTIMIZE=1`, with no
hardware or saved physical artifacts required. One targeted adversarial review
has its P2 fixed and closed; no remaining P1/P2 findings. Documentation/diff
checks pass. Product runtime, ESP firmware and previous raw evidence are unchanged.

Additional **historical offline replay**, not a new capture: the new verifier
reads the original successful `main-gateway-check-20261024-934TWP` pair and uses
the prepared sigrok CLI with `--dont-scan -i` only. Both lanes match all5478read
and112write bytes;60frames and confirmed Stop remain verified. Derived outputs
are new files under `target/cansim/paired-verifier-replay-20261025-KHrzGw/`;
originals are not modified. The passive-only25October attempt is correctly
refused for missing helper-launch evidence, before any decoder invocation.

The [host guide](../host/README.md#prepared-single-paired-check) records the exact
opt-in command and pending fresh bench confirmation. No capture, serial open,
reset, flash, Arm or motion occurs during this preparation. After one separately
authorized check, return to workspace/servo and recording acceptance rather than
restarting an open-ended diagnostic campaign.
