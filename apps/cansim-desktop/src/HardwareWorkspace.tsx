import { invoke, browserPreview } from "./desktopBridge";
import { useEffect, useRef, useState } from "react";

interface UsbMetadata {
  vendorId: number;
  productId: number;
  serialNumber: string | null;
  manufacturer: string | null;
  product: string | null;
}
interface DeviceCandidate { endpoint: string; usb: UsbMetadata | null; }
interface DeviceInventory { providerKey: string; candidates: DeviceCandidate[]; }
type DiscoveryFailureKind = "backendUnavailable" | "invalidProviderKey" | "invalidEndpoint" | "duplicateEndpoint" | "capacityExceeded";
interface DiscoveryFailure { kind: DiscoveryFailureKind | "desktopBridgeUnavailable"; message: string; }

const failureKinds: string[] = ["backendUnavailable", "invalidProviderKey", "invalidEndpoint", "duplicateEndpoint", "capacityExceeded"];
function discoveryFailure(reason: unknown): DiscoveryFailure {
  if (reason && typeof reason === "object" && "kind" in reason && "message" in reason
    && typeof reason.kind === "string" && failureKinds.includes(reason.kind) && typeof reason.message === "string") {
    return { kind: reason.kind as DiscoveryFailureKind, message: reason.message };
  }
  return { kind: "desktopBridgeUnavailable", message: String(reason) };
}
const reported = (value: string | null | undefined) => value ?? "not reported";
const usbIds = (usb: UsbMetadata | null) => usb
  ? `${usb.vendorId.toString(16).padStart(4, "0")}:${usb.productId.toString(16).padStart(4, "0")}`.toUpperCase()
  : "not reported";

// Discovery presentation is independent of the Operate tools. Inspection does
// not supply their port, establish firmware identity or grant authority.
export function HardwareWorkspace() {
  const [inventory, setInventory] = useState<DeviceInventory | null>(null);
  const [loading, setLoading] = useState(false);
  const [failure, setFailure] = useState<DiscoveryFailure | null>(null);
  const [selectedEndpoint, setSelectedEndpoint] = useState<string | null>(null);
  const generation = useRef(0);
  useEffect(() => () => { generation.current += 1; }, []);

  const refresh = async () => {
    const request = ++generation.current;
    // Clear inspection before scanning: the old endpoint may have disappeared
    // or been reassigned. Failed refresh must not leave an apparently current list.
    setInventory(null);
    setSelectedEndpoint(null);
    setFailure(null);
    setLoading(true);
    try {
      const result = await invoke<DeviceInventory>("list_serial_device_candidates");
      if (request === generation.current) setInventory(result);
    } catch (reason: unknown) {
      if (request === generation.current) setFailure(discoveryFailure(reason));
    } finally {
      // A delayed response (or completion after unmount) must not replace the
      // newer snapshot or clear the newer request's loading indicator.
      if (request === generation.current) setLoading(false);
    }
  };
  const selected = inventory?.candidates.find(candidate => candidate.endpoint === selectedEndpoint);

  return <section className="hardware-workspace" aria-label="Hardware device candidates">
    <header className="hardware-heading"><h1>Hardware</h1><span>Available connections · read-only</span></header>
    <div className="hardware-content">
      <div className="hardware-actions"><h2>Serial candidates</h2><button type="button" onClick={refresh} disabled={loading || browserPreview}>Refresh devices</button></div>
      {browserPreview && <p className="subtitle">Browser preview has no device discovery or serial access. Open the native desktop app to inspect OS candidates.</p>}
      <p className="subtitle">Lists OS-reported endpoints. Refresh or selection does not connect, configure or arm a device.</p>
      <p className="signal-source">USB descriptors do not identify gateway/ECU roles or prove CAN support. macOS cu/tty aliases can name the same connection; candidate count is not physical-device count.</p>
      <div role="status" aria-live="polite">
        {loading ? <p>Listing serial candidates…</p> : failure
          ? <p className="error">Enumeration failed ({failure.kind}): {failure.message}. No current inventory; retry Refresh devices.</p>
          : inventory ? <p>Provider: {inventory.providerKey} · {inventory.candidates.length} candidates · Unverified · refresh snapshot, not live presence</p>
          : <p>Not scanned. Use Refresh devices to list available connections.</p>}
      </div>
      {inventory && (inventory.candidates.length === 0
        ? <p>No serial candidates reported. This is a successful empty listing, not a confirmed absence of CAN hardware.</p>
        : <div className="table-wrap"><table><caption>Unverified connection candidates</caption>
          <thead><tr><th>Inspect</th><th>Endpoint</th><th>USB VID:PID</th><th>USB serial number</th><th>Product</th><th>Verification</th></tr></thead>
          <tbody>{inventory.candidates.map(candidate => <tr key={candidate.endpoint} className={candidate.endpoint === selectedEndpoint ? "selected-row" : ""}>
            <td><input type="radio" name="hardware-inspection" aria-label={`Inspect ${candidate.endpoint}`} checked={candidate.endpoint === selectedEndpoint} onChange={() => setSelectedEndpoint(candidate.endpoint)} /></td>
            <td><code>{candidate.endpoint}</code></td><td>{usbIds(candidate.usb)}</td>
            <td>{reported(candidate.usb?.serialNumber)}</td><td>{reported(candidate.usb?.product)}</td><td>Unverified</td>
          </tr>)}</tbody>
        </table></div>)}
      {selected && <section className="card inspector" aria-label="Candidate inspection"><h2>Inspection only — no connection selected for operation</h2>
        <dl><div><dt>Provider</dt><dd>{inventory?.providerKey}</dd></div><div><dt>Endpoint</dt><dd>{selected.endpoint}</dd></div>
          <div><dt>Reported manufacturer</dt><dd>{reported(selected.usb?.manufacturer)}</dd></div>
          <div><dt>Firmware / CAN capability / ECU role</dt><dd>Not verified by discovery</dd></div></dl>
      </section>}
      <p className="signal-source">Only serial enumeration is installed here. Vector SDK and other providers are future integrations. Configure connection intent separately in CAN network / hardware bindings; inspection here does not change any session.</p>
    </div>
  </section>;
}
