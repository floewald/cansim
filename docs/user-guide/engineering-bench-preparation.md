# Engineering bench walkthrough

The Mac kit contains the app, its CLI and MCP companions, the editable Door
project and a Python rehearsal. The first walkthrough takes place entirely
on a virtual network. Both ESPs can stay unplugged.

## Run the packaged project

1. Open **Cansim Engineering Workbench.app**. Choose **Project → Open project
   folder… → Use Door example**. Review the panel and named signal, then choose
   **Open project**. To use your own copy, enter its absolute path and choose
   **Preview**. In Finder, Option-Command-C copies the selected folder's pathname.
2. Choose **Run** and **Start** in Virtual mode. Press the panel's Lock control.
   The trace shows request 0x301 from the switch and reply 0x302 from the Door
   ECU. Select the reply to see `Door.LockState` and its original bytes. The
   value in the panel selects the same raw observation.
3. Choose **Step · 100 ms**, then press Lock again. The second raw request has
   the same counter and tag. Its receiver decision identifies the repeated
   counter and the first accepted frame. There is one Door ECU reply in total.
4. Choose **Stop**. Save the configured recording to reopen its original
   trace later. The terminal workflow below also produces a JSON report you can
   retain. Servo projects use the existing motor Run and recording controls.

The public HMAC-SHA256 fixture verifies ID 0x301, a one-byte Lock/Unlock
command and a two-byte big-endian counter using a five-byte tag. A valid
strictly newer counter changes the simulated receiver's state. A bad tag,
repeated counter or earlier counter leaves that state intact. A new run
starts a new test receiver. This is a small Cansim test protocol with a
public key; it implements neither an AUTOSAR SecOC profile nor access to an
OEM ECU. The configured reply bytes are independent evidence from that receiver
decision. See the [portable project guide](portable-door-project.md) to edit
the Python panel and regenerate its inert definition.

## Try mixed virtual CAN FD

The source checkout includes [mixed-fd.bench.json](../../examples/servo-workbench/mixed-fd.bench.json):
a v4 bench with `can_mode: "fd"`, a 64-byte FD publisher, a periodic Classic
publisher and an FD-triggered responder. Submit it through the configured MCP
workflow below; the executable workflow guide also embeds this example. In the
UI, add a node first, choose Bench properties → Network mode → CAN FD, then edit
each node’s frame format, payload and flags. Start a virtual run, send an
on-demand publisher and step time to observe periodic traffic. Stop and save
the run to retain their original payloads, DLC and flags. Standard IDs and exact
FD lengths 0–8, 12, 16, 20, 24, 32, 48 and 64 bytes are supported; ESI is a
simulated flag. A Classic network refuses FD messages. Version 4 benches are
not supported by authored scenarios yet. This workflow does not transmit on a
physical bus.

## Terminal, VS Code and AI

Double-click **Run virtual checks.command** in the Mac kit, or run the following
commands in the kit directory. They exercise the same Rust application engine
used by the desktop. The script uses standard Python libraries only.

```sh
python3 Examples/servo-workbench/rehearse.py all --bin-dir 'Cansim Engineering Workbench.app/Contents/MacOS'
'Cansim Engineering Workbench.app/Contents/MacOS/cansim-cli' run configured-measurement --input Examples/door-project --operations Examples/door-project/lock.operations.json
```

Before sharing a kit, run the [pilot readiness check](packaged-ai-workflows.md#check-a-colleagues-local-tool-folder) against its binary folder. Its default checks do not start a simulation.

The first command checks the receiver, replay and missing-ECU timeout, then
compares the complete CLI and MCP results and checks one FD frame and five
LIN slots through MCP stdio. It exits
nonzero if a check fails. The second emits the portable project's original
frames, receiver decisions, generated panel fields, source digests and bound
signal samples. Redirect stdout to a new file to retain a report.

In a source checkout, substitute `examples` for `Examples` and `target/debug`
for the app's binary folder after building both companions. In Windows
PowerShell with binaries built from this same revision, the corresponding
command is:

```powershell
py -3.11 examples/servo-workbench/rehearse.py all --bin-dir target/debug
```

Open **Door CAN.code-workspace** from the Mac kit in VS Code to edit the Python
and ARXML. **Terminal → Run Task → Cansim: Run Door measurement** runs the
bundled CLI with the project and its saved operations. The task starts only
when selected.
An AI terminal client can call the CLI directly. For structured automation,
start `cansim-automation --allow-virtual-control` as a local stdio MCP server
and use `cansim_configured_measurement_run` with inline bench text and an
array of Send/Advance operations. It starts a separate finite virtual run.
Use the CLI for portable folders on the operator's filesystem.
See the [AI automation guide](virtual-ai-automation.md).

## HIL handoff

| Profile | What to expect from the rehearsal | What an engineer still has to verify |
| --- | --- | --- |
| Virtual CAN FD / ARXML | Standard ID 0x321, FD+BRS, DLC 10, 16 bytes, decoded ProbeValue 67.7 | This owned matrix example has its own IDs and layout. |
| ESP32-C5 CAN FD reference | The host C roles exchange ID 0x510 request and 0x511 reply, FD+BRS, DLC 9, 12 bytes; sequence and test value must match. | For the passive C5 build, supply a verified RX pin and actual network timing. Active peers must already be generating traffic. Confirm controller completion, independent bus observation and application reply separately. |
| LIN reference | Five virtual slots every 10 ms, ID 0x10, PID 0x50, response 4A 55 93 E5 and enhanced checksum 0x96. | Use the planned two ESPs with LIN transceivers, exactly one commander pull-up. A passive capture requires an existing commander and responder. Verify break/delimiter, sync 0x55, protected ID and response against an independent capture. |

The kit's **HIL/FIRST-SESSION.md** names the equipment and traffic source
needed for each capture. **HIL/FD** and **HIL/LIN** contain the role guides
and offline capture readers. **Source** contains both Git source snapshots
for use offline, and **BUILD-RECEIPT.json** identifies each revision. The
installed SDK and compiler are separate build prerequisites.
Default images are inactive. The monitor images were **cross-built using
illustrative RX pins**; select and verify the pins, Click revisions, supplies,
grounds and role wiring on the actual boards before any deployment. CAN FD
uses two MIKROE-5888 Clicks and LIN uses two MIKROE-3816 Clicks in the planned
setup. Keep the Classic servo bus separate. Hardware details and optical or
software labels alone cannot establish readiness.

Physical FD request/reply still needs a bounded active driver/session with
audited admission and explicit uncertain-transmission handling. Physical LIN
needs a commander that emits a standalone break first and a responder that
verifies a fresh header within its reply window. The current passive UART
reader reports candidates. Its event stream alone cannot establish break
duration or loss-free wire traffic. Keep the original capture, source role,
clock, image hash, actual pin/rate mapping and any loss indicators. The Mac
configured virtual run does not use a physical CAN FD or LIN provider. The
separate [finite C5 capture](c5-capture-workspace.md) is receive-only and has its
own approval and operating procedure. No physical operation is part of the
commands above.
