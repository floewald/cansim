# Cansim demo: getting started

**New guarded-v2 path:** the [headless fixed-cycle guide](../../hil/docs/session-v2-guarded-cli.md)
has the software-demo, recording/reopen and separately authorized physical-run
commands. It needs the separate guarded-v2 image. The native v2 monitor below
now supports the explicit fixed guarded cycle and optional size-bounded growing trace. Legacy H2
controls still use v1: do not expect that old screen to operate the new image.

This guide gives you a short, honest demonstration route for Cansim today:

1. run the deterministic virtual motor workbench;
2. connect the H2 gateway and inspect real motor status; and
3. run the guarded target loop without claiming that it is already
   a full CANoe replacement.

Use only the isolated ESP32/SN65HVD230 bench. Never connect this setup to a
vehicle, company bus, or safety-relevant device.

## 1. Show the virtual Cansim workbench

From the repository root, generate the self-contained HTML workbench:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 \
  --preset forward-stop-reverse \
  --html target/cansim/motor-v1-demo.html
```

Open `target/cansim/motor-v1-demo.html` in a browser. It shows the virtual
motor's trace, decoded position/target values, and the deterministic command
sequence. This is a standalone offline demonstration; the native workbench
below is the normal interactive app entry. Neither needs hardware.

### Start the native desktop workbench

The native desktop window contains the early **Motor Bench** and guarded H2
panel. Its normal entry now also composes the approved virtual workbench
layout; you do not need `workbench-preview.html` for that. From a VS Code
terminal, run:

```text
cd /Users/florianewald/Documents/01_git_projects/cansim/apps/cansim-desktop
npm run tauri -- dev
```

Choose **Operate** for the new **Gateway connection · guarded v2** monitor.
It binds the existing audited background owner, with explicit one-use controls.
Legacy Motor Bench/H1/H2 tools are under a separate disclosure and still speak
v1: **do not use them with the guarded-v2 gateway**. **Analysis** opens the virtual fixture by default; its
toolbar also selects the development recording inspector. The narrow left
activity bar switches workspaces. Open **Settings** at its bottom and use
Appearance for System, Dark or Light. It opens a full-width settings view
only when requested; **Back to workspace** returns to the document.
Use the header's **View** menu to show/hide signal charts and raw traces
(frames and events), or **Restore observation panes** to show both again.
Visibility changes do not stop capture or sessions. H2 authority, command audit
and separate diagnostic concerns remain visible. Live node monitoring is
not implemented yet.
Hardware offers manual read-only candidate discovery/inspection; Bench remains
a placeholder. Neither is a working configuration editor. Switching workspaces keeps visited ESP tools
open; use their explicit Disconnect/Disarm lifecycle controls. Before reloading
the development UI, Disarm and Disconnect any physical session.

### Guarded-v2 native monitor and recorded command cycle

After fresh role/port, shared-ground/termination, isolated Classic 500000-bit/s
bench and serial-ownership checks, with servo disconnected/unpowered and the
guarded-v2 image already verified, enter the gateway endpoint and confirm the
two preflight checkboxes. **Connect capture** opens that selected endpoint and
performs Discover/Start/Ready; it does not Arm or send a target. No explicit
reset/flash command is issued, but opening serial can affect board reset lines.
Selecting a port/profile is not authenticated device identity. Do not connect
until the exact physical attempt is authorized.

The monitor queries the existing worker every 500 ms; queries never drive
intake. CAN rows replace a snapshot within the last 128 original records,
not an indefinitely appended frame list or inferred ECU inventory. Failed
status queries label the last snapshot and leave **Close resources** available.

For an explicitly authorized diagnostic attempt, select **Capture serial I/O
diagnostics** before Connect (default off). The same port/reader observes a
prefix of original read/write/flush outcomes, including idle read errors and
partial-write acceptance. Limits are 4096 events, 65536 retained bytes and
30 seconds from observer creation; hitting a bound does not stop the source.
After failed setup, or after explicit **Close resources**, `serial.diag` is
exported beside the other attempt files. Capture Stop alone does not export it.
The diagnostic receipt shows collecting/exported/exportFailed, final counts,
truncation and errors separately from capture, optional trace and required audit.
While collecting, counts/truncation are not queried; they are reported at export.
Polling/app exit does not export or retry. A precreated empty file is not saved
evidence. Diagnostic disk errors cannot replace the source result or turn
missing capability into readiness. Keep the private file local; its clock is
host-monotonic microseconds relative to wrapper creation, not CAN wire/device
time. This adds evidence, not a repair for the silent gateway attempt.

**Stop capture** requests protocol Stop, **Close resources** joins/releases the
USB owner, and **Finish command audit** separately seals the required companion
after that join. No hidden Stop/Disarm or cleanup control is sent by resource
closure. Check the closed receipt's actual Stop confirmation; audit finalization
is not clean-source or actuator-stop proof. Failed setup retains a complete
source receipt when available, otherwise explicitly only its handshake prefix.

The audit is `commands.audit` in the displayed unique attempt directory, bound
to Settings' recording destination at Connect. To retain all original traffic,
select **Record traffic from Connect** before connecting; its separate linked
recording directory is `capture.csrs`. [Settings](recording-storage.md) binds its
size limits at Connect. It includes the handshake prefix and later original records,
not the display cache. Submitted and acknowledged counts differ while storage
works. Optional recording failure does not replace required-audit health.

Only for a separately authorized fixed-cycle attempt: **Arm**, wait for the
correlated grant, enter target 0..1000 and **Apply target**. The initial response
says **Intent staged**, not sent/persisted/controller success. Follow the request
ID and correlated controller phase; later ECU CAN status is separate evidence,
not an application acknowledgement or measured shaft motion. Then deliberately
**Disarm** and verify its observed confirmation. One Arm and one target per
connection; no automatic retry/re-arm or generic frame editor. **Cancel pending**
is not an emergency stop and cannot preempt a write already underway.

After status-query or command-call failure, this view latches new Arm/target
for that attempt. Healthy polls and same-attempt refresh do not clear it.
Deliberate protocol-valid Disarm and resource closure remain reachable. Preserve
the fault/evidence; do not reconnect/reset repeatedly until a preferred result.

For a whole-attempt file, use **Stop capture**, check its source result, then
**Close resources**. Finally click **Finish saved files**: it requests command
audit finishing first, then any eligible optional traffic recording. The
**Saved files** section shows each result separately; resolving an operation
does not by itself mean the file finalized. Individual **Finish traffic
recording** and **Finish command audit** actions remain available.

This is storage only: it never sends Stop, Close or Disarm for you. A missing
optional recording is shown as unavailable, and a known failed/already attempted
finish is not retried. If a reply is uncertain, explicitly **Refresh owned
attempts** before another file action; do not assume completion. Leaving the
view cancels remaining window requests, not a file operation already dispatched.
Finalization does not prove complete bus capture or actuator stop.

**Stop traffic recording** instead closes optional
admission, leaving an unfinalized recoverable prefix which cannot later claim
whole-attempt finalization; capture/audit/control remain separate.
Offline inspect the closed optional file from the repository root:

```text
cargo run --locked -p cansim-application --example growing-rx-recording --offline -- \
  inspect /absolute/path/from/the/monitor/capture.csrs 0 128
