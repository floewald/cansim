import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { WorkspacePanel, type ProjectedWorkspacePanel } from "./WorkspacePanel";
import { EngineeringChart } from "./EngineeringChart";
import type { ChartSeries } from "./chartModel";

interface Action { id: string; targetTicks: number; }
interface Status { rawSequence: string; atNs: string; targetTicks: number; actualTicks: number; moving: boolean; }
interface Observation { sequence: string; atNs: string; identifier: number; data: number[]; }
interface Snapshot {
  token: string; revision: string; instanceId: string; sessionRef: string;
  name: string; phase: "ready" | "running" | "stopped" | "completed" | "faulted";
  virtualTimeNs: string; statusPeriodMs: number; actions: Action[];
  requestedTargetTicks: number | null; latestStatus: Status | null; observations: Observation[];
  totalObservations: string; omittedObservations: string; admittedCommands: number; fault: string | null;
  panel?: ProjectedWorkspacePanel;
  cyclicCommand?: { name: string; signalName: string; periodMs: number; transmittedCommands: string; statusSamples: Status[]; };
}
type Control = { kind: "start" | "stop" | "newRun" } | { kind: "target"; actionId: string } | { kind: "advance"; deltaMs: number };
const ms = (ns: string) => Number(BigInt(ns)) / 1_000_000;
interface AiAccess { enabled: boolean; mode: "readOnly" | "virtualControl"; endpoint: string | null; token: string | null; config: string | null; }
const disabledAccess: AiAccess = { enabled: false, mode: "readOnly", endpoint: null, token: null, config: null };

function VirtualAiAccess() {
  const [access, setAccess] = useState<AiAccess>(disabledAccess);
  const [mode, setMode] = useState<AiAccess["mode"]>("readOnly");
  const [busy, setBusy] = useState(false);
  const [shown, setShown] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [known, setKnown] = useState(false);
  const pending = useRef(false);
  const generation = useRef(0);
  const mounted = useRef(false);
  useEffect(() => {
    mounted.current = true;
    const epoch = ++generation.current;
    if (!browserPreview) void invoke<AiAccess>("get_virtual_ai_access", {}).then(next => {
      if (mounted.current && epoch === generation.current) { setAccess(next); setMode(next.mode); setKnown(true); }
    }).catch(reason => { if (mounted.current && epoch === generation.current) setError(String(reason)); });
    return () => { mounted.current = false; generation.current++; pending.current = false; };
  }, []);
  async function change(enabled: boolean) {
    if (browserPreview || !mounted.current || pending.current) return;
    pending.current = true; setBusy(true); setError(null); setShown(false);
    if (!enabled) { setAccess(disabledAccess); setKnown(false); }
    const epoch = ++generation.current;
    try {
      const next = await invoke<AiAccess>(enabled ? "enable_virtual_ai_access" : "disable_virtual_ai_access", enabled ? { mode } : {});
      if (mounted.current && epoch === generation.current) { setAccess(next.enabled ? next : disabledAccess); setMode(next.mode); setKnown(true); }
    } catch (reason) {
      // A lost enable/disable reply is not proof that access did not change.
      // Disable remains available, and an explicit action is never retried.
      if (mounted.current && epoch === generation.current) { setError(String(reason)); setKnown(false); setAccess(disabledAccess); }
    } finally {
      if (mounted.current && epoch === generation.current) { pending.current = false; setBusy(false); }
    }
  }
  async function copy() {
    if (busy || !known || !access.enabled || !access.config || browserPreview) return;
    try { await navigator.clipboard.writeText(access.config); }
    catch (reason) { if (mounted.current) setError(`Could not copy client config: ${String(reason)}`); }
  }
  return <section aria-label="Virtual AI access">
    <h3>AI access · same virtual workspace</h3>
    <p>Connect a compatible local MCP client to the workspace shown here. Access is off by default; no ESP, physical CAN, Arm, reset or flash access is exposed. Disabling AI access does not Stop the simulation.</p>
    <div className="filters">
      <label>Permission<select aria-label="AI access permission" value={mode} disabled={busy || access.enabled} onChange={event => setMode(event.target.value as AiAccess["mode"])}>
        <option value="readOnly">Read-only inspection</option><option value="virtualControl">Virtual simulation control</option>
      </select></label>
      <button onClick={() => change(true)} disabled={busy || access.enabled || !known}>Enable AI access</button>
      <button onClick={() => change(false)} disabled={busy}>Disable AI access</button>
    </div>
    <p>AI access: {!known ? "unknown; Disable is available to revoke access explicitly" : access.enabled ? `enabled · ${access.mode === "readOnly" ? "read-only" : "virtual control"}` : "disabled"}.</p>
    {error && <p className="error" role="alert">AI access: {error}</p>}
    {access.enabled && <>
      <p>Connection details contain a private credential. Share only with trusted local clients; their model provider may receive workspace content.</p>
      <button onClick={() => setShown(!shown)} disabled={busy}>{shown ? "Hide AI connection details" : "Show AI connection details"}</button>
      <button onClick={copy} disabled={busy || !access.config}>Copy AI client config</button>
      {shown && <div><p>Endpoint: {access.endpoint}</p><p>Credential: <code>{access.token}</code></p><pre>{access.config}</pre></div>}
    </>}
  </section>;
}

