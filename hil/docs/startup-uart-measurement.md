# Proposed paired UART startup measurement

Purpose: distinguish malformed gateway UART output from valid UART output
changed/lost before the laptop serial reader. This is a proposed single bounded
receive-only experiment, not permission to run it, flash or reset hardware.
See the [fault tree](../../docs/plans/startup-capture-findings.md) and
[H2 procedure](h2-duplex-verification.md).
For probe-by-probe setup, PulseView settings and the paired commands, use the
[beginner walkthrough](logic-analyser-getting-started.md).
For ordered warm-attach versus fresh-start cases and the distinction between
simulation, reception and saving, use the
[startup verification checklist](startup-verification-checklist.md).

## Why the logic analyser helps

The existing analyser can potentially observe the digital UART lane independently
of the laptop serial reader. Confirm model/input ratings, capture-tool support
and reliable sampling first; the inventory's 24 MHz label alone is not proof
that capture works. Sigrok's [UART decoder](https://sigrok.org/wiki/Protocol_decoder:Uart)
supports RX/TX, baud rate, data bits, parity and stop-bit configuration.
This is not an analogue waveform, voltage-margin or CAN-reflection measurement.

Source-configured gateway signals (verify board labels before attachment):

| Probe | Gateway board pin | Meaning |
| --- | --- | --- |
| Ground | GND | Shared logic reference, not a supply lead |
| D0 | TX0 / GPIO1 | Gateway UART output going toward USB bridge/laptop |
| D1 | RX0 / GPIO3 | Host request arriving from USB bridge at gateway |

Configure two non-inverted UART decoders at **115200 baud, 8 data bits, no
parity, one stop bit, LSB first**, matching the inspected firmware. Proposed
starting sample rate: 2 MHz (~17 samples/bit); increase if decoded edges/data
are ambiguous and the verified analyser/tool can sustain it. Preserve waveform
and decoded bytes. Begin before port opening with idle/pre-trigger samples:
the [decoder guidance](https://sigrok.org/wiki/Protocol_decoder:Uart) warns that
missing the initial start bit can produce misleading first decoded bytes.

Attach probes only after checking electrical ratings and with target power off;
do not connect analyser power outputs to the board. Connect the analyser ground
to the existing isolated bench ground. **Do not attach these probes directly
to CANH/CANL or USB D+/D- for this experiment.** Keep servo disconnected/unpowered.
Do not reassign GPIO1/3 or disconnect the onboard USB bridge.

## Gated single attempt

1. Operator confirms current board roles/ports, isolated wiring, common ground,
   termination and absent actuator; voluntarily close other serial owners.
   Confirm probe installation and capture tooling before requesting the run.
2. Select a bounded waveform window (proposed: one second before and five
   seconds after opening), ensuring no dropped samples/truncated start. Use a
   new local artifact name and save tool/model/rate/channel settings.
3. Once separately authorized, start analyser capture, then one receive-only
   host diagnostic run using a new `.diag`/log destination. Never add a second
   serial reader: the analyser observes pins, not the host port.
4. Preserve the complete observed startup window, request arrival on RX0,
   TX0 bytes, host-ingress read boundaries and original host capture metadata.
   Independent clocks require alignment using request/packet byte sequences,
   not subtracting unrelated timestamps. Reject comparison if alignment or
   sample completeness is uncertain. Do not repeat until green.

The pinned macOS serial library has an input/output flush and settings
transition before our capture wrapper starts. Paired UART/host capture alone
does not time that interval. Correlating its duration would additionally need
bounded host open/syscall tracing, planned and approved separately; no hidden
driver instrumentation is implemented here.

## Interpreting the result

| Observation in a fully aligned capture | Direction, not final root cause |
| --- | --- |
| Both malformed candidates already present on TX0 | Investigate gateway/runtime output or UART electrical decoding; not a host parser invention |
| TX0 valid but matching host ingress malformed/missing bytes | Investigate the bridge/driver/open acquisition path; this alone cannot distinguish driver from bridge hardware |
| Request absent or differs on RX0 | Host write acceptance did not establish correct request arrival; investigate outbound path |
| No fault appears, start truncated, decoder framing errors or alignment uncertain | Inconclusive; do not call the historical issue repaired |

Unexpected reset claims require observed reset/control-line evidence or fresh
boot evidence. Healthy later CAN does not prove clean startup, safe authority
or actuator stop. Preserve originals locally under the
[corpus policy](../../docs/engineering/trace-corpus-policy.md); there is no
automatic original-waveform promotion, fault clearing or acceptance.
