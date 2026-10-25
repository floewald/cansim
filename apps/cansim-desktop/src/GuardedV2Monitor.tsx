import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { GuardedV2Chart } from "./GuardedV2Chart";
import { GuardedSavedRecording } from "./GuardedSavedRecording";
import { WorkspacePanel, type ProjectedWorkspacePanel } from "./WorkspacePanel";
import { ConfiguredCanConnection, type ConfiguredCanSelection } from "./CanHardwareSetup";
import type { PhysicalBenchSample } from "./physicalChartModel";

interface Observation {
  recordIndex: string; identifier: string; extended: boolean; frameForm: string;
  payload: number[] | null; deviceTimeUs: string;
}
interface ServoPreflight {
  pwmGpio: number; ecuImageSha256: string;
  externalPowerVerified: boolean; connectorPinoutVerified: boolean; commonGroundVerified: boolean;
  independentPowerOffVerified: boolean; mechanicalClearanceVerified: boolean; ecuServoConfigVerified: boolean;
}
const servoChecks = [
  ["externalPowerVerified", "External regulated 5 V / at least 2 A verified"],
  ["connectorPinoutVerified", "Actual servo connector pinout verified"],
  ["commonGroundVerified", "External supply and ECU common ground verified"],
  ["independentPowerOffVerified", "Independent physical servo power-off verified"],
  ["mechanicalClearanceVerified", "Servo mechanism clear verified"],
  ["ecuServoConfigVerified", "Servo-enabled ECU image and GPIO configuration verified"],
] as const;
type ServoChecks = Record<(typeof servoChecks)[number][0], boolean>;
const emptyServoChecks = (): ServoChecks => ({externalPowerVerified:false, connectorPinoutVerified:false,
  commonGroundVerified:false, independentPowerOffVerified:false, mechanicalClearanceVerified:false, ecuServoConfigVerified:false});
interface Snapshot {
  servoDemo?: {preflight: ServoPreflight; neutralRequired: boolean};
  workspaceActions?: { name: string; actions: { id: string; targetTicks: number }[];
    panel?: ProjectedWorkspacePanel;
    panelEvidence?: { requested: {requestId:string; preparedAtUs:string} | null;
      reported: {rawRecordIndex:string; deviceTimeUs:string; hostReceiptUs:string;
        boot:string; captureEpoch:string; nonce:string; configuration:string; streamSequence:string} | null };
  };
  attemptId: string; port: string; destination: string; operation: string;
  configuredNetwork?: string;
  connected: boolean; joined: boolean; sourceState: string | null;
  armed: boolean; disarmConfirmed: boolean; auditFinished: boolean;
  captureStopConfirmed: boolean | null; sourceOmittedRecords: string | null;
  sourceOmittedBytes: string | null; receiptKind: string;
  error: string | null; totalRecords: string; displayOmitted: string; observations: Observation[];
  auditFinishAttempted: boolean; selectionToken: string | null; commandWaiting: boolean; commandUncertain: string | null;
  canArm: boolean; canTarget: boolean; canDisarm: boolean; canCancel: boolean;
  commandCycles?: { started: number; limit: number | null; historyOmitted?: string; budgetReached?: boolean };
  commands: {requestId: string; action: string; phase: string; preparedAtUs: string;
    dispatchFinishedAtUs: string | null; controllerTxId: string | null; controllerOutcome: string | null;
    lastDeviceTimeUs: string | null; lastHostReceiptUs: string | null; fault: string | null}[];
  lastStaging: {outcome: string; requestId: string | null} | null;
  recording: {submitted: string; acknowledged: string; accepting: boolean; finished: boolean;
    closed: boolean; failure: string | null; limitReason?: string | null; admissionClosed: boolean; finishAttempted: boolean} | null;
  captureOriginDeviceUs: string | null; motorSamples: PhysicalBenchSample[];
  serialDiagnostics: {path: string; status: string; maxEvents: number; maxBytes: number; maxUs: number;
    retainedEvents: number | null; retainedBytes: number | null; truncation: string | null; error: string | null;
    connection?: {path: string; status: string; error: string | null}} | null;
}
interface SupportExport { attemptId: string; path: string; serialLogStatus: string; }
type FileCommand = "finish_guarded_v2_audit" | "finish_guarded_v2_trace";
function pendingFileCommands(snapshot: Snapshot | null): FileCommand[] {
  if (!snapshot?.joined || snapshot.operation !== "idle") return [];
  const commands: FileCommand[] = [];
  if (!snapshot.auditFinished && !snapshot.auditFinishAttempted) commands.push("finish_guarded_v2_audit");
  const recording = snapshot.recording;
  if (recording && !recording.finished && !recording.finishAttempted && !recording.admissionClosed) commands.push("finish_guarded_v2_trace");
  return commands;
}

