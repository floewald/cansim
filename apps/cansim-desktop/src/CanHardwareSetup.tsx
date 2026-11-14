import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";

interface Binding { network: string; providerKey: string; endpoint: string; channel: number; nominalBitrateBps: number; dataBitrateBps?: number; }
interface Provider { key: string; label: string; installed: boolean; detail: string; }
interface Setup { revision: string; bindings: Binding[]; providers: Provider[]; }
export interface ConfiguredCanSelection { network: string; setupRevision: string; description?: string; }
const decimal = (s: unknown): s is string => typeof s === "string" && /^(0|[1-9]\d{0,19})$/.test(s) && BigInt(s) <= 0xffffffffffffffffn;
const text = (s: unknown, max: number): s is string => typeof s === "string" && s.length > 0 && s.length <= max && s.trim() === s && !/[\x00-\x1f\x7f]/.test(s);
const uint = (n: unknown, max: number): n is number => typeof n === "number" && Number.isInteger(n) && n >= 0 && n <= max;
const validBinding = (b: Binding) => b && text(b.network, 64) && text(b.providerKey, 64) && text(b.endpoint, 256) && uint(b.channel, 255) && uint(b.nominalBitrateBps, 0xffffffff) && b.nominalBitrateBps > 0 && (b.dataBitrateBps === undefined || (uint(b.dataBitrateBps, 0xffffffff) && b.dataBitrateBps > 0));
function checked(value: Setup): Setup {
  if (!value || !decimal(value.revision) || !Array.isArray(value.bindings) || value.bindings.length > 16 || !value.bindings.every(validBinding)
    || new Set(value.bindings.map(b => b.network)).size !== value.bindings.length
    || !Array.isArray(value.providers) || value.providers.length > 16 || !value.providers.every(p => p && text(p.key, 64) && text(p.label, 128) && text(p.detail, 2048) && typeof p.installed === "boolean")
    || new Set(value.providers.map(p => p.key)).size !== value.providers.length) throw new Error("Invalid CAN setup snapshot");
  return value;
}
function useSetup(enabled = true) {
  const [view, setView] = useState<Setup | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const latest = useRef<Setup | null>(null), active = useRef<symbol | null>(null), mounted = useRef(true), allowed = useRef(enabled);
  allowed.current = enabled;
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; active.current = null; }; }, []);
  useEffect(() => { if (!enabled) { active.current = null; latest.current = null; setView(null); setBusy(false); } }, [enabled]);
  const run = async (command = "get_can_hardware_setup", args?: Record<string, unknown>) => {
    if (browserPreview || !mounted.current || !allowed.current || active.current) return;
    if (command !== "get_can_hardware_setup" && (!latest.current || args?.expectedRevision !== latest.current.revision)) return;
    const request = Symbol(); active.current = request; setBusy(true); setError(null); setNotice(null);
    // A failed or uncertain mutation is not a usable configuration snapshot.
    // The next operation must explicitly Refresh; there is no automatic retry.
    latest.current = null; setView(null);
    try {
      const result = checked(await invoke<Setup>(command, args));
      if (!mounted.current || active.current !== request || !allowed.current) return;
      if (command !== "get_can_hardware_setup" && result.revision !== String(BigInt(String(args?.expectedRevision)) + (command === "store_can_hardware_setup" ? 0n : 1n))) throw new Error("Invalid CAN setup revision receipt");
      latest.current = result; setView(result);
      if (command === "store_can_hardware_setup") setNotice("Saved setup snapshot. Loading is explicit; endpoints still need review after restart.");
      if (command === "load_can_hardware_setup") setNotice("Loaded saved setup. Review before connecting; running attempts are unchanged.");
    } catch (reason: unknown) {
      if (mounted.current && active.current === request) setError(String(reason));
    } finally {
      if (mounted.current && active.current === request) { active.current = null; setBusy(false); }
    }
  };
  return { view, busy, error, notice, run, latest, mounted, allowed };
}

