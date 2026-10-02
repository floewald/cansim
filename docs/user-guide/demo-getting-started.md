# Cansim demo: getting started

This guide gives you a short, honest demonstration route for Cansim today:

1. run the deterministic virtual motor workbench;
2. show the isolated ESP32-to-ESP32 Classic-CAN proof; and
3. explain the in-progress live gateway path without claiming that it is already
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
sequence. This is the best current UI demonstration: no hardware, wall-clock
waiting, or hidden setup is involved.

### Start the native desktop workbench

The native desktop window contains the early **Motor Bench** and guarded H2
panel. From a VS Code terminal, run:

```text
cd /Users/florianewald/Documents/01_git_projects/cansim/apps/cansim-desktop
npm run tauri -- dev
```

Choose **Motor Bench** in the window's navigation. If port `1420` is already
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

Still required before a full receive-only live demo:

1. restore the ignored local H1 board configuration and build/flash the
   physical gateway image;
2. verify incoming observations on the isolated physical bus through the CLI
   and the desktop's explicit-port live trace panel;
3. add durable live recording and the linked live chart.

For the separate H2 tracer-bullet profile, the desktop panel now has an
explicitly guarded control path: select a port, wait for capability evidence,
Arm, apply one `0..=1000` motor target, wait for typed controller and status
evidence, Disarm, then disconnect. It offers no raw-frame editor, cyclic send,
or automatic control-command retry. It may repeat only the capability handshake
after a USB-open reset race. The H2 image is flashed only to the isolated bench;
the complete HIL run is still unverified, so this is not a live demonstration
claim yet.

## A good five-minute colleague walkthrough

1. Open the generated virtual HTML workbench and explain that the same motor
   scenario is deterministic and repeatable.
2. Run the H0 `start 3` proof and show the three PASS results.
3. Point out the separation: Cansim owns simulation/recording/analysis; the
   ESP32 is a replaceable physical adapter, not the CAN interpretation layer.
4. State the next milestone plainly: flash the separately guarded H2 gateway
profile and capture an isolated Arm → target → status → Disarm run with the
desktop audit and raw trace. The UI control path exists, but no physical result
is claimed until that run is recorded.

For CAN wiring concepts such as termination and reflection, see
[CAN fundamentals](../learning/can-fundamentals.md) and
[simulation and HIL](../learning/simulation-and-hil.md).