```

The same source now feeds **Received motor observations**: only exact
motor-target-v1 status frames become position/target samples. Received markers
and dashed assumed-hold steps remain distinct. Time is relative to the original
matching Ready, so rolling the display page does not reset the x axis. Use the
shared chart's Follow, pan/zoom, grid and signal visibility tools; the View menu
can hide chart or raw rows without changing capture or authority. Selecting a
marker or CAN row opens **Selected frame**. If that record leaves the retained
page, the inspector says so rather than showing a different frame. Source/query
failure or closure labels retained observations historical, not live readings.
These model-status values are not measured servo position or command ACK.

The native growing-recording path is software-tested, not yet HIL/soak accepted.
With traffic recording selected, settled batches no longer accumulate the old
8192-record/256KiB source history; Settings bounds disk growth. Display remains
128 records, with eight retained attempts per app process and the same fixed
command/audit cycle. Unrecorded and legacy finite paths retain their old bounds.
No representative-rate, indefinite-capture, powered-servo or generic-TX claim follows.

Analysis now has a working stacked chart with a time grid, received-sample
markers and a left-side searchable signal table. Checkbox, coloured name and
last loaded value are separate columns; groups can collapse. Searching or
collapsing the list does not hide plotted signals; checkboxes do that explicitly.
Clicking a marker selects its raw frame; selecting a raw row moves the chart cursor. Position uses the fixture
decoder; command signals use the included DBC. Load further trace pages to see
the rest of the completed session. Analysis initially fits its time axis to
loaded samples and extends it as pages load; legend values are last-loaded historical values, not
live readings. The live H1/H2 Operate tools now use the shared chart too, with
separate continuity segments and original device timestamps in marker evidence;
the fixed fake Motor Bench still uses its older plot. The virtual Analysis
layout now shows chart/messages beside a virtual example summary and
**Selected frame** inspector (below them in narrower windows). Summary values
are final simulation state, not cursor values or measured shaft feedback.
The inspector follows markers/message references/raw rows and labels an
unloaded latest-frame snapshot without fetching a page. Docking, detached
windows, configurable signal scales/colours and the combined live guarded-v2
hardware layout remain unimplemented.

The shared chart has **Follow latest**, **Pause following / Resume following**,
**Fit history**, and a 1/5/10/30-second window selector. Virtual Analysis starts
fitted to loaded history; physical continuity charts initially follow 10 seconds
of sample time. Pause freezes only the viewport: reception and any independently
running recording continue, and legend values still describe the latest retained
observations, not values at the frozen cursor. Resume catches up to the latest
sample; Fit history reveals all loaded samples again. Without new samples the
window does not advance or assert device freshness. Chart controls do not remove
the selected recorder's bounds. Guarded-v2 traffic uses Settings-bound disk
budgets; unrecorded/legacy finite tools keep their old limits. Representative
load and long-duration [acceptance](../backlog.md) remain separate.

Use **Earlier / Later** to pan a quarter-window and the **magnifier + / −** buttons to
zoom around its midpoint. Either action pauses following while reception keeps
running. **Reset time** restores the initial view (fit for virtual Analysis,
10-second follow for physical charts); it does not reset signals, frames or
authority. Focus the plot itself for **Left/Right**, **+ / −**, and **Home**
(fit loaded history). Marker Enter/Space still selects raw evidence; modified
host/browser shortcuts are not intercepted. The bottom-right **?** opens chart help.
Navigation stays within loaded history or the selected follow width, with a
minimum 1 ms window. Blank startup space is not a received sample.

Drag a lane background horizontally to pan time (movement starts after 4 screen
pixels). Marker presses select evidence rather than starting a drag. Wheel or
two-finger vertical scrolling **inside a plotted lane** zooms time around the
pointer; it does not scroll the page there. Both gestures pause following, not
reception. Over labels, axes, lane gaps or the legend, normal browser behavior
remains. Ctrl/Meta/Alt/Shift-modified gestures, including Ctrl-wheel pinch, and
touch dragging are not chart navigation. Layered/value-axis controls remain
follow-up work. These gestures have browser-preview evidence; native Tauri and
physical trackpad delivery still need a walkthrough.

With more signals, the chart preserves readable lane heights instead of
squeezing them into the window. The plot and legend have bounded scroll areas;
narrow panes also scroll horizontally. Use scrollbars, or focus **Scrollable
signal lanes** / **Signal legend** and use PageUp/PageDown. Focus the SVG plot
itself for time-pan shortcuts. Wheel over a plotted lane still zooms time.
The shared time axis is below the final lane; scroll down to see it. This is
layout scrolling, not signal/sample virtualization or a high-rate guarantee.

### Record and reopen a fake-source capture in the native app

Use the native launch command above, then **Analysis → Analysis source →
Finite recording · fake gateway test**. No ESP connection or firmware is
needed, and no hardware commands are sent.

1. Optionally choose the recording folder in **Settings → Recording storage**.
   It applies only to future Start actions; existing attempts keep their folder.
2. Click **Start fake recording**. The receipt shows the bound destination,
   source, counters and state. No fixture event has been appended yet.
3. Click **Advance one fixture event** four times: capability, motor status,
   receive overflow, motor status. This is manual deterministic input, not live
   CAN traffic or a real-time simulation.
4. Click **Stop intake**, then **Finalize**. Exhaustion alone does neither.
   Finalization describes file integrity/completion, not loss-free reception.
5. Click **Reopen saved evidence** for the historical chart and raw facts.
   Markers and rows share a raw-sequence selection; overflow separates the two
   motor observations. Source retention completeness remains unknown.

You can Reopen after Stop without Finalize to inspect an **unclean verified
prefix**. On errors, previous evidence stays visible; **Refresh attempts /
health** retrieves the current native state before another action. No retry is
automatic. Reopen is a snapshot: click it again to refresh saved evidence.

Navigation does not stop capture. Refresh also recovers handles after a view
remount in the same running app. At most eight handles are retained; **Forget
handle (keep files)** is allowed only for failed/finalized attempts and never
deletes recordings. Handles are not a persistent catalog: restart loses the
handle list, not saved files. Browser preview cannot run this workflow. Native
OS-window acceptance and live ESP recording integration are still pending.

The receive-only background ESP recording backend is now available internally,
but its UI controls and hardware acceptance are a separate next step. The fake
recording buttons above do **not** capture your ESP. Until that integration is
verified, use the documented passive CLI recording procedure below for saved
hardware evidence. Native gateway tools now share one conservative ownership
lease: Disconnect/Stop the existing session before starting another reader.

### Preview the same UI in a browser

From the repository root:

```text
npm --prefix apps/cansim-desktop run preview:data
npm --prefix apps/cansim-desktop run dev
```

Open `http://127.0.0.1:1420/?preview=1`. If the development server is already
running on that port, reuse it. This renders the same React workbench as Tauri
using completed reports exported by the Rust virtual engine. **View forward**
and **View forward / stop / reverse** select cached snapshots, not live runs.
Use **Load next virtual trace page** until all fixture frames are loaded, then
toggle signals in the right-hand legend and select their markers. Settings
offers Dark and Light appearances.

