import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { WorkspacePanel, type ProjectedWorkspacePanel } from "./WorkspacePanel";
import { EngineeringChart } from "./EngineeringChart";
import type { ChartSeries } from "./chartModel";

interface Action { id: string; targetTicks: number; }
interface Status { rawSequence: string; atNs: string; targetTicks: number; actualTicks: number; moving: boolean; }
interface Observation { sequence: string; atNs: string; identifier: number; data: number[]; }
interface Snapshot {
  token: string; name: string; phase: "ready" | "running" | "stopped" | "completed" | "faulted";
  virtualTimeNs: string; statusPeriodMs: number; actions: Action[];
  requestedTargetTicks: number | null; latestStatus: Status | null; observations: Observation[];
  totalObservations: string; omittedObservations: string; admittedCommands: number; fault: string | null;
  panel?: ProjectedWorkspacePanel;
  cyclicCommand?: { name: string; signalName: string; periodMs: number; transmittedCommands: string; statusSamples: Status[]; };
}
type Control = { kind: "start" | "stop" | "newRun" } | { kind: "target"; actionId: string } | { kind: "advance"; deltaMs: number };
const ms = (ns: string) => Number(BigInt(ns)) / 1_000_000;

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
  useEffect(() => {
    mounted.current = true;
    setBusy(false);
    return () => {
      // Presentation lifetime never stops/replaces the native owner. Ignore
      // replies from the old lifetime, including React's development replay.
      mounted.current = false; generation.current++; pending.current = false;
    };
  }, []);

  async function request(command: string, args: Record<string, unknown>, expectedToken?: string) {
    if (browserPreview || pending.current || !mounted.current) return;
    pending.current = true; setBusy(true); setError(null);
    const epoch = ++generation.current;
    try {
      const next = await invoke<Snapshot>(command, args);
      if (!mounted.current || epoch !== generation.current) return;
      if (!/^[1-9]\d*$/.test(next.token) || (expectedToken !== undefined && next.token !== expectedToken)) {
        throw new Error("Reply belongs to a different virtual run; refresh before continuing.");
      }
      if (report?.token !== next.token) setSelectedRaw(null);
      setReport(next); setUncertain(false);
    } catch (reason: unknown) {
      if (mounted.current && epoch === generation.current) {
        setError(String(reason));
        // A missing reply is not proof that a native mutation did not happen.
        // Keep Stop/Refresh available, but require a snapshot before more input.
        // A failed initial load can only have installed an inert Ready run;
        // permit reopening it when there is no owned token to refresh yet.
        setUncertain(report !== null);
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
    return request("load_virtual_motor_workspace", { path: generated ? path.trim() : null });
  };
  const control = (action: Control) => {
    if (!report || busy) return;
    if (action.kind === "start" && !mayStart) return;
    if (action.kind === "target" && (!mayTarget || !report.actions.some(a => a.id === action.actionId))) return;
    if (action.kind === "advance" && !mayAdvance) return;
    if (action.kind === "stop" && !running) return;
    if (action.kind === "newRun" && !mayReset) return;
    return request("control_virtual_motor_workspace", { token: report.token, action }, action.kind === "newRun" ? undefined : report.token);
  };
  const refresh = () => {
    if (!report || busy) return;
    return request("get_virtual_motor_workspace", { token: report.token }, report.token);
  };

  if (browserPreview) return <section className="card"><h2>Virtual motor workspace</h2><p>Interactive workspaces are unavailable in browser preview. Open the native desktop app.</p></section>;
  return <section className="card" aria-label="Virtual motor workspace">
    <h2>Virtual motor workspace</h2>
    <p className="subtitle">Virtual only · manual stepping · no hardware. Python defines the workspace; Rust runs it.</p>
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
