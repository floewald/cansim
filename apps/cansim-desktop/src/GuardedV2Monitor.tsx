import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";

interface Observation {
  recordIndex: string; identifier: string; extended: boolean; frameForm: string;
  payload: number[] | null; deviceTimeUs: string;
}
interface Snapshot {
  attemptId: string; port: string; destination: string; operation: string;
  connected: boolean; joined: boolean; sourceState: string | null;
  armed: boolean; disarmConfirmed: boolean; auditFinished: boolean;
  captureStopConfirmed: boolean | null; sourceOmittedRecords: string | null;
  sourceOmittedBytes: string | null; receiptKind: string;
  error: string | null; totalRecords: string; displayOmitted: string; observations: Observation[];
}

// Native ownership outlives this view. Mount, navigation and polling never
// connect or close a device; one explicit native attempt owns all intake.
export function GuardedV2Monitor() {
  const [port, setPort] = useState("");
  const [isolated, setIsolated] = useState(false);
  const [servoAbsent, setServoAbsent] = useState(false);
  const [report, setReport] = useState<Snapshot | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [statusUnavailable, setStatusUnavailable] = useState(false);
  const inFlight = useRef(false), epoch = useRef(0), mounted = useRef(true);
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; epoch.current++; }; }, []);
  const accept = (value: Snapshot, expected?: string) => {
    if (expected && value.attemptId !== expected) throw new Error("Reply belongs to a different guarded attempt");
    if (!Array.isArray(value.observations) || value.observations.length > 128) throw new Error("Invalid bounded guarded snapshot");
    setReport(value); setStatusUnavailable(false);
  };
  useEffect(() => {
    if (browserPreview || !report || report.joined) return;
    let canceled = false, polling = false;
    const id = report.attemptId;
    const timer = window.setInterval(async () => {
      if (inFlight.current || polling) return;
      polling = true; const request = epoch.current;
      try {
        const value = await invoke<Snapshot>("get_guarded_v2_monitor", { attemptId: id });
        if (!canceled && mounted.current && request === epoch.current) accept(value, id);
      } catch (reason: unknown) {
        if (!canceled && mounted.current && request === epoch.current) { setError(String(reason)); setStatusUnavailable(true); }
      } finally { polling = false; }
    }, 500);
    return () => { canceled = true; window.clearInterval(timer); };
  }, [report?.attemptId, report?.joined]);
  const run = async (command: string) => {
    if (browserPreview || inFlight.current) return;
    const starting = command === "start_guarded_v2_monitor", listing = command === "list_guarded_v2_monitors";
    if (starting && (!port.trim() || port !== port.trim() || !isolated || !servoAbsent || (report && !report.joined))) return;
    if (!starting && !listing && (!report || report.operation !== "idle")) return;
    if (command === "stop_guarded_v2_capture" && (!report?.connected || report.joined || statusUnavailable)) return;
    if (command === "close_guarded_v2_monitor" && report?.joined) return;
    if (command === "finish_guarded_v2_audit" && (!report?.joined || report.auditFinished)) return;
    inFlight.current = true; const request = ++epoch.current;
    setBusy(true); setError(null);
    try {
      const value = await invoke<Snapshot | Snapshot[]>(command, starting ? { request: {
        port, profile: "session-v2-guarded", isolatedBench: isolated, servoDisconnected: servoAbsent,
      } } : listing ? undefined : { attemptId: report!.attemptId });
      if (!mounted.current || request !== epoch.current) return;
      if (listing) {
        const rows = value as Snapshot[];
        if (!Array.isArray(rows) || rows.length > 8) throw new Error("Invalid attempt inventory");
        if (rows.length) accept(rows.at(-1)!);
      } else accept(value as Snapshot, starting ? undefined : report!.attemptId);
      if (starting) { setIsolated(false); setServoAbsent(false); }
    } catch (reason: unknown) {
      if (mounted.current && request === epoch.current) setError(String(reason));
    } finally {
      if (mounted.current && request === epoch.current) { inFlight.current = false; setBusy(false); }
    }
  };
  const idle = report?.operation === "idle";
  return <section className="card" aria-label="Guarded-v2 gateway monitor">
    <h2>Gateway connection · guarded v2</h2>
    <p className="signal-source">Adapter 1 · channel 0 · Classic CAN 500,000 bit/s · session-v2-guarded firmware required</p>
    <p>Connect starts capture, not transmit permission. No transmit controls in this slice.</p>
    {browserPreview && <p>Hardware connection is unavailable in browser preview.</p>}
    <div className="toolbar">
      <label>Gateway endpoint <input aria-label="Gateway endpoint" value={port} onChange={e => setPort(e.target.value)} disabled={busy || !!(report && !report.joined)} placeholder="/dev/cu.…" /></label>
      <button onClick={() => run("start_guarded_v2_monitor")} disabled={browserPreview || busy || !port || !isolated || !servoAbsent || !!(report && !report.joined)}>Connect capture</button>
      <button onClick={() => run("list_guarded_v2_monitors")} disabled={browserPreview || busy}>Refresh owned attempts</button>
    </div>
    <p><label><input type="checkbox" aria-label="Isolated Classic CAN bench confirmed" checked={isolated} onChange={e => setIsolated(e.target.checked)} /> Isolated Classic CAN bench confirmed</label></p>
    <p><label><input type="checkbox" aria-label="Servo disconnected and unpowered confirmed" checked={servoAbsent} onChange={e => setServoAbsent(e.target.checked)} /> Servo disconnected and unpowered confirmed</label></p>
    {error && <p role="alert" className="error">{error}</p>}
    {busy && <p role="status">Waiting for native operation… No completion assumed.</p>}
    {report && <>
      <p role="status">{statusUnavailable ? "Status unavailable — last snapshot only" : report.joined ? "Resource closed — historical snapshot" : report.connected ? report.sourceState : "Source closed — explicit resource join still required"}</p>
      {report.error && <p role="alert" className="error">{report.error}</p>}
      <dl><div><dt>Attempt / endpoint</dt><dd>{report.attemptId} · {report.port}</dd></div>
        <div><dt>Command audit directory</dt><dd>{report.destination}</dd></div>
        <div><dt>Audit</dt><dd>{report.auditFinished ? "Audit finalized" : "Not finalized"} · separate from optional full trace (not attached here)</dd></div>
        <div><dt>Source closure evidence</dt><dd>{report.receiptKind} · Capture Stop: {report.captureStopConfirmed === null ? "not confirmed by a closed receipt" : report.captureStopConfirmed ? "confirmed" : "not confirmed"} · omitted records/bytes: {report.sourceOmittedRecords ?? "unknown"}/{report.sourceOmittedBytes ?? "unknown"}</dd></div>
        <div><dt>Authority</dt><dd>{report.armed && !statusUnavailable ? "Last observed armed" : "No live transmit permission shown"} · Disarm confirmation: {report.disarmConfirmed ? "observed, historical after close" : "not observed"}</dd></div></dl>
      <div className="toolbar">
        <button onClick={() => run("stop_guarded_v2_capture")} disabled={busy || !idle || !report.connected || report.joined || statusUnavailable}>Stop capture</button>
        <button onClick={() => run("close_guarded_v2_monitor")} disabled={busy || !idle || report.joined}>Close resources</button>
        <button onClick={() => run("finish_guarded_v2_audit")} disabled={busy || !idle || !report.joined || report.auditFinished}>Finish command audit</button>
      </div>
      <p className="signal-source">Capture Stop is not Disarm. Resource closure and Disarm do not prove actuator stop. No automatic recovery or retry.</p>
      <p>{report.totalRecords} original records observed; {report.displayOmitted} older records outside this display. Table replaces its bounded snapshot; it does not append indefinitely.</p>
      <div className="table-wrap"><table><caption>CAN observations within the latest 128 original records — not a full trace or node inventory</caption>
        <thead><tr><th>Record</th><th>Device time / µs</th><th>CAN identity</th><th>Form</th><th>Payload</th></tr></thead>
        <tbody>{report.observations.map(f => <tr key={f.recordIndex}><td>{f.recordIndex}</td><td>{f.deviceTimeUs}</td><td>{f.identifier} · {f.extended ? "Extended" : "Standard"}</td><td>{f.frameForm}</td><td><code>{f.payload?.map(b=>b.toString(16).padStart(2,"0")).join(" ") ?? "payloadless"}</code></td></tr>)}</tbody>
      </table></div>
    </>}
  </section>;
}