Browser preview cannot enumerate/open serial ports, arm, send CAN commands or
open recordings. It is not a remote HIL gateway or mobile product. Regenerate
the ignored preview JSON after changing the fixture/exporter, then reload the
browser; the cached snapshot does not update itself.

If port `1420` is already
in use, an existing development window may already be running; use that window
instead of starting a second copy.

For a terminal-friendly explanation of the raw traffic, run:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 \
  --preset forward-stop-reverse --trace
```

What this proves: Cansim's virtual session, trace data, Classic CAN and CAN FD
frame handling, deterministic motor fixture, and signal-oriented presentation.
It does not prove a physical adapter or live desktop capture.

## 2. Show physical CAN communication with the two ESP32 boards

The already proven H0 ping/pong image is the clearest physical demonstration.
It is deliberately separate from the future Cansim gateway: it proves the
electrical CAN path, acknowledgement, and two-node communication on this
isolated bench.

**Choose one firmware route.** The H0 monitor commands below work only on H0
Ping/Pong images. If the boards already have the H2 gateway and motor-ECU
images, skip the H0 commands and use section 4. Reflashing H0 would replace
those images, not add a second demonstration mode.

Before powering the boards, check:

- Both SN65HVD230 modules use 3.3 V and share ground through the ESP boards.
- `CANH` connects only to `CANH`; `CANL` connects only to `CANL`.
- With power removed, measure about **60 Ω** between CANH and CANL—the two
  120 Ω endpoint terminators in parallel.
- Both ESP32 boards use USB **data** cables and are on the isolated bench.

Find the ports:

```text
hil/firmware/bringup-pingpong/tools/h0ctl ports
```

Open one terminal tab per board. Substitute the observed ports; examples such
as `/dev/cu.usbserial-0001` are not stable identities and must be checked each
time.

```text
# Tab 1: board flashed as BenchPing
hil/firmware/bringup-pingpong/tools/h0ctl physical-monitor \
  --role ping --port /dev/cu.usbserial-<ping-port> --isolated-bench