export function VirtualMotorWorkspace() {
  const [path, setPath] = useState("");
  const [report, setReport] = useState<Snapshot | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [uncertain, setUncertain] = useState(false);
  const [selectedRaw, setSelectedRaw] = useState<string | null>(null);
  const pending = useRef(false);
  const generation = useRef(0);
  const mounted = useRef(false);
  const latest = useRef<Snapshot | null>(null);

  function accept(next: Snapshot, expected?: Snapshot, replacing = false) {
    if (!/^[1-9]\d*$/.test(next.token) || !/^[1-9]\d*$/.test(next.revision) || !next.instanceId || !next.sessionRef) {
      throw new Error("Invalid virtual owner identity; recover before continuing.");
    }
    if (expected && (next.instanceId !== expected.instanceId || (!replacing && next.token !== expected.token))) {
      throw new Error("Reply belongs to a different virtual run; recover before continuing.");
    }
    const previous = latest.current;
    // Revision belongs to the owner, not the run: replacements also advance it.
    // A delayed passive read must never rewind the UI behind a newer result.
    if (previous?.instanceId === next.instanceId && BigInt(next.revision) < BigInt(previous.revision)) return false;
    if (previous?.instanceId !== next.instanceId || previous?.sessionRef !== next.sessionRef) setSelectedRaw(null);
    latest.current = next; setReport(next); return true;
  }
  useEffect(() => {
    mounted.current = true;
    setBusy(false);
    let active = true, polling = false;
    const poll = async () => {
      if (browserPreview || !active || polling || pending.current) return;
      polling = true;
      const epoch = generation.current;
      try {
        const next = await invoke<Snapshot>("get_virtual_motor_workspace", { token: null });
        if (active && epoch === generation.current) accept(next);
      } catch (reason) {
        if (!active || epoch !== generation.current) return;
        if (!latest.current && ["no virtual workspace is open", "Error: no virtual workspace is open"].includes(String(reason))) return;
        // Passive recovery may show new facts, never acknowledge an uncertain
        // mutation or clear its error/guard without an explicit user refresh.
        setError(previous => previous ?? String(reason)); setUncertain(true);
      } finally { polling = false; }
    };
    void poll();
    const timer = browserPreview ? null : window.setInterval(poll, 500);
    return () => {
      // Presentation lifetime never stops/replaces the native owner. Ignore
      // replies from the old lifetime, including React's development replay.
      active = false;
      if (timer !== null) window.clearInterval(timer);
      mounted.current = false; generation.current++; pending.current = false;
    };
  }, []);

  async function request(command: string, args: Record<string, unknown>, expected?: Snapshot, replacing = false) {
    if (browserPreview || pending.current || !mounted.current) return;
    pending.current = true; setBusy(true); setError(null);
    const epoch = ++generation.current;
    try {
      const next = await invoke<Snapshot>(command, args);
      if (!mounted.current || epoch !== generation.current) return;
      if (accept(next, expected, replacing)) setUncertain(false);
    } catch (reason: unknown) {
      if (mounted.current && epoch === generation.current) {
        setError(String(reason));
        // A missing reply is not proof that a native mutation did not happen.
        // Keep Stop/Refresh available, but require a snapshot before more input.
        // A failed initial load can only have installed an inert Ready run;
        // permit reopening it when there is no owned token to refresh yet.
        setUncertain(latest.current !== null);
      }
    } finally {
      if (mounted.current && epoch === generation.current) { pending.current = false; setBusy(false); }
    }
  }
  const running = report?.phase === "running";
  const mayOpen = !busy && !running && !uncertain;
  const mayStart = !busy && !uncertain && report?.phase === "ready";
  const mayTarget = !busy && !uncertain && running && report.admittedCommands < 256;
  const mayAdvance = !busy && !uncertain && running && ms(report.virtualTimeNs) <= 59_900;
  const terminal = report && ["stopped", "completed", "faulted"].includes(report.phase);
  const mayReset = !busy && !uncertain && terminal;
  const open = (generated: boolean) => {
    if (!mayOpen || (generated && !path.trim())) return;
    return request("load_virtual_motor_workspace", { path: generated ? path.trim() : null, expectedRevision: latest.current?.revision ?? "0" });
  };
  const control = (action: Control) => {
    if (!report || busy) return;
    if (action.kind === "start" && !mayStart) return;
    if (action.kind === "target" && (!mayTarget || !report.actions.some(a => a.id === action.actionId))) return;
    if (action.kind === "advance" && !mayAdvance) return;
    if (action.kind === "stop" && !running) return;
    if (action.kind === "newRun" && !mayReset) return;
    if (action.kind === "stop" && uncertain) return stopUncertain(report);
    return request("control_virtual_motor_workspace", { token: report.token, action, expectedRevision: report.revision }, report, action.kind === "newRun");
  };
  async function stopUncertain(expected: Snapshot) {
    if (pending.current || !mounted.current || browserPreview) return;
    pending.current = true; setBusy(true);
    const epoch = ++generation.current;
    try {
      const current = await invoke<Snapshot>("get_virtual_motor_workspace", { token: null });
      if (!mounted.current || epoch !== generation.current) return;
      if (current.instanceId !== expected.instanceId || current.sessionRef !== expected.sessionRef) {
        throw new Error("The virtual run changed. Recover the current workspace before choosing Stop; no replacement was stopped.");
      }
      accept(current, expected);
      if (current.phase !== "running") { setUncertain(false); setError(null); return; }
      const next = await invoke<Snapshot>("control_virtual_motor_workspace", { token: current.token, expectedRevision: current.revision, action: { kind: "stop" } });
      if (!mounted.current || epoch !== generation.current) return;
      if (accept(next, current)) { setUncertain(false); setError(null); }
    } catch (reason) {
      if (mounted.current && epoch === generation.current) { setError(String(reason)); setUncertain(true); }
    } finally {
      if (mounted.current && epoch === generation.current) { pending.current = false; setBusy(false); }
    }
  }
  const refresh = () => {
    if (!report || busy) return;
    return request("get_virtual_motor_workspace", { token: null });
  };

  if (browserPreview) return <section className="card"><h2>Virtual motor workspace</h2><p>Interactive workspaces are unavailable in browser preview. Open the native desktop app.</p></section>;
  return <section className="card" aria-label="Virtual motor workspace">
    <h2>Virtual motor workspace</h2>
    <p className="subtitle">Virtual only · manual stepping · no hardware. Python defines the workspace; Rust runs it.</p>
    <VirtualAiAccess />
    <div className="filters">
      <button onClick={() => open(false)} disabled={!mayOpen}>Open example</button>
      <button onClick={() => request("get_virtual_motor_workspace", { token: null })} disabled={busy}>Recover current virtual workspace</button>
      <label>Generated workspace path<input aria-label="Generated workspace path" value={path} disabled={!mayOpen} placeholder="Absolute path to bench.json" onChange={event => setPath(event.target.value)} /></label>
      <button onClick={() => open(true)} disabled={!mayOpen || !path.trim()}>Open generated workspace</button>
    </div>
    {error && <p className="error" role="alert">Virtual workspace: {error}</p>}
    {uncertain && <p className="warning">Snapshot may be stale. Refresh before further input; Stop remains available for a running virtual run.</p>}
    {!report && <p>Open the bundled example or a generated version1/version2/version3 motor-target-v1 workspace. Opening does not start it.</p>}
    {report && <>
      <h3>{report.name}</h3>
      <p>Run #{report.token} · {report.phase} · {ms(report.virtualTimeNs)} ms virtual time · status every {report.statusPeriodMs} ms</p>
      <p className="subtitle">Shared UI/MCP session: {report.sessionRef} · revision {report.revision}. External actions refresh here; only explicit Advance changes virtual time.</p>
      <div className="filters" aria-label="Host virtual run controls">
        <button onClick={() => control({ kind: "start" })} disabled={!mayStart}>Start virtual run</button>
        {!report.panel && report.actions.map(action => <button key={action.id} aria-label={`Target ${action.id}`} onClick={() => control({ kind: "target", actionId: action.id })} disabled={!mayTarget}>{action.id} → target {action.targetTicks} ticks</button>)}
        <button onClick={() => control({ kind: "advance", deltaMs: 100 })} disabled={!mayAdvance}>Advance 100 ms</button>
        <button onClick={() => control({ kind: "stop" })} disabled={busy || !running}>Stop virtual run</button>
        <button onClick={() => control({ kind: "newRun" })} disabled={!mayReset}>New virtual run</button>
        <button onClick={refresh} disabled={busy}>Refresh virtual snapshot</button>
      </div>
      <p className="subtitle">Targets are fixed positions, not held direction buttons. {report.cyclicCommand
        ? `${report.cyclicCommand.name} stages the latest input for each ${report.cyclicCommand.periodMs} ms deadline, with no transmission until an input is staged. Receipt applies at the next strictly future 10 ms plant tick.`
        : "Input applies at the next 10 ms plant tick."} Only Advance moves virtual time. Stop freezes this run; New run clears its history. Limit:60 s /256 input actions.</p>
      {report.fault && <p className="error">Run fault: {report.fault}</p>}
      {report.panel ? <>
        <WorkspacePanel panel={report.panel} targetEnabled={!!mayTarget} onAction={actionId => control({kind:"target", actionId})} />
        <p className="subtitle">Readouts belong to this run. Reported values are retained simulated status, not live freshness or measured shaft feedback.</p>
      </> : <dl>
        <dt>Requested target</dt><dd>{report.requestedTargetTicks === null ? "None" : `${report.requestedTargetTicks} ticks`}</dd>
        <dt>Reported target</dt><dd>{report.latestStatus ? `${report.latestStatus.targetTicks} ticks` : "No status received yet"}</dd>
        <dt>Reported actual</dt><dd>{report.latestStatus ? `${report.latestStatus.actualTicks} ticks` : "No status received yet"}</dd>
      </dl>}
      <p className="subtitle">All numeric readouts use fixture ticks0..1000, not degrees or measured shaft feedback. Status availability is historical receipt, not live health.</p>
      {report.latestStatus && <p>Simulated status at {ms(report.latestStatus.atNs)} ms · raw #{report.latestStatus.rawSequence} · {report.latestStatus.moving ? "moving" : "not moving"}. Ticks0..1000, not degrees or measured shaft feedback.</p>}
      {report.cyclicCommand && <>
        <p>{report.cyclicCommand.signalName} · standard Classic CAN 0x100 / DLC3 · {report.cyclicCommand.transmittedCommands} cyclic command frames. Actions stage input; they are not sent-frame receipts.</p>
        <EngineeringChart key={`cyclic:${report.token}`} series={([['actualTicks', 'Reported model position', '#4c94ff'], ['targetTicks', 'Reported target', '#e9b44c']] as const).map(([field, label, colour]): ChartSeries => ({
          id: field, label, colour, unit: 'ticks', minimum: 0, maximum: 1000, interpolation: 'step',
          samples: report.cyclicCommand!.statusSamples.map(sample => ({timeMs: ms(sample.atNs), value: sample[field], rawSequence: sample.rawSequence, segment: report.token})),
        }))} selectedSequence={selectedRaw} onSelect={setSelectedRaw} sourceLabel="Virtual ECU-reported status · bounded raw window · no hardware" timeLabel="Virtual time (ms)" />
        {selectedRaw && <p>Selected raw #{selectedRaw}{report.observations.some(raw => raw.sequence === selectedRaw) ? ' in the trace below.' : ' is outside this display window.'}</p>}
      </>}
      <p>{report.totalObservations} original virtual observations · {report.admittedCommands} admitted {report.cyclicCommand ? 'input actions' : 'commands'}.</p>
      <p>{report.omittedObservations} earlier observations omitted from this display (last64 only); not CAN loss. A status raw reference may be outside this window.</p>
      <div className="table-wrap"><table><caption>Original logical observations · standard Classic CAN · motor-target-v1</caption><thead><tr><th>Raw sequence</th><th>Virtual time</th><th>CAN ID</th><th>Data (hex)</th></tr></thead><tbody>
        {report.observations.map(raw => <tr key={raw.sequence}><td>#{raw.sequence}</td><td>{ms(raw.atNs)} ms</td><td>0x{raw.identifier.toString(16).padStart(3, "0")}</td><td><code>{raw.data.map(value => value.toString(16).padStart(2, "0")).join(" ")}</code></td></tr>)}
      </tbody></table></div>
    </>}
  </section>;
}
