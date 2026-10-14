# Logic analyser: first use and ESP startup investigation

This guide prepares one isolated, **servo-unpowered** UART observation. It does
not flash either ESP, repair startup or permit an automatic hardware run.
Use the [paired measurement procedure](startup-uart-measurement.md) for the
experiment's evidence boundaries and authorization.

## What are we trying to see?

The laptop received malformed bytes at startup, then valid capability and CAN
status packets. We know the decoder correctly rejects the bad bytes; we do not
know where those bytes became bad. The analyser gives us a second observation
point, at the gateway's electrical UART pins rather than inside the Mac reader.

```text
ECU ── CAN ── gateway ESP ── UART TX0/RX0 ── USB bridge ── Mac reader
                               │                            │
                         analyser waveform             Cansim .diag
```

We compare the **same byte sequences** in those two observations. This is not
two software readers competing for one serial port. The analyser only observes
pins. A matching controller/CAN response is a different claim from clean UART
startup, and neither is measured servo motion.

## 1. Prepare the Mac — no hardware needed

The sibling `pulseview` repository at commit
`af02198741b4e57c9f9b796bd5e6c0f2ae9f2f2b` now builds natively on this ARM64
Mac with sigrok-cli, decoder libraries and FX2 firmware files prepared locally.
Generated UART decoding and `.sr` save/reopen pass; real analyser capture has
not been tested. See the [installation and checks](sigrok-macos-setup.md).

From the Cansim repository root, this command checks executable locations only:

```sh
bash hil/host/analyser-tools check
```

It automatically finds this Mac's `target/cansim/sigrok-prefix/bin/` build.
Exit 1 with `PulseView: unavailable` means that build/PATH tool is missing.
A located executable is not proof of working UART decoding or real capture.
`sigrok-cli` is useful for later offline automation but optional for this GUI
walkthrough. For a local build not on PATH, point to the exact binary:

```sh
export CANSIM_PULSEVIEW="/absolute/path/to/verified/pulseview"
bash hil/host/analyser-tools check
```