# Tab 2: board flashed as BenchPong
hil/firmware/bringup-pingpong/tools/h0ctl physical-monitor \
  --role pong --port /dev/cu.usbserial-<pong-port> --isolated-bench
```

In the **Ping** monitor, type exactly:

```text
start 3
```

The result to show is three lines like:

```text
PASS sequence=0
PASS sequence=1
PASS sequence=2
```

Those lines mean that the Ping ESP sent three fixed Classic-CAN `BenchPing`
frames and received the matching Pongs from the second ESP. This is the most
direct present-day proof that your two physical boards are communicating over
CAN. If a monitor is noisy or cannot accept the command, close other programs
attached to that same port and reconnect the monitor; it is a text-only H0
bench protocol.

If the boards need to be reflashed, use the guarded build/flash sequence from
[the H0 firmware guide](../../hil/firmware/bringup-pingpong/README.md). The
flash command deliberately requires the explicit role, port, and
`--isolated-bench` acknowledgement.

## 3. Explain the live Cansim gateway status

The next image is not a human-readable serial monitor. Its UART0 carries
binary COBS/CRC packets between Cansim and the gateway, so connecting an
ordinary terminal alongside Cansim would corrupt the protocol.

Already implemented and tested:

- ESP32 gateway: USB/UART0 capability handshake and receive-only Classic-CAN
  observations from the physical bus;
- explicit stream metadata and loss records; and
- host-side byte decoding into typed physical Cansim events; and
- an explicit-port, bounded, receive-only CLI trace that appends those events
  to Cansim's source-aware physical history.

After the H1 gateway image has been built and flashed through its guarded HIL
workflow, the host-side receive proof is:

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-<gateway-port> \
  --adapter 1 --channel 0 --duration-ms 5000
```

