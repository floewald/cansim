# Live CAN demo — presenter checklist

A 5–7 minute walkthrough: explain where ECU telemetry comes from, observe one
bounded live capture in PulseView/Cansim, then reopen the saved evidence.
This baseline receives and records. It includes **no Arm, target, reset, flash
or actuator operation**. Remote preparation is complete only when the deck and
checklist are ready; physical/native acceptance still needs the operator.

Editable deck content and speaker notes live in
[deck.json](../presentations/can-demo/deck.json). The generated PowerPoint is a
local deliverable under `docs/generated/`, not a new tracked binary or capture.
The [render source](../presentations/can-demo/render.mjs) uses the bundled
presentation runtime. No software, byte-format or firmware change is required
for this presentation.

The updated deck also includes a separate software-only Python config/panel
example. Use the [panel quickstart](python-panel-quickstart.md) for those slides:
trusted generation, native validation, then Bench Start/preset/Advance/Stop.
That example needs no hardware and its in-memory trace is not a saved recording.

## 1. Opening explanation — about 90 seconds

Suggested wording:

> The ECU creates status frames on its own schedule. CAN carries those frames
> to the gateway. The gateway wraps its observations into binary UART packets
> for the laptop. Cansim checks the session and packet, displays recent data
> and records the original evidence. The analyser observes the gateway's pins
> independently of the laptop's serial reader.

The ECU can already publish CAN before Cansim connects. Host Start/Ready defines
the host's admitted capture boundary, not the beginning of all physical traffic.
Opening a port/starting capture does not grant motor-command permission.

### Where to point in the code

| Stop in the tour | What to show |
| --- | --- |
| [ECU scheduler](../../hil/firmware/h1-motor-ecu/main/app_main.c), `advance_due_ticks` | A due10ms fixture tick calls the ECU model and `publish_if_due`. Late ticks can be skipped; these are nominal periods. |
| [Payload/model](../../hil/firmware/h1-portable-cores/src/motor_ecu.c), `h1_make_status` and `h1_motor_ecu_tick_10ms` | Actual/target bytes, flags and counters; publication intent every10/50 ticks. |
| [CAN platform adapter](../../hil/firmware/h1-motor-ecu/main/h1_motor_twai_espidf.c), `h1_motor_twai_publish_fixed_output` | Converts the validated fixed frame into an SDK message and calls `twai_transmit(&message, 0)`. The controller produces CAN bit timing. |
| [Gateway forwarding](../../hil/firmware/h1-gateway/main/h1_gateway_guarded_v2_espidf.c), `h1_gateway_guarded_v2_step_diagnosed` | Reads CAN observations, admits them through the scoped runtime and flushes output over UART. |
| [Host intake](../../crates/cansim-application/src/session_v2_rx.rs) and [background owner](../../crates/cansim-application/src/session_v2_guarded_background.rs) | One source serves bounded display and optional recording, independently of required audit. |

This is a source tour, not independent proof of the deployed images. Keep the
demo's actual app revision and observed firmware/profile evidence in its notes.

## 2. Expected traffic — about 45 seconds

The [fixture constants](../../hil/firmware/h1-portable-cores/include/h1/motor_ecu.h)
define standard Classic CAN data frames:

| ID | Length | Nominal period | Fields |
| --- | --- | --- | --- |
| `0x101` | 8 bytes | 100ms | Little-endian actual position, little-endian target, flags, status counter, fixed rate, reserved byte. |
| `0x102` | 2 bytes | 500ms | `01` and heartbeat counter. |

Constructed example for freshly initialized internal state:
`00 00 00 00 04 nn 64 00`. `nn` changes modulo256. The position can stay flat
while frames and counters continue. This example is **not a promised live
payload**: retained runtime state can differ. These positions are model state,
not measured shaft feedback. No command is needed to show periodic telemetry.

## 3. Operator preflight — before the audience demo

Confirm afresh: board roles/endpoints and selected matching profile, isolated
Classic500k target, intact shared GND/termination, actuator absent/unpowered,
analyser reference/ratings and probe placement, free serial ownership and
available output space. Historical gateway`0001`/ECU`6` are clues, not current
identity or authority. Do not terminate another reader or change wiring remotely.
Attach/change probes with all affected devices unpowered under the
[safety procedure](../safety/physical-bus-and-automation.md).

Use the native Tauri app, not browser preview, and its measurement toolbar in
Operate. A stale native process/build needs checking before
the demo. Existing H1/v1 tools are not interchangeable with this profile.

### Gateway probes and acquisition settings

| Printed lead | PulseView | Gateway pin / direction |
| --- | --- | --- |
| CH1, previously red | D0 | TX0/GPIO1, gateway to laptop. |
| CH2, previously brown | D1 | RX0/GPIO3, laptop to gateway. |
| CH3, previously yellow | D2 | D21/CTX, gateway CAN-controller output. **Not ECU CTX.** |
| CH4, previously orange | D3 | D22/CRX, received CAN bus logic. Assign the CAN decoder here. |
| GND | Reference | Confirm direct connection to shared bench ground. |

Colours are historical labels only. CH5/GPIO25 and CH6/EN are optional existing
diagnostics, not required for the baseline. GPIO25's meaning depends on the
actual diagnostic firmware. EN digital transitions alone do not certify reset
or voltage integrity. The four-channel preset disables D4..D7.

