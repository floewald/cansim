# Configure a CAN network / hardware binding

This first setup keeps desired bindings in the **current native app process**.
It is not a saved project, live hardware inventory, firmware certificate or
permission to transmit. Restarting the app loses these bindings.

## Hardware

1. Open **Hardware** and select **Refresh CAN bindings** in the binding editor.
   This reads local configuration only; it does not scan USB or open a device.
2. Enter a logical network name, choose an installed provider and enter its
   endpoint, channel and desired nominal bitrate. Select **Save CAN binding**.
   Saving the same network name replaces its previous binding. Edit or Remove
   affects configuration only, not running attempts.
3. The installed **ESP32 guarded v2** backend currently accepts only Classic
   CAN, channel `0`, nominal `500000` bit/s and the existing guarded firmware
   profile. These are backend limits, not measured device capabilities. Changing
   the form cannot reprogram or configure the controller.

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

## Operate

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
Persistent projects, second-driver integration, simultaneous hardware sessions,
CAN FD/LIN settings and general physical transmit are separate slices.