The port, adapter, channel, and finite duration are all required explicitly;
the command performs no serial discovery. It sends only the binary capability
request, then prints retained typed facts such as observed CAN frames and the
latest exact motor status when present. Do **not** run a serial monitor on the
same gateway port while this command is running.

### Updating message table in the desktop

After the normal isolated-bench and exclusive-port preflight, open **Operate →
Live ESP32 gateway · receive-only**, enter the gateway port and adapter/channel,
then choose **Connect receive-only**. This uses the H1 receive protocol, also
supported by the current H2 gateway image; it does not request a reflash.

**Latest CAN messages** updates one row per scoped CAN identity. Payload, retained
observation count and last device timestamp update in place. Standard/extended
IDs, frame forms, boot/configuration and bus capture/local echo stay separate.
A CAN ID does not identify an ECU sender. Rows use stable identity sorting;
there is no live-health or host-time-age interpretation yet.

The table reads the application display cache, not the first raw trace page.
It can therefore show new messages after that page's 256 rows. Selecting its
raw reference links local selection to trace/chart; an unloaded raw row stays
labelled unloaded and is not automatically fetched. Diagnostic/loss facts stay
in the separate ordered trace. **Disconnect** releases the receive-only owner;
it remains available after a polling error, when rows are historical evidence.

This native receive path still refuses intake after its finite 8192-fact limit.
It is not indefinite capture, a whole-run counter, a recording export, H2
control or a docking implementation. The linked receive chart already exists;
combined shared-session recording and long-running storage remain separate
work. The CLI incremental recording commands below remain available, but must
not compete with an open desktop reader. Native/HIL acceptance of the new
message table requires a separately authorized operator check.

## 4. Run the guarded H2 motor bench