// Native ownership outlives this view. Mount, navigation and polling never
// connect or close a device; one explicit native attempt owns all intake.
export function GuardedV2Monitor() {
  const [port, setPort] = useState("");
  const [isolated, setIsolated] = useState(false);
  const [servoAbsent, setServoAbsent] = useState(false);
  const [actuatorPolicy, setActuatorPolicy] = useState("disconnected");
  const [servoGpio, setServoGpio] = useState("");
  const [servoImage, setServoImage] = useState("");
  const [servoVerified, setServoVerified] = useState<ServoChecks>(emptyServoChecks());
  const [recordTraffic, setRecordTraffic] = useState(false);
  const [serialDiagnostics, setSerialDiagnostics] = useState(false);
  const [target, setTarget] = useState("725");
  const [workspacePath, setWorkspacePath] = useState("");
  const [bindingUncertain, setBindingUncertain] = useState(false);
  const [controlBlocked, setControlBlocked] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  const [report, setReport] = useState<Snapshot | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [statusUnavailable, setStatusUnavailable] = useState(false);
  const [includeSerialLog, setIncludeSerialLog] = useState(false);
  const [includeErrorDetails, setIncludeErrorDetails] = useState(false);
  const [exportBusy, setExportBusy] = useState(false);
  const [supportExport, setSupportExport] = useState<SupportExport | null>(null);
  const [supportError, setSupportError] = useState<string | null>(null);
  const [filesUncertain, setFilesUncertain] = useState(false);
  const filesUncertainRef = useRef(false), latestReport = useRef<Snapshot | null>(null);
  const exportInFlight = useRef(false);
  const inFlight = useRef(false), epoch = useRef(0), mounted = useRef(true);
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; epoch.current++; }; }, []);
  useEffect(() => {
    // Sensitive choices belong to the selected attempt, not future connections.
    setIncludeSerialLog(false); setIncludeErrorDetails(false); setSupportExport(null); setSupportError(null);
  }, [report?.attemptId]);
  const accept = (value: Snapshot, expected?: string) => {
    if (expected && value.attemptId !== expected) throw new Error("Reply belongs to a different guarded attempt");
    if (!Array.isArray(value.observations) || value.observations.length > 128) throw new Error("Invalid bounded guarded snapshot");
    if (value.workspaceActions && (!Array.isArray(value.workspaceActions.actions)
      || value.workspaceActions.actions.length !== 2)) throw new Error("Invalid copied workspace actions");
    if (value.servoDemo && (typeof value.servoDemo.neutralRequired !== "boolean"
      || !/^[0-9a-f]{64}$/.test(value.servoDemo.preflight?.ecuImageSha256 ?? "")
      || ![18,19,23,25,26,27,32,33].includes(value.servoDemo.preflight?.pwmGpio)
      || !servoChecks.every(([key]) => value.servoDemo!.preflight[key] === true))) throw new Error("Invalid servo declaration snapshot");
    latestReport.current = value; setReport(value); setStatusUnavailable(false);
    // Binding copies data but sends nothing. A fresh exact-attempt snapshot
    // resolves a lost bind reply; it cannot clear the command-failure latch.
    setBindingUncertain(false);
  };
  const fileUncertainty = (value: boolean) => { filesUncertainRef.current = value; setFilesUncertain(value); };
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
        if (!canceled && mounted.current && request === epoch.current) { setError(String(reason)); setStatusUnavailable(true); setControlBlocked(true); }
      } finally { polling = false; }
    }, 500);
    return () => { canceled = true; window.clearInterval(timer); };
  }, [report?.attemptId, report?.joined]);
  const validTarget = /^(0|[1-9]\d*)$/.test(target) && Number(target) <= 1000;
  const poweredDraft = actuatorPolicy === "servoDemo";
  const validServoDraft = /^(18|19|23|25|26|27|32|33)$/.test(servoGpio)
    && /^[0-9a-f]{64}$/.test(servoImage) && servoChecks.every(([key]) => servoVerified[key]);
  const connectPreflight = isolated && (poweredDraft ? validServoDraft && !servoAbsent : servoAbsent);
  const servoPreflight: ServoPreflight | undefined = poweredDraft ? {pwmGpio:Number(servoGpio), ecuImageSha256:servoImage, ...servoVerified} : undefined;
  const frozenDraft = busy || !!(report && !report.joined);
  const namedTargetsBlocked = !!report?.servoDemo?.neutralRequired;
  const run = async (command: string, action?: "arm" | "neutral" | "target" | "workspaceTarget" | "disarm" | "cancelPending", configuredSelection?: ConfiguredCanSelection, workspaceActionId?: string) => {
    if (browserPreview || inFlight.current) return;
    const configured = command === "start_configured_guarded_v2_monitor";
    const starting = command === "start_guarded_v2_monitor" || configured, listing = command === "list_guarded_v2_monitors";
    const controlling = command === "command_guarded_v2";
    const binding = command === "bind_guarded_v2_workspace_actions";
    const finishingFile = command === "finish_guarded_v2_audit" || command === "finish_guarded_v2_trace";
    if (finishingFile && (filesUncertainRef.current || latestReport.current?.attemptId !== report?.attemptId
      || !pendingFileCommands(latestReport.current).includes(command))) return;
    if (starting && ((!configured && (!port.trim() || port !== port.trim())) || (configured && !configuredSelection)
      || !connectPreflight || (report && !report.joined))) return;
    if (!starting && !listing && (!report || report.operation !== "idle")) return;
    if (binding && (!report?.selectionToken || !report.canArm || report.commands.length > 0 || report.workspaceActions
      || !report.connected || report.joined || report.commandWaiting || !workspacePath.trim()
      || statusUnavailable || controlBlocked || bindingUncertain)) return;
    if (command === "stop_guarded_v2_capture" && (!report?.connected || report.joined || statusUnavailable)) return;
    if (command === "close_guarded_v2_monitor" && report?.joined) return;
    if (command === "finish_guarded_v2_audit" && (!report?.joined || report.auditFinishAttempted)) return;
    if (command === "close_guarded_v2_trace_admission" && (!report?.recording || report.joined || report.recording.admissionClosed)) return;
    if (command === "finish_guarded_v2_trace" && (!report?.joined || !report.recording || report.recording.admissionClosed || report.recording.finishAttempted)) return;
    if (controlling && (!report?.selectionToken || !action || !report.connected || report.joined || report.commandWaiting
      || (action === "arm" && (!report.canArm || statusUnavailable || controlBlocked || bindingUncertain))
      || (action === "neutral" && (!report.servoDemo || !report.canTarget || statusUnavailable || controlBlocked || bindingUncertain))
      || (action === "target" && (!report.canTarget || !validTarget || report.servoDemo || report.workspaceActions || statusUnavailable || controlBlocked || bindingUncertain))
      || (action === "workspaceTarget" && (!report.canTarget || namedTargetsBlocked || !report.workspaceActions?.actions.some(a => a.id === workspaceActionId) || statusUnavailable || controlBlocked || bindingUncertain))
      || (action === "disarm" && !report.canDisarm) || (action === "cancelPending" && !report.canCancel))) return;
    inFlight.current = true; const request = ++epoch.current;
    setBusy(true); setError(null);
    try {
      const value = await invoke<Snapshot | Snapshot[]>(command, configured ? { request: {
        network: configuredSelection!.network, setupRevision: configuredSelection!.setupRevision,
        isolatedBench: isolated, servoDisconnected: servoAbsent, ...(poweredDraft ? {servoPreflight} : {}), recordTraffic, serialDiagnostics,
      } } : starting ? { request: {
        port, profile: "session-v2-guarded", isolatedBench: isolated, servoDisconnected: servoAbsent, ...(poweredDraft ? {servoPreflight} : {}), recordTraffic, serialDiagnostics,
      } } : listing ? undefined : binding ? {attemptId: report!.attemptId, selectionToken: report!.selectionToken, path: workspacePath.trim()}
        : controlling ? {attemptId: report!.attemptId, selectionToken: report!.selectionToken,
        action: action === "target" ? {kind: action, targetTicks: Number(target)} : action === "workspaceTarget" ? {kind: action, actionId: workspaceActionId} : {kind: action}} : { attemptId: report!.attemptId });
      if (!mounted.current || request !== epoch.current) return;
      if (listing) {
        const rows = value as Snapshot[];
        if (!Array.isArray(rows) || rows.length > 8) throw new Error("Invalid attempt inventory");
        if (rows.length) { if (rows.at(-1)!.attemptId !== report?.attemptId) {setControlBlocked(false);setSelected(null);} accept(rows.at(-1)!); fileUncertainty(false); }
      } else accept(value as Snapshot, starting ? undefined : report!.attemptId);
      if (starting) { setIsolated(false); setServoAbsent(false); setControlBlocked(false); setSelected(null); fileUncertainty(false); }
    } catch (reason: unknown) {
      if (mounted.current && request === epoch.current) { setError(String(reason)); if (controlling) setControlBlocked(true); if (binding) setBindingUncertain(true); if (finishingFile) fileUncertainty(true); }
    } finally {
      if (mounted.current && request === epoch.current) {
        inFlight.current = false; setBusy(false);
        // Even a failed/lost Connect reply needs fresh declarations. These
        // draft choices never replace the immutable native attempt's policy.
        if (starting) {setIsolated(false);setServoAbsent(false);setServoVerified(emptyServoChecks());setServoGpio("");setServoImage("");}
      }
    }
  };
  const finishFiles = async () => {
    const snapshot = latestReport.current;
    if (browserPreview || !mounted.current || inFlight.current || filesUncertainRef.current) return;
    const commands = pendingFileCommands(snapshot);
    if (!snapshot || snapshot.attemptId !== report?.attemptId || !commands.length) return;
    const id = snapshot.attemptId, request = ++epoch.current;
    inFlight.current = true; setBusy(true); setError(null);
    try {
      // Only storage operations: no hidden Stop/Close/Disarm. Keep one view
      // operation across both awaits so a replacement attempt cannot interleave.
      for (const command of commands) {
        if (!mounted.current || request !== epoch.current) return;
        if (latestReport.current?.attemptId !== id) throw new Error("Saved-file selection changed");
        if (!pendingFileCommands(latestReport.current).includes(command)) continue;
        const value = await invoke<Snapshot>(command, { attemptId: id });
        if (!mounted.current || request !== epoch.current) return;
        if (!value.joined || value.operation !== "idle"
          || (command === "finish_guarded_v2_audit" && !value.auditFinishAttempted)
          || (command === "finish_guarded_v2_trace" && !value.recording?.finishAttempted)) {
          throw new Error("Invalid saved-file completion receipt");
        }
        // A known failed finish is still a receipt. Retain it and allow the
        // independent companion file to finish; never label both successful.
        accept(value, id);
      }
    } catch (reason: unknown) {
      if (mounted.current && request === epoch.current) { setError(String(reason)); fileUncertainty(true); }
    } finally {
      if (mounted.current && request === epoch.current) { inFlight.current = false; setBusy(false); }
    }
  };
  const exportSupport = async () => {
    if (browserPreview || inFlight.current || exportInFlight.current || !report?.joined
      || !["idle", "setupFailed"].includes(report.operation)) return;
    exportInFlight.current = true; setExportBusy(true); setSupportError(null); setSupportExport(null);
    const request = epoch.current, id = report.attemptId;
    try {
      const value = await invoke<SupportExport>("export_guarded_v2_support_report", {
        attemptId: id, options: { includeSerialLog, includeErrorDetails },
      });
      if (!mounted.current || request !== epoch.current) return;
      if (value.attemptId !== id || typeof value.path !== "string" || value.path.length > 8192
        || typeof value.serialLogStatus !== "string") throw new Error("Invalid support-export receipt");
      setSupportExport(value);
    } catch (reason: unknown) {
      // Storage diagnostics do not change source/control observation or its latch.
      if (mounted.current && request === epoch.current) setSupportError(String(reason));
    } finally {
      exportInFlight.current = false;
      if (mounted.current) setExportBusy(false);
    }
  };
  const idle = report?.operation === "idle";
  const selectedFrame = report?.observations.find(f => f.recordIndex === selected);
  return <section className="card" aria-label="Guarded-v2 gateway monitor">
    <h2>Gateway connection · guarded v2</h2>
    <p className="signal-source">Adapter 1 · channel 0 · Classic CAN 500,000 bit/s · session-v2-guarded firmware required</p>
    <p>Connect starts capture, not transmit permission. Each Arm authorizes one fixed motor-target command. Confirm Disarm before the next cycle; the connection stays open.</p>
    {browserPreview && <p>Hardware connection is unavailable in browser preview.</p>}
    <ConfiguredCanConnection disabled={frozenDraft} connectAllowed={connectPreflight}
      onConnect={selection => run("start_configured_guarded_v2_monitor", undefined, selection)}/>
    <button onClick={() => run("list_guarded_v2_monitors")} disabled={browserPreview || busy}>Refresh owned attempts</button>
    <details><summary>Advanced manual ESP endpoint</summary><div className="toolbar">
      <label>Gateway endpoint <input aria-label="Gateway endpoint" value={port} onChange={e => setPort(e.target.value)} disabled={busy || !!(report && !report.joined)} placeholder="/dev/cu.…" /></label>
      <button className="wb-command-primary wb-command-start" aria-label="Connect capture" onClick={() => run("start_guarded_v2_monitor")} disabled={browserPreview || frozenDraft || !port || !connectPreflight}>Connect capture</button>
    </div></details>
    <label>Actuator policy <select aria-label="Actuator policy" value={actuatorPolicy} disabled={frozenDraft}
      onChange={e => {setActuatorPolicy(e.target.value);setServoAbsent(false);setServoVerified(emptyServoChecks());setServoGpio("");setServoImage("");}}>
      <option value="disconnected">Servo disconnected (default)</option><option value="servoDemo">Powered servo demo — explicit preflight</option>
    </select></label>
    <p><label><input type="checkbox" aria-label="Isolated Classic CAN bench confirmed" checked={isolated} disabled={frozenDraft} onChange={e => setIsolated(e.target.checked)} /> Isolated Classic CAN bench confirmed</label></p>
    {!poweredDraft && <p><label><input type="checkbox" aria-label="Servo disconnected and unpowered confirmed" checked={servoAbsent} disabled={frozenDraft} onChange={e => setServoAbsent(e.target.checked)} /> Servo disconnected and unpowered confirmed</label></p>}
    {poweredDraft && <fieldset disabled={frozenDraft}><legend>Powered SM-S2309S preflight · operator declarations</legend>
      <p>Complete fresh physical checks, not guesses. External regulated 5 V supply, never ESP power. Identify the actual connector and free ECU GPIO, common ground, clear horn and independent power-off. Build/flash the matching optional servo ECU image separately; no boot pulse. No automatic deployment or movement.</p>
      <label>ECU PWM GPIO <input aria-label="Servo ECU PWM GPIO" inputMode="numeric" value={servoGpio} onChange={e => setServoGpio(e.target.value)} /></label>
      <label>ECU image SHA256 <input aria-label="Servo ECU image SHA256" value={servoImage} onChange={e => setServoImage(e.target.value)} placeholder="64 lowercase hex characters from verified image" /></label>
      {servoChecks.map(([key,label]) => <p key={key}><label><input type="checkbox" aria-label={label} checked={servoVerified[key]} onChange={e => setServoVerified({...servoVerified,[key]:e.target.checked})} /> {label}</label></p>)}
      <p>Disarm, capture Stop or lost connection do not remove servo power. Confirm these checks before connecting; first send neutral500 with a fresh grant, then verify safe neutral PWM/output before selecting a direction.</p>
    </fieldset>}
    <p><label><input type="checkbox" aria-label="Record traffic from Connect" checked={recordTraffic} onChange={e => setRecordTraffic(e.target.checked)} disabled={busy || !!(report && !report.joined)} /> Record traffic from Connect (optional; size limits in Settings)</label></p>
    <p><label><input type="checkbox" aria-label="Capture serial I/O diagnostics" checked={serialDiagnostics} onChange={e => setSerialDiagnostics(e.target.checked)} disabled={busy || !!(report && !report.joined)} /> Capture serial I/O diagnostics (optional, bounded)</label></p>
    {error && <p role="alert" className="error">{error}</p>}
    {busy && <p role="status">Waiting for native operation… No completion assumed.</p>}
    {report && <>
      <p role="status">{statusUnavailable ? "Status unavailable — last snapshot only" : report.joined ? "Resource closed — historical snapshot" : report.connected ? report.sourceState : "Source closed — explicit resource join still required"}</p>
      {report.servoDemo && <section aria-label="Servo attempt policy"><h3>Restricted servo demo · copied at Connect</h3>
        <p>ECU GPIO {report.servoDemo.preflight.pwmGpio} · image <code>{report.servoDemo.preflight.ecuImageSha256}</code>. These are operator declarations, not measured hardware or deployment proof. Successful setup saves servo-preflight.json before opening; a setup/storage error may leave it absent or incomplete. Draft edits do not retarget this attempt.</p>
        <p>{report.servoDemo.neutralRequired ? "Neutral500 controller success required before direction targets." : "Neutral500 controller success observed; reduced targets400–600 only."} This is not ECU/PWM acceptance or measured neutral. Operator must verify safe neutral PWM/output before moving. ECU-only reset is not detected: after a noticed reset, remove servo power and start a freshly preflighted run.</p>
        <p>Disarm/Stop/link loss is not power-off or actuator-stop proof. Use the independent physical power-off for unexpected motion, chatter, heating or supply trouble.</p>
      </section>}
      {report.error && <p role="alert" className="error">{report.error}</p>}
      {report.serialDiagnostics && <section aria-label="Serial I/O diagnostic receipt">
        <h3>Serial I/O diagnostics · bounded prefix</h3>
        <p>Status: {report.serialDiagnostics.status} · <code>{report.serialDiagnostics.path}</code></p>
        <p>Limits: {report.serialDiagnostics.maxEvents} events / {report.serialDiagnostics.maxBytes} bytes / {report.serialDiagnostics.maxUs / 1000000} s from observer creation. Saved after failed setup or resource closure, not capture Stop. No export on polling or app exit.</p>
        <p>Retained events: {report.serialDiagnostics.retainedEvents ?? "not exported yet"} · bytes: {report.serialDiagnostics.retainedBytes ?? "unknown until export"}</p>
        {report.serialDiagnostics.truncation && <p className="warning">Diagnostic prefix truncated: {report.serialDiagnostics.truncation}</p>}
        {report.serialDiagnostics.error && <p className="error" role="alert">Diagnostics only: {report.serialDiagnostics.error}</p>}
        <p className="signal-source">Original host I/O outcomes, not device receipt, CAN trace completion or command audit. Bounds/truncation are reported after export.</p>
        {report.serialDiagnostics.connection && <>
          <p>Connection lifecycle: {report.serialDiagnostics.connection.status} · <code>{report.serialDiagnostics.connection.path}</code></p>
          <p className="signal-source">Opener/port-drop timing and app/build identity use a separate monotonic clock; not a reset receipt or crash report.</p>
          {report.serialDiagnostics.connection.error && <p role="alert" className="error">{report.serialDiagnostics.connection.error}</p>}
        </>}
      </section>}
      <dl><div><dt>Attempt / endpoint</dt><dd>{report.attemptId} · {report.port}</dd></div>
        {report.configuredNetwork && <div><dt>Network binding at Connect</dt><dd>{report.configuredNetwork} · configured intent, not device identity</dd></div>}
        <div><dt>Command audit directory</dt><dd>{report.destination}</dd></div>
        <div><dt>Audit</dt><dd>{report.auditFinished ? "Audit finalized" : "Not finalized"} · commands.audit, independent of optional traffic recording</dd></div>
        <div><dt>Source closure evidence</dt><dd>{report.receiptKind} · Capture Stop: {report.captureStopConfirmed === null ? "not confirmed by a closed receipt" : report.captureStopConfirmed ? "confirmed" : "not confirmed"} · omitted records/bytes: {report.sourceOmittedRecords ?? "unknown"}/{report.sourceOmittedBytes ?? "unknown"}</dd></div>
        <div><dt>Authority</dt><dd>{report.armed && !statusUnavailable ? "Last observed armed" : "No live transmit permission shown"} · Current-cycle Disarm confirmation: {report.disarmConfirmed ? "observed, historical after close" : "not observed"}</dd></div></dl>
      {report.commandCycles && <><p>Command cycles started: {report.commandCycles.started}{report.commandCycles.limit === null ? " · growing required audit (64 MiB budget), no fixed cycle count" : `/${report.commandCycles.limit}`}. Each new cycle needs a fresh grant, settled previous cycle and acknowledged audit boundary; capture/recording stays connected. Long-run hardware/load acceptance remains pending.</p>
        {report.commandCycles.budgetReached && <p role="status">Required command-audit capacity reached: no new Arm. Capture and optional recording continue; no automatic reconnect.</p>}
        {report.commandCycles.historyOmitted && report.commandCycles.historyOmitted !== "0" && <p>Earlier command rows omitted from this live display: {report.commandCycles.historyOmitted}. Saved required audit retains the history; these are not missing CAN frames.</p>}
      </>}
      <div className="toolbar">
        <button onClick={() => run("command_guarded_v2", "arm")} disabled={busy || !report.canArm || statusUnavailable || controlBlocked || bindingUncertain}>Arm</button>
        {report.servoDemo && <button onClick={() => run("command_guarded_v2", "neutral")} disabled={busy || !report.canTarget || statusUnavailable || controlBlocked || bindingUncertain}>Send neutral500</button>}
        <label>Motor target / ticks <input aria-label="Motor target ticks" inputMode="numeric" value={target} onChange={e => setTarget(e.target.value)} disabled={busy || !report.canTarget || !!report.servoDemo || !!report.workspaceActions || statusUnavailable || controlBlocked || bindingUncertain} /></label>
        <button onClick={() => run("command_guarded_v2", "target")} disabled={busy || !report.canTarget || !validTarget || !!report.servoDemo || !!report.workspaceActions || statusUnavailable || controlBlocked || bindingUncertain}>Apply target</button>
        <button onClick={() => run("command_guarded_v2", "disarm")} disabled={busy || !report.canDisarm}>Disarm</button>
        <button onClick={() => run("command_guarded_v2", "cancelPending")} disabled={busy || !report.canCancel}>Cancel pending</button>
      </div>
      <section className="card" aria-label="Guarded workspace action binding">
        <h3>Copied workspace actions · {report.servoDemo ? "restricted400–600 servo presets" : "disconnected actuator only"}</h3>
        <p>Explicit binding before the first Arm on this physical attempt, not powered-servo permission. The saved file and virtual run stay virtual. Binding does not Connect or Arm; each cycle still needs its own one-use grant and required audit. {report.servoDemo && "Bind reduced400–600 presets before sending neutral; the default750/250 example is refused. Neutral500 has its own explicit button."}</p>
        {!report.workspaceActions && <div className="toolbar">
          <label>Saved JSON path<input aria-label="Guarded workspace file" value={workspacePath} onChange={e => setWorkspacePath(e.target.value)} disabled={busy || !report.canArm || report.commands.length > 0 || statusUnavailable || controlBlocked || bindingUncertain} /></label>
          <button onClick={() => run("bind_guarded_v2_workspace_actions")} disabled={busy || !report.canArm || report.commands.length > 0 || !workspacePath.trim() || statusUnavailable || controlBlocked || bindingUncertain}>Bind workspace actions</button>
        </div>}
        {report.workspaceActions && <><p>Copied from {report.workspaceActions.name}. File edits do not retarget this attempt. The numeric target control is disabled.</p>
          {report.workspaceActions.panel ? <>
            <WorkspacePanel panel={report.workspaceActions.panel}
              targetEnabled={!busy && report.canTarget && !namedTargetsBlocked && !statusUnavailable && !controlBlocked && !bindingUncertain}
              onAction={id => run("command_guarded_v2", "workspaceTarget", undefined, id)} />
            <p className="signal-source">Physical attempt {report.attemptId} · fixture ticks0..1000, not degrees or measured shaft position. Readouts are retained historical evidence, not freshness, continuity, health or permission. Fault/closure does not erase history.</p>
            <p>Latest staged target intent: {report.workspaceActions.panelEvidence?.requested
              ? `request ${report.workspaceActions.panelEvidence.requested.requestId} · host preparation ${report.workspaceActions.panelEvidence.requested.preparedAtUs} µs`
              : "None"}. Staged is not persistence, dispatch, controller success or ECU receipt; cancellation/failure leaves intent history.</p>
            {report.workspaceActions.panelEvidence?.reported ? <p>Last supported received status · raw record #{report.workspaceActions.panelEvidence.reported.rawRecordIndex} (may be outside the display)
              · device {report.workspaceActions.panelEvidence.reported.deviceTimeUs} µs · host receipt {report.workspaceActions.panelEvidence.reported.hostReceiptUs} µs
              · boot {report.workspaceActions.panelEvidence.reported.boot} / epoch {report.workspaceActions.panelEvidence.reported.captureEpoch}
              / nonce {report.workspaceActions.panelEvidence.reported.nonce} / configuration {report.workspaceActions.panelEvidence.reported.configuration}
              / stream sequence {report.workspaceActions.panelEvidence.reported.streamSequence}. Adapter bus capture · exact motor-target-v1 decoding.</p>
              : <p>No supported status received in this attempt.</p>}
          </> : <div className="toolbar">{report.workspaceActions.actions.map(a => <button key={a.id} aria-label={`Workspace target ${a.id}`} onClick={() => run("command_guarded_v2", "workspaceTarget", undefined, a.id)} disabled={busy || !report.canTarget || namedTargetsBlocked || statusUnavailable || controlBlocked || bindingUncertain}>{a.id} → {a.targetTicks} ticks</button>)}</div>}
        </>}
        {bindingUncertain && <p role="alert">Binding reply unavailable; new Arm/targets wait for a fresh passive snapshot. No bind retry or transmission occurs automatically.</p>}
      </section>
      {report.commandUncertain && <p role="alert" className="error">{report.commandUncertain}</p>}
      {controlBlocked && <p className="error">New Arm/target blocked after an observation or command-call failure. A healthy poll does not clear this latch; deliberate Disarm and resource close remain available under the gateway policy.</p>}
      {report.lastStaging && <p role="status">{report.lastStaging.outcome === "intentStaged" ? `Intent staged · request ${report.lastStaging.requestId} — not persistence or controller success` : "Pending cancellation processed — not an emergency stop"}</p>}
      <div className="table-wrap"><table><caption>Correlated command progress — controller outcome is not ECU acknowledgement or motor motion</caption>
        <thead><tr><th>Request</th><th>Action</th><th>Phase</th><th>Controller</th><th>Prepared / host µs</th><th>Dispatch completed / host µs</th><th>Last result / device µs</th></tr></thead>
        <tbody>{report.commands.map(c => <tr key={c.requestId}><td>{c.requestId}</td><td>{c.action}</td><td>{c.phase}{c.fault && ` · ${c.fault}`}</td><td>{c.controllerTxId ?? "—"} · {c.controllerOutcome ?? "not observed"}</td><td>{c.preparedAtUs}</td><td>{c.dispatchFinishedAtUs ?? "not observed"}</td><td>{c.lastDeviceTimeUs ?? "not observed"}</td></tr>)}</tbody>
      </table></div>
      {report.recording && <section aria-label="Traffic recording health">
        <h3>Traffic recording · capture.csrs</h3><p>Submitted {report.recording.submitted} · Acknowledged {report.recording.acknowledged} · {report.recording.finished ? "Finalized" : report.recording.limitReason ? "Unfinalized prefix — recording size limit" : report.recording.admissionClosed ? "Unfinalized prefix — admission close requested" : "Not finalized"}</p>
        {report.recording.limitReason && <p role="status">{report.recording.limitReason === "TotalRunBudget" ? "Total recording budget reached" : "Maximum trace size reached"}. Capture and required command audit remain independent.</p>}
        {report.recording.failure && <p className="error" role="alert">Traffic recording: {report.recording.failure}. Required command audit remains separate.</p>}
        <button onClick={() => run("close_guarded_v2_trace_admission")} disabled={busy || !idle || report.joined || report.recording.admissionClosed}>Stop traffic recording</button>
        <button onClick={() => run("finish_guarded_v2_trace")} disabled={busy || filesUncertain || !idle || !report.joined || report.recording.admissionClosed || report.recording.finishAttempted || report.recording.finished}>Finish traffic recording</button>
      </section>}
      <div className="toolbar">
        <button onClick={() => run("stop_guarded_v2_capture")} disabled={busy || !idle || !report.connected || report.joined || statusUnavailable}>Stop capture</button>
        <button onClick={() => run("close_guarded_v2_monitor")} disabled={busy || !idle || report.joined}>Close resources</button>
        <button onClick={() => run("finish_guarded_v2_audit")} disabled={busy || filesUncertain || !idle || !report.joined || report.auditFinishAttempted || report.auditFinished}>Finish command audit</button>
      </div>
      <p className="signal-source">Capture Stop is not Disarm. Resource closure and Disarm do not prove actuator stop. No automatic recovery or retry.</p>
      <section aria-label="Saved file completion">
        <h3>Saved files</h3>
        <p>Capture Stop: {report.captureStopConfirmed === true ? "confirmed" : "not confirmed"} · Resources: {report.joined ? "closed" : "not closed"}</p>
        <p>Command audit: {report.auditFinished ? "finalized" : report.auditFinishAttempted ? "finish failed — not finalized" : "not finalized"}</p>
        <p>Traffic recording: {!report.recording ? "not available" : report.recording.finished ? "finalized" : report.recording.limitReason ? "unfinalized prefix — recording size limit" : report.recording.admissionClosed ? "unfinalized prefix — admission was closed" : report.recording.finishAttempted ? "finish failed — unfinalized prefix" : "not finalized"}</p>
        <button onClick={finishFiles} disabled={browserPreview || busy || filesUncertain || !pendingFileCommands(report).length}>Finish saved files</button>
        {filesUncertain && <p role="alert" className="warning">File completion is uncertain. Refresh owned attempts before another file action. No retry was sent.</p>}
        <p className="signal-source">Storage only, after Close resources. Finishes eligible command audit and optional traffic files; does not stop capture or Disarm. Finalized files do not prove complete bus capture.</p>
      </section>
      <GuardedSavedRecording key={report.attemptId} attemptId={report.attemptId}
        eligible={!busy && !filesUncertain && report.joined && ["idle", "setupFailed"].includes(report.operation)
          && !!report.recording && (report.recording.finished || report.recording.closed)}/>
      <section aria-label="Local support report">
        <h3>Local support report</h3>
        <p>Export sanitized status for this closed attempt. No upload, connection or automatic recording finalization. Not a crash dump.</p>
        <label><input type="checkbox" aria-label="Include original serial log" checked={includeSerialLog} disabled={exportBusy} onChange={e => setIncludeSerialLog(e.target.checked)} /> Include original serial log</label>
        <label><input type="checkbox" aria-label="Include error details" checked={includeErrorDetails} disabled={exportBusy} onChange={e => setIncludeErrorDetails(e.target.checked)} /> Include error details</label>
        <p className="signal-source">Optional content is unredacted and may contain UART bytes, paths or other sensitive data. Review before sharing.</p>
        <button onClick={exportSupport} disabled={browserPreview || busy || exportBusy || !report.joined || !["idle", "setupFailed"].includes(report.operation)}>Export support report</button>
        {supportExport?.attemptId === report.attemptId && <p role="status">Saved locally: <code>{supportExport.path}</code> · Serial log: {supportExport.serialLogStatus}</p>}
        {supportError && <p role="alert" className="error">Support export only: {supportError}</p>}
      </section>
      <p>{report.totalRecords} original records observed; {report.displayOmitted} older records outside this display. Table replaces its bounded snapshot; it does not append indefinitely.</p>
      <GuardedV2Chart key={report.attemptId} samples={report.motorSamples} originUs={report.captureOriginDeviceUs} selectedSequence={selected} onSelect={setSelected}
        interrupted={statusUnavailable || !report.connected || !!report.error}/>
      <div className="table-wrap" data-view-pane="trace"><table><caption>CAN observations within the latest 128 original records — not a full trace or node inventory</caption>
        <thead><tr><th>Record</th><th>Device time / µs</th><th>CAN identity</th><th>Form</th><th>Payload</th></tr></thead>
        <tbody>{report.observations.map(f => <tr key={f.recordIndex} aria-label={`CAN record ${f.recordIndex}`} className={selected === f.recordIndex ? "selected-row" : ""} tabIndex={0} onClick={() => setSelected(f.recordIndex)} onKeyDown={e => {if(e.key === "Enter" || e.key === " "){e.preventDefault();setSelected(f.recordIndex);}}}><td>{f.recordIndex}</td><td>{f.deviceTimeUs}</td><td>{f.identifier} · {f.extended ? "Extended" : "Standard"}</td><td>{f.frameForm}</td><td><code>{f.payload?.map(b=>b.toString(16).padStart(2,"0")).join(" ") ?? "payloadless"}</code></td></tr>)}</tbody>
      </table></div>
      <section aria-label="Selected guarded frame"><h3>Selected frame</h3>{selected === null ? <p>Select a received marker or CAN row.</p> : selectedFrame
        ? <p>Record {selectedFrame.recordIndex} · {selectedFrame.identifier} · device {selectedFrame.deviceTimeUs} µs · <code>{selectedFrame.payload?.map(b=>b.toString(16).padStart(2,"0")).join(" ") ?? "payloadless"}</code></p>
        : <p>Selected record {selected} is outside this retained display page. No substitute or extra page was fetched.</p>}</section>
    </>}
  </section>;
}
