# Configure a CAN network / hardware binding

The active setup belongs to the **current native app process**. Explicit local
Save/Load can retain it across restarts; nothing loads or connects automatically.
It is not a portable project, live hardware inventory, firmware certificate or
permission to transmit.

## Hardware

1. Open **Hardware** and select **Refresh CAN bindings** in the binding editor.
   This reads local configuration only; it does not scan USB or open a device.
2. Enter a logical network name, choose an installed provider and enter its
   endpoint, channel and desired nominal bitrate. For C5, also enter the FD data
   bitrate. Select **Save CAN binding**.
   Saving the same network name replaces its previous binding. Edit or Remove
   affects configuration only, not running attempts.
3. The installed **ESP32 guarded v2** backend currently accepts only Classic
   CAN, channel `0`, nominal `500000` bit/s and the existing guarded firmware
   profile. These are backend limits, not measured device capabilities. Changing
   the form cannot reprogram or configure the controller.
4. **ESP32-C5 CAN FD receive** accepts channel `0`, nominal `500000` and data
   `2000000` bit/s as configuration only. Both rates remain visible after Edit
   and Save/Load. The separate [C5 capture workspace](c5-capture-workspace.md)
   provides finite native/MCP capture with its own saved definition and explicit
   operator grant; it does not automatically import this binding table. The
   [commissioning command](c5-wire3-commissioning.md) also remains available. Saving never flashes or
   opens a C5 board. Switching the provider to Classic explicitly removes the FD
   data rate from that binding; switching back shows the C5 data-rate field.

A matching connection handshake checks protocol expectations; it is not proof
of an exact flashed firmware image/hash or physical wiring quality.

The separate **Refresh devices** list shows unverified serial candidates. You
may manually copy a known endpoint from it; discovery never assigns gateway or
ECU roles or changes a binding. Missing/duplicate USB serial numbers remain
ambiguous. An endpoint is not a permanent physical-device identity.

Vector and third-party/custom providers are shown as **not installed** and
cannot be used as working integrations. Their eventual adapters need not use
our ESP serial protocol. Exact driver, interface and OS acceptance comes later.

Up to 16 bindings can be defined. Each maps one logical CAN network to a
provider/endpoint/channel. Multiple ECUs may share that network; no ECU is
inferred from a binding or CAN identifier. Exact channel collisions are refused,
but alias or cross-provider physical-identity detection is not implemented.
This is not yet a logical ECU/topology editor.

## Save and load the local setup

After **Refresh CAN bindings**, use **Save setup to disk** to overwrite the one
saved snapshot with the current table. Draft form fields are not included until
you first select **Save CAN binding**. The file is `can-bindings.v1.json` in
the OS application-config directory. It contains desired bindings only, not
live connection state, saved revisions, grants or audit data. Endpoints can be
machine-specific/private; this is not a shareable full-project format.

Classic entries omit `dataBitrateBps`; C5 entries retain the explicit positive
data rate. Existing Classic version-1 files still load. Older Cansim binaries
reject an FD-bearing file as unsupported fields instead of silently loading it
as Classic. Missing, null or unsupported data rates on a C5 entry are refused.

After restarting, Refresh the empty current setup, then select **Load saved
setup (replace current)**. Loading validates all entries against installed
providers before replacing the table and advancing the current revision once.
Missing, malformed, oversized, unsupported or conflicting setup is an error,
not a partially loaded table or silent default. Refresh after an uncertain
operation. Explicit Save may overwrite an invalid regular saved file; symlink
and directory targets are refused.

Load never connects or retargets a running attempt. Refresh/review your Operate
selection after any setup change; old revisions are refused. Save captures the
displayed revision, which another editor may change while disk I/O runs. No
cross-process locking or universal power-loss durability is promised; publication
uses a synced staging file and rename, preserving the previous file if publish
fails. No recording or hardware files are moved/deleted by these actions.

## Operate

The existing guarded connection view supports Classic CAN only. It displays
both rates for a selected C5 binding but disables Start with an explanation.
The native boundary also rejects a forged C5 request through this Classic path.

1. In the existing guarded monitor, select **Refresh CAN bindings** and explicitly
   choose the network/channel. Refresh never auto-selects or connects.
2. Review the displayed endpoint, channel and bitrate. The existing isolated
   bench and servo-disconnected confirmations are still required for this fixed
   ESP demonstration. Only then use **Connect configured capture**.
3. The native app resolves the exact setup revision before storage preflight
   and opening. A stale/removed binding is refused: refresh and review it rather
   than retrying a failed handshake until it passes.

Configuration is copied at Connect. Later edits cannot retarget that attempt;
its original endpoint and configured network label remain visible. The label
is start intent, not device identity, and is not a new field in the saved trace
format. The current shared lease still allows only one physical session.
Multiple setup entries do not enable concurrent adapters or shared clocks.

Connect starts capture, not transmit authority. Audit, Arm/Disarm, control fault
latches, Stop and file finishing are unchanged. Use the
[saved recording inspector](session-v2-recording.md#open-a-saved-guarded-recording-in-the-desktop-app)
afterwards without reconnecting. The **Advanced manual ESP endpoint** path is
retained for existing development workflows; it is not a generic driver route.

No native hardware operation is available in browser preview. Software tests
use a simulated non-USB second provider, not a Vector SDK or physical interface.
Portable full projects, second-driver integration, simultaneous hardware sessions,
LIN settings and general physical transmit remain separate slices. Existing
native setup operations use the same FD-aware validation as the editor. MCP
can inspect/propose the separate capture definition and operate an explicitly
granted C5 capture; it cannot install or approve its own physical target.