// This is a candidate picker, not role/firmware detection. Enumeration never
// opens a port, and a refresh must not silently replace the operator's endpoint.
export function SerialEndpointPicker({disabled, value, onChange}: {disabled:boolean; value:string; onChange:(endpoint:string)=>void}) {
  const [endpoints, setEndpoints] = useState<{endpoint:string; label:string}[]>([]);
  const [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const active = useRef<symbol | null>(null), enabled = useRef(!disabled), mounted = useRef(true);
  const currentEndpoints = useRef(endpoints); currentEndpoints.current = endpoints;
  enabled.current = !disabled;
  useEffect(() => {mounted.current = true;return () => {mounted.current = false;active.current = null;};}, []);
  useEffect(() => {if (disabled) {active.current = null;setBusy(false);setEndpoints([]);}}, [disabled]);
  const refresh = async () => {
    if (browserPreview || !enabled.current || !mounted.current || active.current) return;
    const token = Symbol();active.current = token;currentEndpoints.current = [];setBusy(true);setError(null);setEndpoints([]);
    try {
      const v = await invoke<{candidates:{endpoint:string; usb:{product:string|null;serialNumber:string|null}|null}[]}>("list_serial_device_candidates");
      if (!Array.isArray(v?.candidates) || v.candidates.length > 256
        || !v.candidates.every(c => c && text(c.endpoint,256))
        || new Set(v.candidates.map(c => c.endpoint)).size !== v.candidates.length) throw new Error("Invalid endpoint inventory");
      if (mounted.current && enabled.current && active.current === token) setEndpoints(v.candidates.map(c => ({endpoint:c.endpoint,
        label:`${c.usb?.product ?? "Serial device"}${c.usb?.serialNumber ? ` · ${c.usb.serialNumber}` : ""} · ${c.endpoint}`})));
    } catch (reason:unknown) {if (mounted.current && active.current === token) setError(String(reason));}
    finally {if (mounted.current && active.current === token) {active.current = null;setBusy(false);}}
  };
  return <div className="toolbar" aria-label="Endpoint candidates">
    <button disabled={browserPreview || disabled || busy} onClick={refresh}>Find serial endpoints</button>
    <select aria-label="Detected endpoint" disabled={browserPreview || disabled || busy} value={endpoints.some(e => e.endpoint === value) ? value : ""}
      onChange={e => {if (enabled.current && !active.current && currentEndpoints.current === endpoints && endpoints.some(c => c.endpoint === e.target.value)) onChange(e.target.value);}}>
      <option value="">Choose an unverified device</option>{endpoints.map(e => <option key={e.endpoint} value={e.endpoint}>{e.label}</option>)}
    </select>
    {error && <span role="alert">Endpoint listing: {error}</span>}
    <span className="signal-source">USB names are not gateway/ECU identity. Full endpoint is copied only after selection.</span>
  </div>;
}

export function CanHardwareSetup() {
  const model = useSetup();
  const [draft, setDraft] = useState({ network: "CAN1", providerKey: "", endpoint: "", channel: "0", bitrate: "500000", dataBitrate: "2000000" });
  const fd = draft.providerKey === "esp32-c5-wire3-rx";
  const binding: Binding = { ...(fd ? {dataBitrateBps: Number(draft.dataBitrate)} : {}), network: draft.network, providerKey: draft.providerKey, endpoint: draft.endpoint, channel: Number(draft.channel), nominalBitrateBps: Number(draft.bitrate) };
  const provider = model.view?.providers.find(p => p.key === draft.providerKey);
  const valid = /^\d+$/.test(draft.channel) && /^\d+$/.test(draft.bitrate) && (!fd || /^\d+$/.test(draft.dataBitrate)) && validBinding(binding) && provider?.installed;
  const disabled = browserPreview || model.busy || !model.view;
  return <section className="card" aria-label="CAN hardware setup">
    <h2>CAN network / hardware bindings</h2>
    <p className="signal-source">Desired settings · current app session, with explicit local Save/Load below. Not a portable project or verified device capability. Configuration does not connect, apply hardware settings or arm.</p>
    <button disabled={browserPreview || model.busy} onClick={() => model.run()}>Refresh CAN bindings</button>
    <button disabled={disabled} onClick={() => model.view && model.run("store_can_hardware_setup", { expectedRevision: model.view.revision })}>Save setup to disk</button>
    <button disabled={disabled} onClick={() => model.view && model.run("load_can_hardware_setup", { expectedRevision: model.view.revision })}>Load saved setup (replace current)</button>
    <p className="signal-source">Save overwrites the one local saved setup. Load replaces the current bindings after validation; neither runs automatically. Draft fields must first be applied with Save CAN binding.</p>
    {model.notice && <p role="status">{model.notice}</p>}
    {model.busy && <p role="status">Waiting for setup…</p>}
    {model.error && <p role="alert" className="error">CAN setup only: {model.error}. Refresh CAN bindings before another change.</p>}
    <SerialEndpointPicker disabled={disabled} value={draft.endpoint} onChange={endpoint => setDraft({...draft, endpoint})}/>
    <div className="toolbar">
      <label>Logical CAN network <input aria-label="Logical CAN network" value={draft.network} disabled={disabled} onChange={e => setDraft({ ...draft, network: e.target.value })}/></label>
      <label>Provider <select aria-label="CAN provider" value={draft.providerKey} disabled={disabled} onChange={e => setDraft({ ...draft, providerKey: e.target.value })}>
        <option value="">Choose provider</option>{model.view?.providers.map(p => <option key={p.key} value={p.key} disabled={!p.installed}>{p.label}{p.installed ? "" : " — not installed"}</option>)}
      </select></label>
      <label>Endpoint <input aria-label="CAN endpoint" value={draft.endpoint} disabled={disabled} onChange={e => setDraft({ ...draft, endpoint: e.target.value })}/></label>
      <label>Channel <input aria-label="CAN channel" inputMode="numeric" value={draft.channel} disabled={disabled} onChange={e => setDraft({ ...draft, channel: e.target.value })}/></label>
      <label>Nominal bit/s <input aria-label="CAN nominal bitrate" inputMode="numeric" value={draft.bitrate} disabled={disabled} onChange={e => setDraft({ ...draft, bitrate: e.target.value })}/></label>
      {fd && <label>Data bit/s <input aria-label="CAN data bitrate" inputMode="numeric" value={draft.dataBitrate} disabled={disabled} onChange={e => setDraft({ ...draft, dataBitrate: e.target.value })}/></label>}
      <button disabled={disabled || !valid} onClick={() => valid && model.view ? model.run("save_can_hardware_binding", { expectedRevision: model.view.revision, binding }) : undefined}>Save CAN binding</button>
    </div>
    {provider && <p className="signal-source">{provider.detail}</p>}
    <p className="signal-source">Save replaces the binding with the same network name. Multiple ECUs may share one network; a binding is not an ECU. Existing attempts keep their original target. Multiple definitions do not enable concurrent physical sessions.</p>
    {model.view && <>
      <p>Setup revision {model.view.revision} · {model.view.bindings.length}/16 bindings</p>
      {model.view.providers.filter(p => !p.installed).map(p => <p key={p.key} className="signal-source">{p.label}: {p.detail}</p>)}
      <div className="table-wrap"><table><caption>Configured intent — not live hardware status</caption>
        <thead><tr><th>Network</th><th>Provider</th><th>Endpoint</th><th>Channel</th><th>Nominal bit/s</th><th>Data bit/s</th><th>Actions</th></tr></thead>
        <tbody>{model.view.bindings.map(b => <tr key={b.network}><td>{b.network}</td><td>{b.providerKey}</td><td>{b.endpoint}</td><td>{b.channel}</td><td>{b.nominalBitrateBps}</td><td>{b.dataBitrateBps ?? "— (Classic CAN)"}</td><td>
          <button onClick={() => setDraft({ network: b.network, providerKey: b.providerKey, endpoint: b.endpoint, channel: String(b.channel), bitrate: String(b.nominalBitrateBps), dataBitrate: String(b.dataBitrateBps ?? 2000000) })}>Edit {b.network}</button>
          <button disabled={model.busy} onClick={() => model.view && model.run("remove_can_hardware_binding", { expectedRevision: model.view.revision, network: b.network })}>Remove {b.network}</button>
        </td></tr>)}</tbody>
      </table></div>
    </>}
  </section>;
}

interface ConnectionProps { disabled: boolean; locked?: boolean; connectAllowed: boolean; onConnect: (selection: ConfiguredCanSelection) => Promise<void>; }
export function ConfiguredCanConnection({ disabled, locked = false, connectAllowed, onConnect }: ConnectionProps) {
  const model = useSetup(!disabled);
  const [network, setNetwork] = useState(""), [connecting, setConnecting] = useState(false);
  const [connectionError, setConnectionError] = useState<string | null>(null);
  const inFlight = useRef(false), currentAllowed = useRef(connectAllowed && !locked); currentAllowed.current = connectAllowed && !locked;
  const binding = model.view?.bindings.find(b => b.network === network && model.view?.providers.some(p => p.key === b.providerKey && p.installed));
  // This component dispatches only the existing guarded-v2 owner. A configured
  // FD provider is not permission to send its endpoint into that Classic path.
  const guarded = binding?.providerKey === "esp32-guarded-v2" && binding.dataBitrateBps === undefined;
  const connect = async () => {
    if (browserPreview || disabled || !model.allowed.current || !currentAllowed.current || !model.mounted.current || inFlight.current || !guarded || !binding || !model.view || model.latest.current !== model.view) return;
    inFlight.current = true; setConnecting(true); setConnectionError(null);
    try { await onConnect({ network: binding.network, setupRevision: model.view.revision,
      description:`${binding.network} · ${binding.endpoint} · channel ${binding.channel} · ${binding.nominalBitrateBps} bit/s` }); }
    catch (reason: unknown) { if (model.mounted.current) setConnectionError(String(reason)); }
    finally { inFlight.current = false; if (model.mounted.current) setConnecting(false); }
  };
  return <section className="measurement-channel" aria-label="Configured CAN connection">
    <div className="toolbar">
      <button disabled={browserPreview || disabled || locked || model.busy || connecting} onClick={() => { setNetwork(""); return model.run(); }}>Refresh CAN bindings</button>
      <select aria-label="Configured CAN channel" value={network} disabled={browserPreview || disabled || locked || model.busy || connecting} onChange={e => setNetwork(e.target.value)}>
        <option value="">Choose a configured channel</option>{model.view?.bindings.map(b => <option key={b.network} value={b.network}>{b.network} · {b.providerKey} · {b.endpoint} / {b.channel}</option>)}
      </select>
      <button className="wb-command-primary wb-command-start" aria-label="Start configured measurement" disabled={browserPreview || disabled || locked || !connectAllowed || model.busy || connecting || !binding || !guarded} onClick={connect}>Start measurement</button>
    </div>
    {binding && <p className="signal-source">Next connection intent: {binding.network} · {binding.endpoint} · channel {binding.channel} · {binding.dataBitrateBps === undefined ? `Classic CAN ${binding.nominalBitrateBps} bit/s` : `CAN FD ${binding.nominalBitrateBps} nominal / ${binding.dataBitrateBps} data bit/s`}</p>}
    {binding && !guarded && <p role="status">C5 capture is not available in this Classic CAN view. Its configuration is saved; use the explicit wire3 commissioning command until product capture is integrated.</p>}
    {model.error && <p role="alert" className="error">CAN setup only: {model.error}</p>}
    {connectionError && <p role="alert" className="error">Connection request failed: {connectionError}. No completion assumed; inspect owned attempts before reconnecting.</p>}
    {!binding && <p className="signal-source">Choose a channel from Hardware, then Start. Refresh and selection never connect or grant TX.</p>}
  </section>;
}