Use the [working preset](../../hil/config/pulseview/README.md) once in a suitable
fresh session after authorized device selection. It does **not** save USB
connection, sample rate/count or actual probe placement. Proposed bounded run:
**8MHz,160M samples,20seconds, no trigger**, manually confirmed before Run.
UART:1152008N1, LSB first, non-inverted. CAN:500000bit/s on CRX. The installed
preset uses70% CAN sample point; its FD fast-rate field is unused here.
Do not probe CANH/CANL, USB data or supply outputs with these logic leads.

## 4. Live sequence — about 2 minutes

1. Select the freshly confirmed configured CAN binding. Hardware holds the
   endpoint/Classic500k settings. Check Settings byte limits before starting;
   traffic recording and bounded serial diagnostics default on. Review actual
   isolated-bench/actuator declarations in the single Start review, not routine
   checkboxes. Do not edit settings during the demonstration.
2. Start the separately approved analyser acquisition, verify it is progressing
   and allow about2seconds of context. Confirm **Start measurement** once.
3. Observe for about5seconds. Show current-session CAN IDs/payloads and counters
   in Cansim. Keep an eye on independent source, recorder and diagnostic status.
   PulseView is acquiring physical signals; zoom/decoder inspection can follow
   the bounded acquisition. No requirement for smooth live waveform rendering.
4. Click **Stop measurement** once and await the independent capture Stop,
   resource-release and eligible trace/audit finishing outcomes. Its2second
   capture-completion wait is not a hard OS/storage deadline. Unconfirmed Stop
   remains uncertain; never present resource closure as clean Stop or servo
   power-off. Diagnostics retains individual recovery actions, not an automatic
   retry sequence.
5. In **Recordings**, verify traffic and command audit statuses separately.
   Do **not** close traffic recording early for this whole-attempt run: that
   leaves an incomplete prefix rather than completing this demonstration.
6. Select **Open saved recording** there. Show historical file recovery plus original
   source frames/Stop/omission summary. Reopening does not contact the gateway.
7. Save the full analyser acquisition as `waveform.sr` in a new local run folder,
   preserving its companion setup/notes. Never save only the visible zoom or
   rescan/change devices before preserving the data.

These are proposed actions for one newly approved run, not permission to execute
them now. A failed/late/truncated run is evidence, not a reason for repeated
reset/flash/reconnect until a green result appears. No second serial reader.

## 5. What to show in PulseView — about 90 seconds

- On CH4/CRX, select a decoded `0x101` frame and its8 payload bytes. Measure
  nominal100ms spacing between status frames. Locate `0x102` heartbeat separately.
- On CH1/TX0, zoom into a UART byte: falling start, eight data bits, high stop.
  One bit is about8.68µs, a whole8N1 character about86.8µs. CAN500k uses nominal
  2µs bit cells, with different framing.
- Explain that UART's purple bytes are encoded gateway packets. They are not a
  direct byte-for-byte copy of the CAN payload. Compare the decoded CAN fields,
  packet/diagnostic bytes or matching counters at the appropriate layer.
- Compare examples only in the common observation interval after Ready. A20s
  analyser count and a shorter host count need not match. Host/device/analyser
  clocks have different origins; do not subtract their absolute timestamps.

An ACK shows controller-level acknowledgement, not which ECU application
processed a message. This digital analyser does not prove analogue margins or
complete CAN losslessness. The local CAN decoder has known CRC/error/overload
limitations in the [bench record](../../hil/fixtures/rewired-breadboard-2026-10-19.md).
Do not announce independent CRC certification or motor motion.

## 6. Failure fallback and remote rehearsal

Presentation images:

- [x] Add the operator-supplied20October CAN/UART overview to the deck. The
  [unchanged screenshot](../presentations/can-demo/images/pulseview-can-uart-overview-2026-10-20.png)
  shows activity at the gateway, not individual frame fields or clean host
  session closure. The new slide labels it as a recorded capture.
- [ ] Add a labelled PulseView CAN close-up to the deck alongside the UART
  image: CH4/CRX, standard `0x101`, DLC/payload, ACK and end-of-frame. Use a
  verified saved waveform, record its run/date and label it historical; a new
  live capture needs separate agreement. Keep the ACK/CRC limits above explicit.
  The overview is available, but a suitable single-frame close-up is still pending.

If handshake/capture/storage fails, preserve the attempt, waveform, diagnostics
and actual closure state. The native **Export support report** can preserve a
closed attempt; inspect sensitive-content choices before sharing. There is no
automatic upload. Incident#86 stays open regardless of a clean demonstration.

Switch to an explicitly labelled historical capture. The deck's authentic
[11October UART illustration](../learning/uart-capture-walkthrough.md) is already
versioned and teaches bit timing. It is a legacy capability reply, **not a new
live guarded-v2 result**. Original CAN waveforms remain local under the
[corpus policy](../engineering/trace-corpus-policy.md); locate/verify a selected
saved waveform before promising it as the fallback.

While remote, rehearse slides and the code tour. The
[software recording demo](growing-rx-recording.md) and
[load probe](recording-load-probe.md) are explicitly synthetic alternatives.
Nothing needs opening the physical bench. At home, a short rehearsal of this
exact bounded procedure precedes an audience demo. After that, discuss which
named signals/actions the first panel needs and which rest-bus behavior belongs
in the Rust engine. CAPL source compatibility and a panel editor remain decisions.