The gateway is the laptop's CAN adapter; the second ESP32 is the motor ECU.
Our observed ports were `/dev/cu.usbserial-0001` and `/dev/cu.usbserial-6`
respectively. Check them again; port names alone do not establish board roles.

```text
hil/firmware/tools/h1ctl ports
```

For a broader read-only list including USB metadata, use:

```sh
cargo run --quiet --locked -p cansim-cli -- devices serial
```

These are unverified serial candidates, not confirmed gateways or ECUs. System
ports and macOS `cu`/`tty` aliases may appear. The listing does not connect,
handshake or arm a device; select the intended gateway explicitly below.

The desktop also lists these in **Hardware → Refresh devices**. The radio
buttons inspect metadata only; they do not change the demo's selected port.
Copy the verified gateway endpoint into the explicit-port Operate panel below.
Neither a USB-UART product name nor a shared serial number proves the board role.

The [2026-10-08 capture](../../hil/fixtures/esp-stream-2026-10-08.md) includes
a small byte-exact real ESP prefix for offline tests. Port suffixes and USB
descriptor serial numbers are separate: both boards reported descriptor `0001`
even though their verified ports were `usbserial-0001` and `usbserial-6`.

If a gateway firmware update is needed, select the verified **gateway** role
in the ignored local board configuration first, then run from the repository
root on a clean, committed revision:

```text
hil/firmware/tools/h1ctl h2-build --role gateway
hil/firmware/tools/h1ctl h2-flash --role gateway \
  --port /dev/cu.usbserial-0001 --isolated-bench
```

Do not flash the gateway image to the motor ECU. The existing motor-ECU image
publishes `0x101` status and `0x102` heartbeat. It needs no servo for this demo.
Build/flash guards and role configuration are explained in
[the firmware guide](../../hil/firmware/README.md).

Start the desktop using the command in section 1. In **Operate**, find the
**Live ESP32 H2 gateway · guarded motor target** panel,
enter the observed gateway port, adapter `1`, channel `0`, and Connect.

The buttons say **Arm / Disarm**, matching their wire/audit names. Arm enables
short-lived control permission; Disarm revokes it. This is still the
restricted one-target H2 bench, not the future normal Start/Stop measurement
workflow. Disarm does not stop a motor or undo
a target already sent. Current RX-v2 firmware cannot use this legacy H2 panel;
do not connect it expecting the labels to add protocol compatibility.

1. Wait for the **exact H2 capability report**. “Serial open” means the serial
   port opened, not that the handshake or CAN bus has been proved. If Arm stays
   disabled, inspect the capability diagnostic instead of bypassing the guard.
2. Confirm raw `0x101`/`0x102` traffic and the status/chart. These are real
   CAN observations; position is the ECU's simulated fixture position.
   The **CAN receive evidence** section shows the count and last frame in the
   bounded retained report. Capabilities and controller results do not count
   as CAN frames. Unrelated IDs can prove reception without producing a motor
   chart. Retained frame count is not a live freshness or complete-capture
   guarantee; interruption/refusal warnings remain visible.
3. On the isolated bench, **Arm**, then **Apply target** within the displayed
   grant period (currently 30 s). Use one target per grant; no automatic retry.
4. Inspect controller acceptance/terminal result and the later target echo /
   actual-position progression separately. Controller success alone is not ECU
   action proof, and later status is not a command-specific acknowledgement.

5. **Disarm**, wait for gateway confirmation, then Disconnect. A serial/read
   error blocks further Arm/Apply and stays latched until a deliberate fresh
   connection; Disarm stays available where a retained grant permits it. Do not
   interpret a failed disable request or lost connection as a safe actuator stop.

If observation fails, Arm/Apply stays blocked even when later reads succeed.
Valid facts surrounding a malformed serial packet are retained, and a later
poll can display them. Explicit Disarm still requires a valid protocol state
and a gateway confirmation; failure or lost communication is not disarm proof.
Reconnect only through the documented bench workflow, not as an automatic
control retry. The [software batch regression](../plans/h2-read-batch-evidence.md)
does not replace hardware fault acceptance or create a durable fault recording.

