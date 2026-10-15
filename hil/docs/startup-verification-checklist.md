# Startup verification — operator checklist

Prepared 2026-10-15. Documentation only: no hardware attempt, firmware repair
or Start/Stop policy change. Follow the [paired procedure](startup-uart-measurement.md)
and [safety contract](../../docs/safety/physical-bus-and-automation.md).
Run only the selected, separately authorized case when at the bench.

## What starts, and what do we expect?

- **Host:** Cansim on the laptop. **Gateway:** the USB/UART-to-CAN ESP.
  **ECU:** the other ESP, which sends its own periodic CAN messages.
- **Simulation Start** runs Cansim-owned simulated behaviour. It does not
  stop/start an independently powered physical ECU by itself.
- **Live reception / measurement** receives bus evidence. It can be useful
  without simulated ECUs running.
- **Recording Start** saves evidence. Saving and live display need not start
  together. The current passive CLI combines finite reception and recording;
  this is not a completed generic desktop Start/Stop contract.

We do not promise retroactive history of frames sent before capture starts.
The analyser deliberately begins earlier for diagnosis; those earlier samples
are not automatically part of the Cansim recording. Port open, capability
handshake, recording creation and first CAN reception are separate boundaries.
The future user-facing Start contract must make capture readiness and uncertain
startup intervals explicit; this document does not implement that contract.

The latest saved run has one `EventBeforeCapabilities` concern, then capability
and a continuous gateway sequence. A fresh host cannot admit an early event as
a CAN observation until it has correlated scope. Source inspection supports a
possible warm-reconnect mechanism: an active gateway need not return to its
disconnected state just because the laptop closes its port. This is not proof
of the exact original event, complete startup retention, or the cause of older
malformed-byte incidents. See the [existing analysis](../../docs/plans/uart-capture-learning.md#passive-recording-and-reconnect-check--2026-10-14).

## Preflight for each selected case

- [ ] Confirm current roles/ports and firmware identity; historical gateway
  `0001` / ECU `6` are not fresh identification.
- [ ] Confirm isolated wiring, shared ground, termination and servo absent /
  unpowered. Measure resistance only with boards unpowered.
- [ ] Close other serial owners voluntarily; never add a second serial reader.
- [ ] Check probe placement/input ratings with ESP power off before changing
  clips. No analyser supply or logic probe directly on CANH/CANL.
- [ ] Check the [working preset](../config/pulseview/README.md): CH1/D0 gateway
  TX0, CH2/D1 gateway RX0, CH3/D2 ECU CTX, CH4/D3 gateway CRX. UART 115200 8N1,
  non-inverted; CAN decoder on CRX at 500000 bit/s. CTX is not the full bus.
- [ ] Set acquisition manually: proposed 8 MHz, 160 M samples = 20 seconds,
  no trigger. Record actual duration/truncation; setup does not restore these.
- [ ] Build before capture; prepare a fresh artifact directory and the
  [single-owner five-second diagnostic command](logic-analyser-getting-started.md#4-perform-one-paired-run--only-after-separate-approval).
  Do not also start the recording CLI or UI serial connection.
- [ ] Agree one receive-only attempt. No Arm, target, reflash, automatic reset
  or repeat-until-green. Preserve `.diag`, `.log`, full `waveform.sr`, setup,
  exit status and notes together, including failures.

## A — fresh host attaches to an already-running gateway

**Do not press Reset.** Already-running refers to the gateway, not the laptop
process. Powered does not itself prove an active gateway protocol session.

1. Leave gateway and ECU powered; let boot finish. Record whether a previous
   host session activated the gateway. If unknown, say unknown; do not add an
   undocumented activation run to manufacture that condition.
2. Keep Cansim's serial session closed. Start the analyser; verify acquisition
   advances for at least one second before opening serial.
3. Start one five-second receive-only host diagnostic session. Do not reset,
   unplug or reconnect either ESP during this attempt.
4. Allow ordinary bounded shutdown and preserve evidence, including faults.
   Save the whole waveform, not just the visible zoom range.
5. Check that request, reply and host window are covered. Missing start/end or
   ambiguous alignment is inconclusive. If port opening unexpectedly reboots
   the gateway, classify it separately rather than calling it a warm attach.

## B — fresh gateway startup, plan separately after A

The gateway **EN/Reset** button belongs here, not in A. Gateway reset and ECU
reset are different interventions; leave ECU state fixed for the comparison.

1. Review A first, then select exactly one intervention: gateway Reset or
   power cycle. Agree the host-open order and bounded capture window beforehand.
2. Start analyser capture before the intervention, then perform only that
   intervention. Record its time and any USB re-enumeration; reconfirm the port
   if changed before opening serial.
3. Run the separately agreed receive-only host session and preserve failures.
   This is not an instruction to reset a connected session and auto-reconnect.
   Reset during an established session is a third, fault-injection case.

## Compare, reproduce, repair

1. Compare ECU CTX, gateway CRX, gateway UART bytes and original host `.diag`
   read/write boundaries. Align independent clocks by identifiable traffic,
   not timestamp subtraction. Check decoder warnings and capture bounds first.
2. Distinguish pre-capture traffic, valid pre-handshake events, malformed
   framing, explicit loss and later recording/UI omissions. A continuous later
   gateway sequence does not account for all earlier CAN wire frames. The
   host wrapper also starts after serial-open settings/flush, leaving that
   earlier interval outside its observation.
3. Reproduce the demonstrated mechanism in the existing lowest-layer tests,
   including a valid near miss, before production changes. JSON recording
   summaries help navigate evidence; they do not contain original UART bytes.
4. Make the smallest justified repair without hiding warnings or weakening
   Arm guards. Then plan a newly authorized repeat of the named HIL case.
   Distinguish handling verified, mitigation and root cause resolved.

Stop on unexpected wiring/controller/authority faults. Otherwise stop after
the selected bounded capture and analyse it, rather than accumulating resets.
Result update, 2026-10-15: one [paired warm-attach baseline](../fixtures/warm-attach-cli-2026-10-15.md)
completed cleanly, without reproducing the startup fault. Case B remains pending;
do not repeat A until a preferred failure appears or call the old issue fixed.
