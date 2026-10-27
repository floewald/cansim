# Opening deadline with operator-observed GPIO26 loss, no analyser — 2026-10-25

## Named question and current setup

After the adversarial review, replace the proposed three-per-condition campaign
with one behaviour-only observation: can the communication failure and loss of
the GPIO26 task witness occur without an attached logic analyser? This is not
a repeat of the fully observed historical UART/CAN mechanism or an EN-cause
experiment. No precise physical timing claim or new source-clock gate.

Operator removes all analyser signals and ground with both ESPs unplugged,
leaves CAN/shared ground untouched, then reports gateway0001/ECU6. Scope first
moves to3V3, then toGPIO26/GND; a new-boot/setup boundary is acknowledged, not
silently compared with the earlier warm baseline. Servo remains disconnected
and unpowered; PulseView closed. Latest operator report confirms no intervening
change. No need to re-ask those unchanged facts. Gateway image basis remains
the [verified diagnostic redeployment](task-witness-redeployment-2026-10-25.md),
sourcece68040/app42d26756, plus no later flash reported; no new readback.

The supplied2.968s video shows the scope updating in AUTO/DC/1V/div/20ms/div,
with high/low widths approximately110ms. It is before the opening, not a
continuous through-event recording. Operator freshly confirms it is still
toggling, then replies "watchting it" to the explicit single-opening prompt.
Video retention is optional for this coarse operator-observed procedure.

## One physical action and host evidence

Source HEADf6e969d, tracked-clean, user PulseView preset untouched. Both device
nodes exist and are unowned; no independent acquisition/helper/flasher is
reported. The exact saved receive-only observer SHA25620b18fc2 matches.
One create-new local evidence root records the scoped permission, current
setup, exact helper/source identity, command and monotonic parent receipts.

Invoke the existing helper once on gateway0001, isolated-bench and
servo-disconnected flags,5s receive window and bounded original-I/O export.
No analyser acquisition, ECU access, reset, flash, Arm, target or Disarm.
Its three bounded Discover retransmissions occur inside this one opening;
there is no second opening or attempt to recover until a pass.

The helper fails at1.660208helper-host seconds with capture-control reply
deadline/device boundary unconfirmed, zero received frames and unconfirmed
Stop. No Start/Stop follows failed discovery. Original diagnostics finish
untruncated:35events,48bytes, three accepted16byte writes and flushes,29read
timeouts and zero received bytes. Host acceptance does not establish UART-pin
delivery. The documented resource hold completes: close-enter30.001029s,
close-return30.058063s, process exit1. Both endpoints are unowned afterward;
no owner killed and no recovery action performed.

## Operator observation and original photo

During this invocation the operator reports "now its completely ow". Asked
whether this means steady LOW/no toggling starting during opening, the operator
explicitly confirms "Yes—steady LOW; stopped during the opening". A supplied
photo shows Running/AUTO/DC/1V/div/20ms/div and a trace near the zero marker,
not an intentional HOLD display. Operator subsequently reports "and its still
low". No button/probe action is requested; retain the failed state.

This supports operator-observed loss of the task-witness signal from a
previously toggling state during the one opening. It does not identify an exact
edge time or prove CPU stall: reset/startup, disabled/failed observer, GPIO/
contact/reference effects and execution failure have not been discriminated.
There is no current EN, BOOT,3V3, console25, UART-wire, CAN ACK or USB-control
capture, and no watchdog/reset signature. Do not substitute the prior normal
image's wire/ACK observations for this run's missing channels.

## Result and next boundary

### Retained-state DC voltage check

After a separately requested live DC-voltage check (no reset, rewire or serial
opening), operator reports EN-to-GND3.36V and3V3-to-GND3.36V. Meter reference is
the gateway board GND, also connected to scope GND. Operator confirms GPIO26
still does not toggle and the scope still shows LOW. No recovery is reported
when the meter touches EN.

These readings argue against EN being held low or a sustained3V3-rail collapse
at measurement time. They cannot exclude an earlier short supply/EN transient
or an internal watchdog/reset/boot event. The witness is called after each
returned application step/delay regardless of ordinary Source-fault state;
its absence is not explained merely by a normal returned protocol rejection.
Blocked execution, reset followed by failure to resume the loop, and witness/
observation failure remain distinct unknowns. No new CPU-state/reset evidence
has been obtained. No additional physical action is authorized by these readings.

The same host deadline symptom and reported progress-signal loss occur with
the analyser entirely disconnected. An attached analyser is therefore not
necessary for these observed symptoms. This does not prove it never affected
earlier EN waveforms, that the scope has no influence, or that this run has the
identical full historical UART/CAN failure mechanism. It also demonstrates that
the diagnostic-image success did not establish a permanent mitigation.

Stop after this one opening. Diagnostic firmware remains installed, ECU/CAN
wiring unchanged, analyser removed and scopeGPIO26 still showing LOW. Do not
reconnect/reset/reflash, move probes or erase this state automatically. The
next useful discriminator is reset/boot versus blocked execution evidence,
using the existing diagnostic console and/or narrowly scoped internal progress
observation. The static EN/power check above is completed, not a reason for
another identical opening. Internal crash breadcrumbs or DTR/RTS observation
remain separately scoped options, not speculative fixes authorized by this finding.

## Retention

Raw local root `target/cansim/no-analyser-gpio26-20261025-dm41ap6v/` retains
manifest, parent/helper logs, original I/O, copied pre-event movie, post-event
photo and the exact operator observation. No raw trace/photo/movie committed.

- Host diagnostics SHA256 `ca2c93f045ff5f4b172590ae8861563a95d56e48da19cded20ad2071fb4e1a58`.
- Helper stdout SHA256 `2bac005db8e759b982f007558158bbf33fe5ec1e95f016dadfbe186ff70ebe73`.
- Post-event photo SHA256 `f0987c3e917a353b90e1881e09a4f004f6f23aa61652848d1388eea81b7e410c`.
- Pre-event movie SHA256 `ce4aef689dd1adc84f2cf19ce3ed7ed9669813c326371f94392f251874b3c660`.