Copy the [H2 run record](../../hil/fixtures/h2-run-record-template.md) and fill
it with the actual audit/raw evidence. The H2 panel currently retains bounded
in-memory history and a sample-order chart, not a durable live recording or a
wall-clock freshness guarantee. A complete HIL acceptance claim requires the
recorded capability → command → controller → ECU observation → Disarm run.

### Save a short passive ESP trace, then inspect it offline

With the current H2 gateway/motor-ECU images, you can save real received CAN
facts without opening the motor controls. First disconnect the desktop from
the gateway and close any monitor: there must be only one serial reader.
Reconfirm the gateway port; the example below uses our observed host-side port.

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 5000 \
  --snapshot target/cansim/esp-passive-run-01 --recording-id 1

cargo run --quiet --locked -p cansim-cli -- inspect physical-snapshot-v1 \
  --input target/cansim/esp-passive-run-01 --limit 256
```

`gateway-h1` names the receive-side protocol, which the current H2 image also
supports. This command writes only the capability request; it never Arms,
Disarms, configures the controller or sends a CAN frame. Inspection opens no
serial device, so the ESP need not remain connected for the second command.

If a capability reply is missing during USB attachment, the receiver retries
the identical request at most twice (after 500/1000 ms), stopping on a valid
report. This does not reset the session or retry any CAN command. Early faults
remain in the saved evidence; check the reported capability/frame counts.

Use a **new output directory** for each run; an existing destination is refused.
Snapshot path and positive recording ID must be supplied together. The private
snapshot preserves typed raw facts, device and host time, source/channel/boot,
stream sequence and loss evidence. It is not ASC/BLF or an interchange format.

This first capture is bounded to 256 retained facts and saves **after** the
finite receive period, once serial is closed. At our roughly 12 frames/s rate,
five seconds fits. On retention overflow it stops early, marks the accepted
prefix exhausted and says that the requested duration was not completed.
Capability/frame counts are shown; an empty run is not a working-bus proof.
Finalized means the local snapshot export completed, not that all bus traffic
was captured. A crash/read failure before export has no promised saved prefix;
use incremental capture below when a verified prefix must survive interruption.

Artifacts under `target/` stay out of Git. Keep the command/profile and run
summary alongside a trace when using it as debug evidence; neither the filename
nor reported simulated position proves the firmware revision or physical motion.

### Record incrementally during passive reception

Use this alternative to the end-of-run snapshot, with the same single-reader
preflight and explicit gateway selection:

```text
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 5000 \
  --record target/cansim/esp-stream-run-01 --recording-id 2

cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/esp-stream-run-01 --limit 256
```

`--record` and `--recording-id` must be paired; `--record` and `--snapshot`
cannot be combined. Choose a new directory and recording ID for each attempt.
The command announces the recovery path before opening serial. It writes only
capability requests, never CAN commands, and leaves the ECU's USB port unopened.

Each accepted typed fact is written, read back and file-synced during intake.
This low-rate tracer is bounded to 4096 facts; reaching the bound is an explicit
failure, not silent truncation. Serial closes before successful finalization.
Open, capability-request write/retry and receive errors report their original
detail plus the application's Failed state and first failure category. Earlier
storage uncertainty is never relabeled as a source error. This health is
process-local, not persisted in the recording; an abrupt process exit may bypass
the error message. On failure or interruption, inspect the announced path: an unclean
artifact can retain a verified historical prefix. Creation can also fail before
any readable artifact exists. No power-loss or high-rate capture guarantee is
implied by file sync.

Offline inspection shows structural disposition, raw facts, capability/frame
counts and continuity-valid historical fixture values. An unclean tail makes
the latest value unavailable; source-retention completeness remains **unknown**.
Finalized with zero capability reports or frames is not a working-CAN proof.
This CLI recorder does not yet add recording buttons to the desktop bench.

Inspection also shows frame-form/TX counts, typed concerns and a historical
receive-profile assessment. Counts span the full retained recording even with
`--limit 1`; concerns show the first 16 plus an explicit omitted count. Their
`raw #N` links refer to recording-local append order, not gateway sequence or
CAN ID. Full raw facts remain available through application pages. Exact loss
quantities count event-stream facts, not necessarily CAN frames.