Do not paste that placeholder unchanged. The helper's flags are checked against
the source revision above; a different build requires checking its supported
options before use. Do not bypass macOS security settings to run an unknown
download. [Sigrok's Mac build page](https://sigrok.org/wiki/Mac_OS_X) gives
upstream context, but its dependency names/recipes must be checked against the
actual checkout. The local source build is complete, not a verified download
or portable app bundle. Native desktop rendering and physical capture still
need operator checks. Do not delete the local prefix with `cargo clean` before
the experiment.

Practice with generated input:

```sh
bash hil/host/analyser-tools demo
```

This explicitly skips global discovery and previous-session restoration.
Select a small sample count, click **Run**, try zooming/cursors, save a practice
`.sr` file and reopen it. The demo waveforms are synthetic and need not contain
valid UART traffic. Check that **UART** is available in the decoder selector;
absence means the decoder build/runtime paths need fixing before the real test.
Do not change the device to the physical analyser during this practice.

## 2. Check the analyser and connect three probes — at home

The [reported product](https://www.roboter-bausatz.de/p/usb-logic-analyzer-24mhz-8ch)
has eight channels and a 24 MHz maximum sampling label. Its **5 V USB supply**
does not establish the safe voltage range or switching threshold of its inputs.
Confirm the actual unit's input ratings support the ESP32's 3.3 V logic, and
identify its driver from actual model/chip/USB information. `fx2lafw` is a
candidate for many similar devices, not an established identity for this unit.

With ESP and actuator power off, inspect the labelled analyser/header pins and
clip the leads as follows. Ignore wire colours; use the actual pin labels.

| Analyser connection | Gateway ESP pin | We will call it |
| --- | --- | --- |
| GND | GND on the shared isolated bench | Logic reference |
| D0 / channel 0 | TX0 / GPIO1 | Gateway → host |
| D1 / channel 1 | RX0 / GPIO3 | Host → gateway |

These are the **gateway** ESP pins, not the ECU board. Keep its existing USB
connection and CAN wiring intact; do not reassign GPIO1/3 in firmware.
The analyser needs no supply lead connected to the ESP. Leave any VCC/CLK or
unidentified lead unused; verify GND rather than guessing it from header position.
Never attach these probes to CANH/CANL, USB D+/D−, a motor supply or mains.
Do not use this non-isolated arrangement on a vehicle/company bus.

Keep the servo disconnected and unpowered throughout. Confirm historical
gateway `0001` / ECU `6` roles, isolated wiring, shared ground, termination and
serial ownership afresh. Do not stop another app's serial owner forcibly.

## 3. Select the analyser and capture settings

For a reusable four-channel UART/CAN configuration, use the
[versioned preset and restore checklist](../config/pulseview/README.md).
It targets a freshly selected fx2lafw device's `D0`..`D7` channels; a recording-derived
setup may use incompatible internal names. The `.pvs` does not restore a USB
connection, sample rate or sample count. Save current evidence before changing
device, and do not repeatedly restore into a session with existing decoders.

After that preflight and explicit approval to discover the analyser:

```sh
bash hil/host/analyser-tools empty
```

In PulseView choose **Connect to Device**, select the verified driver and USB
interface, then **Scan** and select the observed device. Discovery is not always
passive: an FX2 driver may upload runtime firmware to the analyser. Do not scan
all drivers or use an ESP serial endpoint as the analyser connection.

Enable D0 and D1, label them as in the table, disable the other channels. Start
at **2 MHz** (2,000,000 samples/second): about 17 samples per 115200-baud bit.
Set **20,000,000 samples**, giving a proposed **10-second** acquisition window
with time to switch to the terminal. The count is per capture, not multiplied
by enabled channels. Verify the accepted sample count/rate and displayed total
duration; if those values are refused, agree a revised bounded window first.
Do not choose continuous/unbounded capture or jump straight to 24 MHz.

For this first experiment use **no trigger**. Confirm the capture actually
starts when Run is pressed. Starting at the first edge can omit idle/start-bit
context unless pretrigger is verified; missing that bit can make decoder
startup bytes misleading. See [Sigrok UART guidance](https://sigrok.org/wiki/Protocol_decoder:Uart).

Add two UART decoder rows, configuring channel assignment explicitly:

| Setting | Both decoders |
| --- | --- |
| Assigned channel | D0 for Gateway → host; D1 for Host → gateway |
| Baud | 115200 |
| Data / parity / stop | 8 bits / none / 1 bit |
| Bit order / inversion | LSB first / not inverted |
| Display | Hexadecimal bytes, not ASCII text |

One row can use only the decoder's RX input, assigned to its selected channel;
the row label defines direction. RX/TX names in a decoder are not proof of the
ESP's pin direction. Do not rely on automatic signal-name matching.

## 4. Perform one paired run — only after separate approval

Build the host bench **before** the measurement, without opening hardware:

```sh
cargo build --locked -p cansim-esp32-serial --example h2-duplex-bench
mkdir -p target/cansim
```

Prepare a new output directory so earlier evidence cannot be overwritten:

```sh
capture_dir=$(mktemp -d "$PWD/target/cansim/uart-startup-XXXXXX")
printf 'Save analyser waveform and notes here: %s\n' "$capture_dir"
```

Keep that terminal open. Do not execute the command below until the operator
preflight and this single receive-only run are approved. Confirm the current
gateway endpoint; change the example only to the confirmed gateway port.

1. Power the already configured isolated ESP bench; leave the servo off. Wait
   until its startup/boot interval is over. This experiment is host attachment
   to an already-running gateway, not a deliberate reset/reboot test.
2. In PulseView click **Run**, verify acquisition is advancing, and allow at
   least one second of samples before opening the host port.
3. In the prepared terminal execute this receive-only command once, while at
   least five seconds of analyser acquisition remain:

```sh
target/debug/examples/h2-duplex-bench \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 5 --diagnostics "$capture_dir/host.diag" \
  > "$capture_dir/host.log" 2>&1
```

The prebuilt binary avoids compiler startup eating the measurement window.
The bench sends capability requests only, not Arm/target/CAN control.
Do not run another serial monitor. A failed run is evidence: keep it, do not
reconnect/reset or repeat until the preferred outcome appears. A short/late
analyser window is an inconclusive capture, not proof the startup is healthy.

After acquisition ends, save **the full capture**, not only the visible zoom
range, as `waveform.sr` inside the printed directory. Reopen it with a no-scan
session and verify both channels/start/end are present. Export each UART row's
decoded bytes/annotations separately if the built version supports it; preserve
decoder warnings and the native waveform even if exporting fails. Record the
tool/library/source versions, driver/device identity, rate/count, pin mapping,
firmware identities and original-byte run result in a small `notes.md` there.
Screenshots help discussion but cannot replace original data.

## 5. Read the result together

For a real screenshot, bit-by-bit explanation, source-code tour and repeatable
offline inspection, see the [UART capture learning walkthrough](../../docs/learning/uart-capture-walkthrough.md).
Its single successful UART exchange does not close the startup investigation
or prove ECU/CAN status acceptance.

UART idle is normally high. At this baud one bit lasts about **8.68 µs**, and an
8N1 byte occupies roughly **86.8 µs**. Zoom into a byte to see the falling start
bit, eight data bits and high stop bit. A decoder framing warning concerns that
UART framing; Cansim's malformed COBS warning concerns the byte-packet encoding.
They are different faults, and the binary stream is not human-readable text.

Locate the host capability request on D1 and the matching packet bytes on D0
and in `host.diag`. Align by byte sequences, not timestamps from different
clocks. Reused request IDs mean a same-ID reply alone is not causal proof.
Search for `04 00 08 00` as a known incident pattern, but do not assume every
new failure must have that pattern or match an arbitrary repeated byte sequence.

| Aligned observation | What it tells us |
| --- | --- |
| Bad bytes already appear on gateway TX0 | Look at gateway/runtime output or UART decoding/electrical integrity |
| Pin bytes valid, corresponding host bytes damaged/missing | Narrow to USB bridge/driver/open acquisition, not the CAN parser |
| Host request differs/never appears on gateway RX0 | Host API success did not establish request delivery |
| No failure, ambiguous decode, missing beginning/end or uncertain alignment | Inconclusive for the historical fault; do not call it repaired |

This digital tool does not measure CAN voltage margins/reflections, and pin
capture alone cannot distinguish a USB bridge defect from a Mac driver problem
or time the serial-open settings transition. Keep the originals ignored/local;
fixture promotion requires explicit approval under the
[corpus policy](../../docs/engineering/trace-corpus-policy.md).

After the startup investigation and clean CAN control acceptance, we can
separately bring up the supplied servo using its
[power/neutral-first preflight](servo-actuator-preflight.md).

References checked 2026-10-11: [PulseView manual](https://sigrok.org/doc/pulseview/unstable/manual.html),
[Mac build guide](https://sigrok.org/wiki/Mac_OS_X),
[UART decoder](https://sigrok.org/wiki/Protocol_decoder:Uart),
[FX2 firmware/driver context](https://sigrok.org/wiki/Fx2lafw).