The desired assessment profile is the fixed Classic-CAN motor-target fixture
at 500000 bit/s. A matching recorded capability does not configure or select
hardware, claim current connectivity, validate FD settings, or enable Arm/TX.
After a loss, scope change, disconnect or unclean tail, the last historical
report remains visible but cannot supply continuous-tail evidence. Firmware
build identity and the complete authority audit are explicitly unavailable in
this private container. No external MCP service is implemented.

### Export an offline diagnostic summary for remote analysis

For a saved incremental recording, emit one machine-readable JSON document:

```text
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/esp-stream-run-01 --summary-json
```

This only reads files: no ESP connection, serial enumeration or CAN transmission.
The same command works after unplugging the bench. To save its stdout, redirect
it to a **new filename**; ordinary shell redirection can overwrite existing files.
Errors go to stderr and return a nonzero exit status without a success document.

The private schema is `cansim.physical-stream-diagnostic-summary`, version `1`.
Identifiers, times, counts and quantities are decimal strings to preserve exact
integers. Unavailable evidence stays `null`. Counts cover the retained recording;
at most 16 concerns are included, with explicit total/omitted counts. Do not
combine `--summary-json` with `--limit`: this is a summary, not a raw-fact page.

The export preserves startup warnings, loss units and historical capability
evidence; it does not grant readiness or authority, prove complete bus capture,
or equate controller TX success with ECU acknowledgement. Raw CAN payloads,
UART bytes and local paths are omitted, but identifiers and derived values can
still be sensitive. Nothing is uploaded automatically. See the
[schema scope and evidence](../plans/offline-recording-summary-json.md).

### Verify the new background H2 path

For an intermittent startup problem, the same terminal tool now has an optional
receive-only `--diagnostics NEW_FILE` byte capture. Follow its
[fresh-preflight command and evidence guide](../../hil/docs/h2-duplex-verification.md#original-byte-startup-diagnostic-capture).
Keep the companion console log; original serial bytes and decoded observations
answer different questions. Capture does not fix startup or enable controls.

For the new background-worker path, use the opt-in
[terminal HIL verification](../../hil/docs/h2-duplex-verification.md). It lists
the receive-only and separately enabled manual control commands. This is not
yet the native UI path or a durable guarded recording; firmware is unchanged.

### Optional servo — a later, separate step

The portable mapping and optional ECU PWM adapter are implemented and tested
without hardware; ordinary builds still leave servo output disabled. Enabling
it is a separate physical configuration, not a UI checkbox. The first enabled
target must be 500 (neutral); initial movement is limited to targets 400–600.
Follow the [servo preflight](../../hil/docs/servo-actuator-preflight.md) before
adding a supply, lead connection, or GPIO. Do not power a servo from 3.3 V or
interpret the simulated position as measured servo angle. Gateway **Disarm**
does not stop ECU PWM or disconnect servo power. See the
[servo implementation checklist](../plans/h2b-servo-demo.md) for software
evidence and the remaining hardware checks.

## A good five-minute colleague walkthrough

1. Open the generated virtual HTML workbench and explain that the same motor
   scenario is deterministic and repeatable.
2. On the H2 images, show the exact capabilities and real `0x101`/`0x102`
   traffic. Use H0 `start 3` only if the boards have H0 images instead.
3. Point out the separation: Cansim owns simulation/recording/analysis; the
   ESP32 is a replaceable physical adapter, not the CAN interpretation layer.
4. Show an isolated Arm → target → controller result → later status → Disarm
   run, or state which step is still unverified. Keep the evidence limits
   visible rather than presenting a UI click as physical proof.

For CAN wiring concepts such as termination and reflection, see
[CAN fundamentals](../learning/can-fundamentals.md) and
[simulation and HIL](../learning/simulation-and-hil.md).
