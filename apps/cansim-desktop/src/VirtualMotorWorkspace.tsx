import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { browserPreview, invoke } from "./desktopBridge";
import { WorkspacePanel, type ProjectedWorkspacePanel } from "./WorkspacePanel";
import { VirtualWorkspaceRecordings, recordingWriteCount, virtualJobOwner, type VirtualRecording, type VirtualWorkspaceJob } from "./VirtualWorkspaceRecordings";
import { defaultLayout, movePane, parseLayout, resizePane, type Pane } from "./dockLayout";
import { VirtualGraphics, retainedStatusSamples } from "./VirtualGraphics";
import { CaptureWorkspace } from "./CaptureWorkspace";
import { AscInspector } from "./AscInspector";
import { MatrixExplorer } from "./MatrixExplorer";
import { VirtualMotorProject } from "./VirtualMotorProject";
import { JiraTicket } from "./JiraTicket";
import { LocalTicket } from "./LocalTicket";
import { VirtualFdArxmlDemo } from "./VirtualFdArxmlDemo";
import { VirtualCanLinDemo } from "./VirtualCanLinDemo";
import { VirtualArxmlWatch, type WatchFocusIdentity } from "./VirtualArxmlWatch";

interface Action { id: string; targetTicks: number; }
interface Status { rawSequence: string; atNs: string; targetTicks: number; actualTicks: number; moving: boolean; }
interface Observation { sequence: string; atNs: string; identifier: number; data: number[]; }
export interface Snapshot {
  token: string; revision: string; instanceId: string; sessionRef: string;
  name: string; phase: "ready" | "running" | "stopped" | "completed" | "faulted";
  virtualTimeNs: string; statusPeriodMs: number; actions: Action[];
  requestedTargetTicks: number | null; latestStatus: Status | null; statusSamples?: Status[]; observations: Observation[];
  totalObservations: string; omittedObservations: string; admittedCommands: number; fault: string | null;
  panel?: ProjectedWorkspacePanel;
  recordingAvailable?: boolean; recording?: VirtualRecording; job?: VirtualWorkspaceJob;
  cyclicCommand?: { name: string; signalName: string; periodMs: number; transmittedCommands: string; statusSamples: Status[]; };
}
type Control = { kind: "start" | "stop" | "newRun" | "saveRecording" | "discardRecording" } | { kind: "target"; actionId: string } | { kind: "advance"; deltaMs: number };
const ms = (ns: string) => Number(BigInt(ns)) / 1_000_000;
interface TwoMotorReport {
  ownership: string; profile: string; status_period_ms: number;
  project: { project_id: string; revision: string; name: string };
  bindings: { controller_participant: string; controller_port: string; motor_participant: string; motor_port: string; target_ticks: number }[];
  at_ns: string;
  motors: { network_id: string; motor_participant: string; position_ticks: number }[];
  observations: { sequence: string; at_ns: string; network_id: string; source_participant: string; source_port: string; identifier: number; identifier_format: string; frame_form: string; data: number[] }[];
}
type LinEvent =
  | { kind: "header"; sequence: string; at_ns: string; participant: string; identifier: number; protected_identifier: number; break: string; sync_byte: number }
  | { kind: "response"; sequence: string; at_ns: string; participant: string; header_sequence: string; data: number[]; checksum: number };
interface LinReport { ownership: string; network_id: string; profile: string; at_ns: string; period_ms: number; events: LinEvent[]; }
const hexByte = (value: number) => `0x${value.toString(16).toUpperCase().padStart(2, "0")}`;
interface AiAccess { enabled: boolean; mode: "readOnly" | "virtualControl"; endpoint: string | null; token: string | null; config: string | null; }
interface GraphicsDescriptor { instanceId: string; sessionRef: string; token: string; }
const disabledAccess: AiAccess = { enabled: false, mode: "readOnly", endpoint: null, token: null, config: null };

/** Orientation only: accepted state and uncertainty win over the happy path.
 * This projection never acknowledges a fault, advances time or retries a job. */
export function nextVirtualStep(report: Snapshot | null, state: {
  uncertain: boolean; busy: boolean; jobRunning: boolean; readerSubmitting: boolean; jobError: string | null;
}): string {
  if (state.uncertain) return "Refresh virtual snapshot to resolve the uncertain reply; do not repeat the action.";
  if (state.jobRunning) return "Wait for the storage job; readouts show the last settled state.";
  if (state.busy || state.readerSubmitting) return "Wait for the current request; no additional action is queued.";
  if (state.jobError) return "Inspect the job error below; no operation was retried.";
  if (!report) return "Choose Open virtual servo demo, Open example, or open a generated workspace. Opening does not start it.";
  if (report.fault || report.phase === "faulted") return "Inspect the run fault below; this run cannot continue normally.";
  if (report.recording?.state === "failed") return "Inspect the failed recording below; it is not finalized saved evidence.";
  if (report.recording?.state === "discarded") return "The recording was discarded. Choose New virtual run or open another workspace.";
  if (report.phase === "ready") return "Choose Start virtual run. Time moves only when you choose Advance.";
  if (report.phase === "running") {
    if (report.admittedCommands >= 256 || BigInt(report.virtualTimeNs) > 59_900_000_000n)
      return "A run limit has been reached; choose Stop virtual run, then Save if recording is available.";
    if (report.requestedTargetTicks === null) return "Choose a target in Panel, then Advance 100 ms.";
    if (!report.latestStatus) return `Choose Advance 100 ms to progress toward a status publication (every ${report.statusPeriodMs} ms).`;
    return "Inspect Graphics and Raw trace. Change a target and Advance again, or Stop to finish.";
  }
  if (report.recording?.state === "saved") return "Open Saved virtual recordings in Analysis to inspect original facts; this does not replay the model.";
  if (report.recording) return "Choose Save virtual recording, wait for success, then open Saved virtual recordings in Analysis.";
  return "This was a memory-only run; there is no recording to save. Inspect retained results or choose New virtual run.";
}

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

export function VirtualMotorWorkspace({toolbarTarget = null, active = true, area = "operate", showAnalysisRecordings = true, onOpenOperate, onOpenRecordings}: {
  toolbarTarget?: HTMLElement | null; active?: boolean; area?: "hardware" | "bench" | "operate" | "analysis"; showAnalysisRecordings?: boolean; onOpenOperate?: () => void; onOpenRecordings?: () => void;
} = {}) {
  const [draftTitle, setDraftTitle] = useState("Servo controls");
  const [draftLowLabel, setDraftLowLabel] = useState("Low preset");
  const [draftLowTicks, setDraftLowTicks] = useState("400");
  const [draftHighLabel, setDraftHighLabel] = useState("High preset");
  const [draftHighTicks, setDraftHighTicks] = useState("600");
  const [draftPath, setDraftPath] = useState("");
  const [draftPreview, setDraftPreview] = useState<ProjectedWorkspacePanel | null>(null);
  const [draftBusy, setDraftBusy] = useState(false);
  const [draftError, setDraftError] = useState<string | null>(null);
  const [draftSavedPath, setDraftSavedPath] = useState<{path: string; earlier: boolean} | null>(null);
  const [previewedDraft, setPreviewedDraft] = useState<ReturnType<typeof draftArguments> | null>(null);
  const draftGeneration = useRef(0);
  const draftVersion = useRef(0);
  const draftPathCurrent = useRef("");
  const previewVersion = useRef<number | null>(null);
  const renderedDraftVersion = draftVersion.current;
  const draftPending = useRef(false);
  const validDraftTarget = (value: string) => /^(0|[1-9][0-9]*)$/.test(value) && Number(value) <= 1000;
  const draftInputsValid = validDraftTarget(draftLowTicks) && validDraftTarget(draftHighTicks);
  const draftArguments = () => ({panelTitle: draftTitle, lowLabel: draftLowLabel, lowTargetTicks: Number(draftLowTicks), highLabel: draftHighLabel, highTargetTicks: Number(draftHighTicks)});
  function draftChanged(update: () => void) { draftGeneration.current++; draftVersion.current++; update(); setDraftPreview(null); setPreviewedDraft(null); setDraftSavedPath(null); setDraftError(null); }
  async function previewServoDraft() {
    if (draftPending.current || renderedDraftVersion !== draftVersion.current || !draftInputsValid) return;
    draftPending.current = true; setDraftBusy(true); setDraftError(null); setDraftPreview(null); setPreviewedDraft(null); setDraftSavedPath(null);
    const epoch = draftGeneration.current; const version = draftVersion.current; const draft = draftArguments();
    try {
      const document = JSON.parse(await invoke<string>("preview_servo_panel_draft", {draft}));
      const widgets = document.panel.widgets.map((widget: {kind: string; label: string; action_id?: string; source?: string}) => widget.kind === "button"
        ? {kind: "button", label: widget.label, actionId: widget.action_id}
        : {kind: widget.kind, label: widget.label, source: widget.source, value: widget.kind === "indicator" ? false : null});
      if (mounted.current && epoch === draftGeneration.current) { setDraftPreview({title: document.panel.title, widgets} as ProjectedWorkspacePanel); setPreviewedDraft(draft); previewVersion.current = version; }
    } catch (reason) { if (mounted.current && epoch === draftGeneration.current) setDraftError(String(reason)); }
    finally { draftPending.current = false; if (mounted.current) setDraftBusy(false); }
  }
  async function saveServoDraft() {
    if (draftPending.current || !draftPreview || !previewedDraft || previewVersion.current !== draftVersion.current || draftPath !== draftPathCurrent.current || !draftInputsValid || !draftPath.trim()) return;
    draftPending.current = true; setDraftBusy(true); setDraftError(null); setDraftSavedPath(null);
    const epoch = draftGeneration.current; const path = draftPath;
    try {
      const saved = await invoke<string>("save_new_servo_panel_draft", {draft: previewedDraft, path});
      if (mounted.current) setDraftSavedPath({path: saved, earlier: epoch !== draftGeneration.current});
    } catch (reason) { if (mounted.current) setDraftError(`Save to ${path}: ${String(reason)}`); }
    finally { draftPending.current = false; if (mounted.current) setDraftBusy(false); }
  }
  const [linResult, setLinResult] = useState<LinReport | null>(null);
  const [linBusy, setLinBusy] = useState(false);
  const [linError, setLinError] = useState<string | null>(null);
  const linPending = useRef(false);
  async function runLinDemo() {
    if (linPending.current) return;
    linPending.current = true; setLinBusy(true); setLinResult(null); setLinError(null);
    try {
      const result = await invoke<LinReport>("run_virtual_lin_demo", {});
      if (mounted.current) setLinResult(result);
    } catch (reason) { if (mounted.current) setLinError(String(reason)); }
    finally { linPending.current = false; if (mounted.current) setLinBusy(false); }
  }
  const [demoTargetA, setDemoTargetA] = useState("600");
  const [demoTargetB, setDemoTargetB] = useState("0");
  const [demoBusy, setDemoBusy] = useState(false);
  const [demoResult, setDemoResult] = useState<TwoMotorReport | null>(null);
  const [demoError, setDemoError] = useState<string | null>(null);
  const demoPending = useRef(false);
  const validDemoTarget = (value: string) => /^(0|[1-9][0-9]*)$/.test(value) && Number(value) <= 1000;
  async function runTwoMotorDemo() {
    if (demoPending.current || !validDemoTarget(demoTargetA) || !validDemoTarget(demoTargetB)) return;
    demoPending.current = true; setDemoBusy(true); setDemoResult(null); setDemoError(null);
    try {
      const result = await invoke<TwoMotorReport>("run_virtual_two_motor_demo", {targetA: Number(demoTargetA), targetB: Number(demoTargetB)});
      if (mounted.current) setDemoResult(result);
    } catch (reason) { if (mounted.current) setDemoError(String(reason)); }
    finally { demoPending.current = false; if (mounted.current) setDemoBusy(false); }
  }
  const [path, setPath] = useState("");
  const [report, setReport] = useState<Snapshot | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [uncertain, setUncertain] = useState(false);
  const [discardConfirmation, setDiscardConfirmation] = useState<Snapshot | null>(null);
  const [matrixStatus, setMatrixStatus] = useState<string | null>(null);
  const [projectStatus, setProjectStatus] = useState<string | null>(null);
  const [ticketStatus, setTicketStatus] = useState<string | null>(null);
  const [fdStatus, setFdStatus] = useState<string | null>(null);
  const [mixedStatus, setMixedStatus] = useState<string | null>(null);
  const [selectedRaw, setSelectedRaw] = useState<string | null>(null);
  const [watchFocusError, setWatchFocusError] = useState<string | null>(null);
  const watchFocusRequest = useRef(0);
  const [traceIdFilter, setTraceIdFilter] = useState("");
  const [trackedJob, setTrackedJob] = useState<VirtualWorkspaceJob | null>(null);
  const [jobError, setJobError] = useState<string | null>(null);
  const [readerSubmitting, setReaderSubmitting] = useState(false);
  const [readerReveal, setReaderReveal] = useState(0);
  const readerPending = useRef(false);
  const currentJob = useRef<VirtualWorkspaceJob | null>(null);
  const pending = useRef(false);
  const generation = useRef(0);
  const mounted = useRef(false);
  const latest = useRef<Snapshot | null>(null);
  const [layout, setLayout] = useState(() => {
    try { return parseLayout(window.localStorage?.getItem('cansim.virtual.layout.v1') ?? null); } catch { return defaultLayout(); }
  });
  const [detachError, setDetachError] = useState<string | null>(null);
  const [detached, setDetached] = useState<GraphicsDescriptor | null>(null);
  const detachGeneration = useRef(0);
  const dragged = useRef<Pane | null>(null);
  const [focusedPane, setFocusedPane] = useState<Pane | "all">("all");
  function saveLayout(next: ReturnType<typeof defaultLayout>) {
    setLayout(next);
    try { window.localStorage?.setItem('cansim.virtual.layout.v1', JSON.stringify(next)); } catch { /* preferences are optional */ }
  }
  function paneHeader(pane: Pane, title: string) {
    const index = layout.order.indexOf(pane);
    return <header aria-label={`${title} dock handle`} draggable onDragStart={event => { dragged.current = pane; event.dataTransfer.setData('text/plain', pane); event.dataTransfer.effectAllowed = 'move'; }} onDragEnd={() => { dragged.current = null; }} onDragOver={event => event.preventDefault()}
      onDrop={event => { event.preventDefault(); if (dragged.current) saveLayout(movePane(layout, dragged.current, pane)); dragged.current = null; }}>
      <h3>{title}</h3><details className="virtual-pane-menu"><summary>Move / resize</summary><button aria-label={`Move ${title} earlier`} disabled={index === 0} onClick={() => saveLayout(movePane(layout, pane, layout.order[index - 1]))}>Move earlier</button>
      <button aria-label={`Move ${title} later`} disabled={index === 2} onClick={() => saveLayout(movePane(layout, layout.order[index + 1], pane))}>Move later</button>
      <label>Width <input aria-label={`${title} width`} type="range" min="200" max="1200" step="10" value={layout.sizes[pane]} onChange={event => saveLayout(resizePane(layout, pane, Number(event.target.value)))} /></label></details>
    </header>;
  }
  useEffect(() => {
    if (browserPreview) return;
    let active = true; const epoch = detachGeneration.current;
    void invoke<GraphicsDescriptor | null>('virtual_graphics_detached', {}).then(open => { if (active && epoch === detachGeneration.current) setDetached(open); }).catch(reason => { if (active && epoch === detachGeneration.current) setDetachError(String(reason)); });
    return () => { active = false; };
  }, []);
  useEffect(() => {
    if (!detached) return;
    let active = true, pendingStatus = false;
    const poll = async () => {
      if (!active || pendingStatus) return;
      pendingStatus = true;
      try { const open = await invoke<GraphicsDescriptor | null>('virtual_graphics_detached', {}); if (active) setDetached(open); }
      catch (reason) { if (active) setDetachError(String(reason)); }
      finally { pendingStatus = false; }
    };
    const timer = window.setInterval(poll, 500);
    return () => { active = false; window.clearInterval(timer); };
  }, [detached]);

  function trackJob(job: VirtualWorkspaceJob) {
    const source = virtualJobOwner(job.id);
    if (!source || (latest.current && latest.current.instanceId !== source) || !["running", "succeeded", "failed"].includes(job.state)) throw new Error("Invalid or foreign virtual job identity/result");
    const previous = currentJob.current;
    if (previous?.id === job.id && previous.state !== "running" && job.state === "running") return;
    if (previous?.id !== job.id) setJobError(null);
    currentJob.current = job; setTrackedJob(job);
  }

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
    if (previous && previous.instanceId !== next.instanceId) { currentJob.current = null; setTrackedJob(null); setJobError(null); }
    if (!previous && currentJob.current && !currentJob.current.id.startsWith(`${next.instanceId}:job:`)) {
      // A job admitted before any workspace was open must still belong to the
      // newly observed owner. Do not attach a foreign job to this run.
      currentJob.current = null; setTrackedJob(null); setJobError("The previous recording job belongs to a different virtual owner");
    }
    latest.current = next;
    if (next.job) trackJob(next.job);
    setReport(next); return true;
  }
  useEffect(() => {
    if (browserPreview || !trackedJob || trackedJob.state !== "running") return;
    const id = trackedJob.id, instance = latest.current?.instanceId;
    let active = true, querying = false;
    const poll = async () => {
      if (!active || querying) return;
      querying = true;
      try {
        const next = await invoke<VirtualWorkspaceJob>("get_virtual_workspace_job", { jobId: id });
        const observedInstance = latest.current?.instanceId;
        if (!active || currentJob.current?.id !== id || (instance ? observedInstance !== instance : !!observedInstance && !id.startsWith(`${observedInstance}:job:`))) return;
        if (next.id !== id) throw new Error("Job reply belongs to a different operation");
        trackJob(next);
        if (next.state === "failed") setJobError(previous => previous ?? next.error ?? "Virtual workspace operation failed");
      } catch (reason) {
        // Status failure is distinct from engine mutation failure. Preserve
        // the job ID and never resubmit Open/read/control to recover a result.
        if (active && currentJob.current?.id === id) setJobError(previous => previous ?? String(reason));
      } finally { querying = false; }
    };
    void poll(); const timer = window.setInterval(poll, 500);
    return () => { active = false; window.clearInterval(timer); };
  }, [trackedJob?.id, trackedJob?.state]);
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
      if (accept(next, expected, replacing)) {
        setUncertain(false);
        if (command === "get_virtual_motor_workspace" && !next.job && currentJob.current?.state === "running") {
          // An explicit owner recovery can establish that no work remains
          // active even if its bounded job result was lost/evicted. This does
          // not invent a successful result or repeat the original operation.
          currentJob.current = null; setTrackedJob(null);
          setJobError("Previous job result was not recovered; the current owner reports no active job");
        }
      }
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
  const currentDetached = !!report && !!detached && detached.instanceId === report.instanceId && detached.sessionRef === report.sessionRef && detached.token === report.token;
  const jobRunning = trackedJob?.state === "running" || report?.job?.state === "running";
  const blocked = busy || jobRunning || readerSubmitting;
  // The writer snapshot can say saved before the admitted Save job settles.
  const saving = (trackedJob?.kind === "save" && trackedJob.state === "running") || (report?.job?.kind === "save" && report.job.state === "running");
  const protectedRecording = !!report?.recording && !["saved", "discarded"].includes(report.recording.state);
  const mayOpen = !blocked && !running && !uncertain && !protectedRecording;
  // A failed Start can leave the engine Ready but with an existing attempt.
  // Start must never retry or reuse that attempt, even after discard.
  const mayStart = !blocked && !uncertain && report?.phase === "ready" && !report.recording;
  const mayTarget = !blocked && !uncertain && running && report.admittedCommands < 256;
  const mayAdvance = !blocked && !uncertain && running && ms(report.virtualTimeNs) <= 59_900;
  const terminal = report && ["stopped", "completed", "faulted"].includes(report.phase);
  function selectRaw(sequence: string) {
    watchFocusRequest.current++; setWatchFocusError(null); setSelectedRaw(sequence);
  }
  const watchFocusEpoch = generation.current;
  async function inspectWatchedFrame(sequence: string, identity: WatchFocusIdentity) {
    const sameRun = () => generation.current === watchFocusEpoch && latest.current === report && !!report && report.instanceId === identity.instanceId && report.sessionRef === identity.sessionRef && report.revision === identity.revision;
    if (!sameRun()) return;
    const request = ++watchFocusRequest.current;
    const validRun = () => watchFocusRequest.current === request && sameRun();
    try {
      const selected = await invoke<Selection>("get_virtual_arxml_selection", {});
      if (!validRun()) return;
      if (selected.revision !== identity.selectionRevision || selected.digest !== identity.digest || selected.channelPath !== identity.channelPath) {
        setWatchFocusError("ARXML selection changed; select the signal again before inspecting its frame."); return;
      }
      setWatchFocusError(null); setSelectedRaw(sequence); setFocusedPane("all");
    } catch (reason) { if (validRun()) setWatchFocusError(`Could not verify the ARXML selection: ${String(reason)}`); }
  }
  const selectedObservation = report?.observations.find(raw => raw.sequence === selectedRaw);
  const traceIdText = traceIdFilter.trim();
  const parsedTraceId = /^(?:0[xX][0-9a-fA-F]+|[0-9]+)$/.test(traceIdText) ? Number(traceIdText) : NaN;
  const invalidTraceId = traceIdText !== "" && (!Number.isInteger(parsedTraceId) || parsedTraceId > 0x7ff);
  // This only filters the bounded display snapshot; it never changes acquisition or evidence.
  const visibleObservations = report?.observations.filter(raw => !traceIdText || (!invalidTraceId && raw.identifier === parsedTraceId)) ?? [];
  const selectedHiddenByFilter = !!selectedObservation && !visibleObservations.some(raw => raw.sequence === selectedRaw);
  // Status is a projection of one raw fact. Never label the current/latest
  // status as belonging to a different selected frame.
  const selectedStatus = report && selectedRaw
    ? retainedStatusSamples(report).find(status => status.rawSequence === selectedRaw)
    : undefined;
  const mayReset = !blocked && !uncertain && (!!terminal || (report?.phase === "ready" && !!report.recording)) && !protectedRecording;
  const maySave = !blocked && !uncertain && !!report?.recording && ["stopped", "completed"].includes(report.phase) && !["saved", "failed", "discarded"].includes(report.recording.state);
  const mayDiscard = !blocked && !uncertain && !!report && !running && protectedRecording;
  const confirmationCurrent = !!discardConfirmation && !!report && discardConfirmation.instanceId === report.instanceId && discardConfirmation.sessionRef === report.sessionRef && discardConfirmation.revision === report.revision;
  const open = (generated: boolean) => {
    if (!mayOpen || (generated && !path.trim())) return;
    return request("load_virtual_motor_workspace", { path: generated ? path.trim() : null, expectedRevision: latest.current?.revision ?? "0" });
  };
  const control = (action: Control) => {
    if (!report || blocked || readerPending.current) return;
    if (action.kind === "start" && !mayStart) return;
    if (action.kind === "target" && (!mayTarget || !report.actions.some(a => a.id === action.actionId))) return;
    if (action.kind === "advance" && !mayAdvance) return;
    if (action.kind === "stop" && !running) return;
    if (action.kind === "newRun" && !mayReset) return;
    if (action.kind === "saveRecording" && !maySave) return;
    if (action.kind === "discardRecording") return;
    if (action.kind === "stop" && uncertain) return stopUncertain(report);
    return request("control_virtual_motor_workspace", { token: report.token, action, expectedRevision: report.revision }, report, action.kind === "newRun");
  };
  function beginDiscard() {
    if (!mayDiscard || !report || latest.current !== report) return;
    setDiscardConfirmation(report);
  }
  function confirmDiscard() {
    const expected = discardConfirmation;
    setDiscardConfirmation(null);
    // A confirmation grants authority only for the exact snapshot displayed;
    // a poll or another client changing the owner invalidates that choice.
    if (!mayDiscard || !confirmationCurrent || !expected || latest.current !== report || readerPending.current) return;
    return request("control_virtual_motor_workspace", {token: expected.token, expectedRevision: expected.revision, action: {kind: "discardRecording"}}, expected);
  }
  async function stopUncertain(expected: Snapshot) {
    if (pending.current || jobRunning || !mounted.current || browserPreview) return;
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

  // The portal moves presentation, not ownership: guards and handlers remain in
  // this component even while Bench or Settings are hidden by the shell.
  const virtualCommands = <section className="virtual-command-area" aria-label="Virtual workspace command area" hidden={!active && !running && !uncertain && !jobRunning && !jobError && !report?.fault && report?.phase !== "faulted" && !protectedRecording}>
    <div className="virtual-command-row"><strong>Virtual workspace</strong>
      {report ? <><span className="virtual-command-source">Run #{report.token} · {report.phase} · {ms(report.virtualTimeNs)} ms virtual time{report.recording ? ` · recording: ${saving ? "saving" : report.recording.state === "recording" ? "active" : report.recording.state}` : report.recordingAvailable ? " · recording on Start" : " · memory only"}</span>
        <div className="virtual-run-controls" aria-label="Host virtual run controls">
          <button onClick={() => control({ kind: "start" })} disabled={!mayStart} aria-label="Start virtual run">Start</button>
          <button onClick={() => control({ kind: "advance", deltaMs: 100 })} disabled={!mayAdvance}>Advance 100 ms</button>
          <button onClick={() => control({ kind: "stop" })} disabled={blocked || !running} aria-label="Stop virtual run">Stop</button>
          <button onClick={() => control({ kind: "saveRecording" })} disabled={!maySave} aria-label="Save virtual recording">Save</button>
          <button onClick={() => control({ kind: "newRun" })} disabled={!mayReset} aria-label="New virtual run">New run</button>
          <button onClick={refresh} disabled={busy} aria-label="Refresh virtual snapshot">Refresh</button>
        </div><div className="virtual-view-controls" aria-label="Virtual workbench views" hidden={!active}>
          <span>View</span>{([['all', 'All'], ['panel', 'Panel'], ['graphics', 'Graphics'], ['trace', 'Raw trace']] as const).map(([pane, label]) =>
            <button key={pane} aria-label={pane === 'all' ? 'All views' : `${label} view`} aria-pressed={focusedPane === pane} onClick={() => setFocusedPane(pane)}>{label}</button>)}
        </div></> : <span className="virtual-command-source">No workspace loaded</span>}
    </div>
    {uncertain && <p className="warning">Virtual reply uncertain. Refresh before further input; {jobRunning ? "Stop waits for the storage operation." : "Stop remains available for a running virtual run."}</p>}
    {jobRunning && <p className="warning">Virtual storage operation in progress · Stop waits for it to finish.</p>}
    {jobError && <p className="error" role="alert">Virtual job inspection: {jobError}. No operation was retried.</p>}
    {(report?.fault || report?.phase === "faulted") && <p className="error" role="alert">Virtual run fault: {report.fault || "details unavailable"}</p>}
    {report?.recording?.state === "failed" && <p className="error" role="alert">Virtual recording failed{report.recording.failure ? `: ${report.recording.failure}` : "."}</p>}
    {!running && protectedRecording && <div className="warning">
      <p>This run has an unsaved recording. Save it or explicitly discard it before opening another workspace or starting a new run.</p>
      <button onClick={beginDiscard} disabled={!mayDiscard}>Discard unsaved recording</button>
      {confirmationCurrent && <div role="alert"><p>Discard the recording for run #{discardConfirmation.token}? You cannot cleanly save it afterward. Failed recordings cannot be cleanly saved. Attempt files are not deleted; they may only contain recoverable partial evidence.</p>
        <button onClick={confirmDiscard} disabled={!mayDiscard}>Confirm discard recording</button><button onClick={() => setDiscardConfirmation(null)}>Cancel discard</button></div>}
    </div>}
  </section>;
  if (browserPreview) return <section className="card" hidden={area !== "bench" && area !== "operate"}><h2>Virtual motor workspace</h2><p>Interactive workspaces are unavailable in browser preview. Open the native desktop app.</p></section>;
  return <section className="card virtual-motor-workspace" aria-label="Virtual motor workspace" hidden={area !== "bench" && area !== "operate" && (area !== "analysis" || !showAnalysisRecordings)}>
    <h2>{area === "bench" ? "Bench setup" : area === "analysis" ? "Virtual recordings" : "Virtual operation"}</h2>
    {toolbarTarget ? createPortal(virtualCommands, toolbarTarget) : virtualCommands}
    <section className="virtual-bench" aria-label="Virtual bench setup" hidden={area !== "bench"}>
    <div className="virtual-bench-heading"><div><h3>Network setup</h3><p>Open the virtual servo demo to prepare a run. It does not start time or connect hardware.</p></div>{report && onOpenOperate && <button onClick={onOpenOperate}>Open virtual operation</button>}</div>
    <div aria-label="Virtual workspace setup" className="virtual-workspace-setup"><div className="filters">
      <button className="wb-command-primary" onClick={() => { if (mayOpen) return request("load_virtual_servo_example", { expectedRevision: latest.current?.revision ?? "0" }); }} disabled={!mayOpen}>Open virtual servo demo</button>
      <button onClick={() => open(false)} disabled={!mayOpen}>Open example</button>
      <button onClick={() => request("get_virtual_motor_workspace", { token: null })} disabled={busy}>Recover current virtual workspace</button>
      <details><summary>AI access and workspace setup</summary><VirtualAiAccess /></details>
      <details><summary>Open generated workspace</summary><label>Generated workspace path<input aria-label="Generated workspace path" value={path} disabled={!mayOpen} placeholder="Absolute path to bench.json" onChange={event => setPath(event.target.value)} /></label>
      <button onClick={() => open(true)} disabled={!mayOpen || !path.trim()}>Open generated workspace</button></details>
    </div></div>
    {error && <p className="error" role="alert">Virtual workspace: {error}</p>}
    {uncertain && <p className="warning">Snapshot may be stale. Refresh before further input.</p>}
    {report ? <section className="virtual-topology" aria-label="Configured virtual network">
      <header><div><h3>{report.name}</h3><p>Configured virtual motor workspace · motor-target-v1</p></div><span>Virtual</span></header>
      <ol className="virtual-topology-flow">
        <li><svg className="topology-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true"><rect x="3" y="3" width="18" height="14" rx="1"/><path d="M12 17v4M8 21h8"/></svg><div><strong>Cansim host</strong><small>Virtual controller</small></div></li>
        <li><svg className="topology-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true"><path d="M2 12h20M7 12V7m10 5v5"/><circle cx="7" cy="5" r="2"/><circle cx="17" cy="19" r="2"/></svg><div><strong>Virtual CAN</strong><small>Simulated network</small></div></li>
        <li><svg className="topology-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true"><rect x="5" y="5" width="14" height="14" rx="2"/><path d="M9 2v3m6-3v3M9 19v3m6-3v3M2 9h3m-3 6h3m14-6h3m-3 6h3"/></svg><div><strong>Simulated motor ECU</strong><small>Virtual participant</small></div></li>
      </ol><p className="signal-source">Configuration view of the fixed virtual model. No physical connection or ECU presence is inferred.</p>
    </section> : <p className="virtual-topology-empty">Open a virtual workspace to see its network setup.</p>}
    <p className="signal-source">This active servo topology is fixed. The separate project and protocol examples below have their own virtual-only setup.</p>
    <details aria-label="Physical C5 capture"><summary>Physical C5 capture workspace</summary><CaptureWorkspace /></details>
    <div className="virtual-bench-tools" aria-label="More virtual setup tools">
      <p>Explore definitions or prepare separate virtual examples. These tools do not change the active run.</p>
      <details aria-label="Offline trace files"><summary>Offline trace files</summary><AscInspector /></details>
      <details aria-label="Matrix explorer"><summary>Matrix explorer <span role="status">{matrixStatus}</span></summary>
        <MatrixExplorer onStatusChange={setMatrixStatus} />
      </details>
      <details aria-label="Project and panel authoring"><summary>Project and panel authoring <span role="status">{[projectStatus, draftBusy ? "Servo panel: running" : draftError ? `Servo panel: ${draftError}` : null].filter(Boolean).join(" · ")}</span></summary>
        <VirtualMotorProject onStatusChange={setProjectStatus} />
    <section aria-label="Create servo panel draft">
      <h3>Create servo panel</h3>
      <p>Build a separate virtual two-preset panel. Draft changes, preview and saving do not alter the current run. Save any current recording before later opening the saved workspace.</p>
      <div className="filters">
        <label>Panel title<input aria-label="Panel title" value={draftTitle} disabled={draftBusy} onChange={event => draftChanged(() => setDraftTitle(event.target.value))} /></label>
        <label>Low button label<input aria-label="Low button label" value={draftLowLabel} disabled={draftBusy} onChange={event => draftChanged(() => setDraftLowLabel(event.target.value))} /></label>
        <label>Low target ticks<input aria-label="Low target ticks" type="number" min="0" max="1000" step="1" value={draftLowTicks} disabled={draftBusy} onChange={event => draftChanged(() => setDraftLowTicks(event.target.value))} /></label>
        <label>High button label<input aria-label="High button label" value={draftHighLabel} disabled={draftBusy} onChange={event => draftChanged(() => setDraftHighLabel(event.target.value))} /></label>
        <label>High target ticks<input aria-label="High target ticks" type="number" min="0" max="1000" step="1" value={draftHighTicks} disabled={draftBusy} onChange={event => draftChanged(() => setDraftHighTicks(event.target.value))} /></label>
        <button onClick={previewServoDraft} disabled={draftBusy || !draftInputsValid}>Preview servo panel</button>
      </div>
      {!draftInputsValid && <p className="error">Targets must be whole ticks from 0 to 1000.</p>}
      {draftBusy && <p role="status">Processing servo panel draft…</p>}
      {draftError && <p role="alert" className="error">Servo panel draft: {draftError}</p>}
      {draftPreview && <div aria-label="Servo panel draft preview"><h4>Draft preview · controls are inactive</h4><WorkspacePanel panel={draftPreview} targetEnabled={false} onAction={() => {}} />
        <p>Low: {draftLowTicks} ticks · High: {draftHighTicks} ticks</p>
        <label>New workspace file path<input aria-label="New workspace file path" value={draftPath} disabled={draftBusy} placeholder="Absolute path to a new JSON file" onChange={event => {draftGeneration.current++; draftPathCurrent.current = event.target.value; setDraftPath(event.target.value); setDraftSavedPath(null);}} /></label>
        <button onClick={saveServoDraft} disabled={draftBusy || !draftPath.trim()}>Save new servo workspace</button>
        <p>Choose an absolute path for a new file. Existing files are never overwritten. Save creates inert JSON; it does not open or start a run.</p>
      </div>}
      {draftSavedPath && <p role="status">{draftSavedPath.earlier ? `Saved earlier draft: ${draftSavedPath.path}; current draft or destination has changed.` : `Saved new workspace: ${draftSavedPath.path}`}</p>}
    </section>
      </details>
      <details aria-label="Offline Jira ticket"><summary>Offline Jira ticket</summary><JiraTicket/></details>
      <details aria-label="Isolated protocol examples"><summary>Isolated protocol examples <span role="status">{[ticketStatus, fdStatus, mixedStatus, linBusy ? "LIN example: running" : linError ? `LIN example: ${linError}` : null, demoBusy ? "Two-motor example: running" : demoError ? `Two-motor example: ${demoError}` : null].filter(Boolean).join(" · ")}</span></summary>
        <LocalTicket onStatusChange={setTicketStatus} />
        <VirtualFdArxmlDemo onStatusChange={setFdStatus} />
        <VirtualCanLinDemo onStatusChange={setMixedStatus} />
    <section aria-label="Virtual LIN demonstration">
      <h3>Virtual LIN schedule</h3>
      <p>Runs an isolated, finite LIN-only schedule. Headers and responses are logical facts at virtual times; break and sync do not model wire duration. This does not connect hardware, synchronize with CAN, change the active workspace or create a recording.</p>
      <button onClick={runLinDemo} disabled={linBusy}>Run virtual LIN demo</button>
      {linBusy && <p role="status">Running isolated virtual LIN demonstration…</p>}
      {linError && <p className="error" role="alert">Virtual LIN demonstration: {linError}</p>}
      {linResult && <div aria-label="Virtual LIN results">
        <p>{linResult.network_id} · {linResult.profile} · isolated LIN session · {linResult.period_ms} ms schedule · {linResult.at_ns} ns virtual time</p>
        <ol>{linResult.events.map(event => <li key={event.sequence}>
          {event.kind === "header" ? <><strong>Header</strong> #{event.sequence} · {event.at_ns} ns · {event.participant} · ID {hexByte(event.identifier)} · protected ID {hexByte(event.protected_identifier)} · {event.break} break · sync {hexByte(event.sync_byte)}</> : <><strong>Response</strong> #{event.sequence} · {event.at_ns} ns · {event.participant} · header #{event.header_sequence} · data {event.data.map(byte => byte.toString(16).padStart(2, "0")).join(" ")} · enhanced checksum {hexByte(event.checksum)}</>}
        </li>)}</ol>
      </div>}
    </section>
    <section aria-label="Two-network virtual demonstration">
      <h3>Two-network virtual motor demonstration</h3>
      <p>Runs two simulated motors for 100 ms of virtual time in an isolated session. It does not change the active workspace or create a recording. Model position is not physical servo feedback.</p>
      <div className="filters">
        <label>CAN A target (0–1000 ticks)<input type="number" min="0" max="1000" step="1" aria-label="CAN A target" value={demoTargetA} disabled={demoBusy} onChange={event => setDemoTargetA(event.target.value)} /></label>
        <label>CAN B target (0–1000 ticks)<input type="number" min="0" max="1000" step="1" aria-label="CAN B target" value={demoTargetB} disabled={demoBusy} onChange={event => setDemoTargetB(event.target.value)} /></label>
        <button onClick={runTwoMotorDemo} disabled={demoBusy || !validDemoTarget(demoTargetA) || !validDemoTarget(demoTargetB)}>Run two-network virtual demo</button>
      </div>
      {demoBusy && <p role="status">Running isolated virtual demonstration…</p>}
      {demoError && <p className="error" role="alert">Virtual demonstration: {demoError}</p>}
      {demoResult && <div aria-label="Two-network virtual results">
        <p>{demoResult.project.name} · project {demoResult.project.project_id} · revision {demoResult.project.revision} · {demoResult.profile} · status period {demoResult.status_period_ms} ms · {demoResult.at_ns} ns virtual time</p>
        <ul>{demoResult.motors.map(motor => { const binding = demoResult.bindings.find(item => item.motor_participant === motor.motor_participant); return <li key={motor.motor_participant}>{motor.network_id} · {motor.motor_participant} · target {binding?.target_ticks ?? "unavailable"} ticks · model position {motor.position_ticks} ticks</li>; })}</ul>
        <h4>Original virtual observations</h4>
        <ul>{demoResult.observations.map(item => <li key={item.sequence}>#{item.sequence} · {item.at_ns} ns · {item.network_id} · {item.source_participant}/{item.source_port} · {item.identifier_format} · {item.frame_form} · 0x{item.identifier.toString(16).toUpperCase()} · {item.data.map(byte => byte.toString(16).padStart(2, "0")).join(" ")}</li>)}</ul>
        <p>Logical virtual CAN only; no physical timing, CAN FD hardware or LIN is demonstrated.</p>
      </div>}
    </section>
      </details>
    </div>
    </section><section className="virtual-workspace-document" aria-label="Virtual operation" hidden={area !== "operate"}>
    <p className="subtitle" aria-label="Suggested next step">Virtual only · manual stepping · no hardware. Next step: {nextVirtualStep(report, {uncertain, busy, jobRunning, readerSubmitting, jobError})}</p>
    {error && <p className="error" role="alert">Virtual workspace: {error}</p>}
    {uncertain && <p className="warning">Snapshot may be stale. Refresh before further input; {jobRunning ? "Stop waits for the active storage operation." : "Stop remains available for a running virtual run."}</p>}
    {!report && <p>Open the bundled example or a generated version1/version2/version3 motor-target-v1 workspace in Bench. Opening does not start it.</p>}
    {report && <>
      <div aria-label="Virtual recording status">
        {report.recording?.failure && <p className="error">Recording failure: {report.recording.failure}</p>}
        {trackedJob && trackedJob.state !== "succeeded" && <p role="status">{trackedJob.kind}: {trackedJob.stage} · {trackedJob.state === "failed" ? `at least ${trackedJob.completedFactWrites} confirmed fact writes` : `${trackedJob.completedFactWrites} completed fact writes`} · {trackedJob.state}.</p>}
        {jobRunning && <p className="warning">Storage operation in progress. The chart and readouts show the last settled engine state. Stop cannot interrupt the storage operation; no additional operation is queued.</p>}
        {jobError && <p className="error" role="alert">Job inspection: {jobError}. No operation was retried.</p>}
      </div>
      <div className="virtual-document-tools">
      <details aria-label="Virtual workspace details"><summary>Workspace details</summary>
      <p>{report.name} · status every {report.statusPeriodMs} ms.</p>
      {report.recording && <p>Current recording · {report.recording.state} · {recordingWriteCount(report.recording)}{report.recording.state === "saved" && report.recording.finalizedFactCount !== null ? ` · ${report.recording.finalizedFactCount} finalized facts` : ""}.</p>}
      <details><summary>Session identity</summary><p className="subtitle">Shared UI/MCP session: {report.sessionRef} · revision {report.revision}. External actions refresh here; only explicit Advance changes virtual time.</p></details>
      <details><summary>Recording information</summary><p>{report.recordingAvailable ? "Virtual runs are recorded by default. Stop freezes the run; Save finalizes the original evidence." : "Memory-only run; managed recording storage is not configured."}</p></details>
      {trackedJob?.state === "succeeded" && <p>Last successful job · {trackedJob.kind}: {trackedJob.stage} · {trackedJob.completedFactWrites} completed fact writes · succeeded.</p>}
      <details><summary>Run semantics</summary><p className="subtitle">Targets are fixed positions, not held direction buttons. {report.cyclicCommand
        ? `${report.cyclicCommand.name} stages the latest input for each ${report.cyclicCommand.periodMs} ms deadline, with no transmission until an input is staged. Receipt applies at the next strictly future 10 ms plant tick.`
        : "Input applies at the next 10 ms plant tick."} Only Advance moves virtual time. Stop freezes this run; New run clears its history. Limit:60 s /256 input actions.</p></details>
      </details>
      <details><summary>Layout</summary><button onClick={() => saveLayout(defaultLayout())}>Restore layout</button></details>
      {report.recording?.state === "saved" && !blocked && !uncertain && !jobError && trackedJob?.state !== "failed" && onOpenRecordings && <button onClick={() => { setReaderReveal(value => value + 1); onOpenRecordings(); }}>Review saved recordings</button>}
      </div>
      {report.fault && <p className="error">Run fault: {report.fault}</p>}
      <div className="virtual-content-grid"><div className="virtual-dock">
      <section className="virtual-dock-pane" aria-label="Panel pane" hidden={focusedPane !== 'all' && focusedPane !== 'panel'} style={{order: layout.order.indexOf('panel'), flexBasis: layout.sizes.panel}}>{paneHeader('panel', 'Panel')}
      {!report.panel && <div className="filters">{report.actions.map(action => <button key={action.id} aria-label={`Target ${action.id}`} onClick={() => control({ kind: "target", actionId: action.id })} disabled={!mayTarget}>{action.id} → {action.targetTicks} ticks</button>)}</div>}
      {report.panel ? <>
        <WorkspacePanel panel={report.panel} targetEnabled={!!mayTarget} onAction={actionId => control({kind:"target", actionId})} />
      </> : <dl>
        <dt>Requested target</dt><dd>{report.requestedTargetTicks === null ? "None" : `${report.requestedTargetTicks} ticks`}</dd>
        <dt>Reported target</dt><dd>{report.latestStatus ? `${report.latestStatus.targetTicks} ticks` : "No status received yet"}</dd>
        <dt>Reported actual</dt><dd>{report.latestStatus ? `${report.latestStatus.actualTicks} ticks` : "No status received yet"}</dd>
      </dl>}
      <VirtualArxmlWatch report={report} blocked={!!blocked || uncertain} onChoiceChange={() => {watchFocusRequest.current++;setWatchFocusError(null);}} onInspect={inspectWatchedFrame} />
      {watchFocusError && <p role="alert">{watchFocusError}</p>}
      <p className="subtitle">Reported values are historical simulated status, not live health or measured shaft position. Units are fixture ticks (0–1000), not degrees.</p>
      {report.latestStatus && <p>Simulated status at {ms(report.latestStatus.atNs)} ms · raw #{report.latestStatus.rawSequence} · {report.latestStatus.moving ? "moving" : "not moving"}.</p>}
      </section><section className="virtual-dock-pane" aria-label="Graphics pane" hidden={focusedPane !== 'all' && focusedPane !== 'graphics'} style={{order: layout.order.indexOf('graphics'), flexBasis: layout.sizes.graphics}}>{paneHeader('graphics', 'Graphics')}
        <button disabled={!!detached} onClick={() => { detachGeneration.current++; setDetachError(null); const source = {instanceId: report.instanceId, sessionRef: report.sessionRef, token: report.token}; void invoke('open_virtual_graphics', source).then(() => setDetached(source)).catch(reason => setDetachError(String(reason))); }}>Detach graphics</button>
        {detachError && <p className="error" role="alert">Graphics: {detachError}</p>}
        {currentDetached && <p>Graphics is detached. Close its window or choose Re-dock to return it here.</p>}
        {detached && !currentDetached && <p>Graphics window remains pinned to {detached.sessionRef}. Close it before detaching this run.</p>}
        <div aria-label="Inline virtual graphics" hidden={currentDetached}><VirtualGraphics report={report} selectedRaw={selectedRaw} onSelect={selectRaw} /></div>
        {selectedRaw && <p>Selected raw #{selectedRaw}{selectedHiddenByFilter ? ' is hidden by the CAN ID filter in the loaded raw trace.' : selectedObservation ? ' in the loaded raw trace.' : ' is outside this display window.'}</p>}
      </section><section className="virtual-dock-pane" aria-label="Raw trace pane" hidden={focusedPane !== 'all' && focusedPane !== 'trace'} style={{order: layout.order.indexOf('trace'), flexBasis: layout.sizes.trace}}>{paneHeader('trace', 'Raw trace')}
      <p>{report.totalObservations} original virtual observations · {report.admittedCommands} admitted {report.cyclicCommand ? 'input actions' : 'commands'}.</p>
      <p>{report.omittedObservations} earlier observations omitted from this display (last64 only); not CAN loss. A status raw reference may be outside this window.</p>
      <VirtualArxml report={report} blocked={!!blocked || uncertain} selectedRaw={selectedRaw} onSelect={selectRaw} />
      <div className="filters"><label>Filter loaded raw table by CAN ID<input type="text" aria-label="Filter loaded raw table by CAN ID" placeholder="e.g. 0x100 or 256" value={traceIdFilter} onChange={event => setTraceIdFilter(event.target.value)} aria-invalid={invalidTraceId}/></label><button onClick={() => setTraceIdFilter("")} disabled={!traceIdFilter}>Clear CAN ID filter</button></div>
      {invalidTraceId && <p className="error" role="alert">Enter a standard CAN ID from 0 to 2047, as decimal or 0x hexadecimal.</p>}
      <p>Original virtual trace · {visibleObservations.length} of {report.observations.length} loaded observations shown in the raw table. This only filters the raw table in the loaded window; the ARXML interpretation and chart remain unfiltered. Capture and saved recordings are unchanged.</p>
      {selectedHiddenByFilter && <p>Selected raw #{selectedRaw} is hidden by the CAN ID filter; its original frame remains in the inspector.</p>}
      {traceIdText && !invalidTraceId && visibleObservations.length === 0 && <p>No loaded observations match this CAN ID.</p>}
      <div className="table-wrap"><table><caption>Original logical observations · standard Classic CAN · motor-target-v1</caption><thead><tr><th>Raw sequence</th><th>Virtual time</th><th>CAN ID</th><th>Data (hex)</th></tr></thead><tbody>
        {visibleObservations.map(raw => <tr key={raw.sequence} className={selectedRaw === raw.sequence ? "selected-row" : undefined}><td><button className="trace-select" aria-label={`Inspect virtual raw frame ${raw.sequence}`} aria-pressed={selectedRaw === raw.sequence} onClick={() => selectRaw(raw.sequence)}>#{raw.sequence}</button></td><td>{ms(raw.atNs)} ms</td><td>0x{raw.identifier.toString(16).padStart(3, "0")}</td><td><code>{raw.data.map(value => value.toString(16).padStart(2, "0")).join(" ")}</code></td></tr>)}
      </tbody></table></div></section></div>
      <aside className="virtual-frame-inspector" aria-label="Virtual selected frame">
        <header><h3>Inspector</h3><span>Selected frame</span></header>
        {selectedRaw === null ? <p>Select a chart marker or raw frame to inspect it.</p>
          : !selectedObservation ? <p>Selected frame #{selectedRaw} is outside the loaded raw window.</p>
          : <><h4>Selected frame #{selectedRaw}</h4>
            {selectedStatus && <dl>
              <div><dt>Reported position</dt><dd>{selectedStatus.actualTicks} ticks</dd></div>
              <div><dt>Reported target</dt><dd>{selectedStatus.targetTicks} ticks</dd></div>
            </dl>}
            <h4>Original frame</h4><dl>
              <div><dt>Virtual time</dt><dd>{ms(selectedObservation.atNs)} ms</dd></div>
              <div><dt>CAN ID</dt><dd>0x{selectedObservation.identifier.toString(16).padStart(3, "0")} · standard</dd></div>
              <div><dt>Source</dt><dd>Virtual run #{report.token}</dd></div>
            </dl><code>{selectedObservation.data.map(value => value.toString(16).padStart(2, "0")).join(" ")}</code>
            <p>Virtual observations and model status, not physical position or live health.</p></>}
      </aside></div>
    </>}
    </section><section aria-label="Virtual recording analysis" hidden={area !== "analysis" || !showAnalysisRecordings}>
      <VirtualWorkspaceRecordings ownerInstance={report?.instanceId} recording={report?.recording} job={trackedJob} blocked={!!blocked} uncertain={uncertain} onJob={trackJob} revealRequest={readerReveal}
        onRequestBusy={value => { readerPending.current = value; setReaderSubmitting(value); if (value) generation.current++; }} />
    </section>
  </section>;
}

type Selection = { revision: string; digest: string | null; channelPath: string | null };
type Decode = { kind: "noMatch" | "rejected" | "decoded"; messageName?: string; reason?: string; samples?: { name: string; rawValue: string; enumLabel: string | null; physicalValue: { numerator: string; denominator: string; display: string; unit: string | null } | null }[] };
type Projection = { instanceId: string; token: string; revision: string; selectionRevision: string; digest: string; channelPath: string; virtualTimeNs: string; omittedObservations: string; rows: { sequence: string; atNs: string; decode: Decode }[] };

export function VirtualArxml({ report, blocked, selectedRaw, onSelect }: { report: Snapshot; blocked: boolean; selectedRaw: string | null; onSelect(value: string): void }) {
  const [selection, setSelection] = useState<Selection | null>(null);
  const [projection, setProjection] = useState<Projection | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [refreshRevision, setRefreshRevision] = useState(0);
  const epoch = useRef(0);
  const pending = useRef(false);
  const identity = `${report.instanceId}:${report.token}:${report.revision}`;
  useEffect(() => {
    const current = ++epoch.current;
    setSelection(null); setProjection(null);
    if (blocked) return;
    void (async () => {
      try {
        const next = await invoke<Selection>("get_virtual_arxml_selection", {});
        if (current !== epoch.current) return;
        setSelection(next); setError(null);
        if (!next.digest) return;
        const trace = await invoke<Projection>("project_virtual_arxml", {});
        if (current !== epoch.current) return;
        if (trace.instanceId !== report.instanceId || trace.token !== report.token || trace.revision !== report.revision || trace.selectionRevision !== next.revision || trace.digest !== next.digest) {
          setError("ARXML source changed; refresh ARXML to inspect it."); return;
        }
        setProjection(trace); setError(null);
      } catch (reason) { if (current === epoch.current) setError(String(reason)); }
    })();
    return () => { epoch.current++; };
  }, [identity, blocked, refreshRevision]);

  // The attached AI client may change the shared selection without changing
  // the run revision. Invalidate the displayed projection on the next poll.
  useEffect(() => {
    if (blocked || !selection || busy) return;
    let active = true;
    const expected = selection.revision;
    const timer = window.setInterval(() => {
      void invoke<Selection>("get_virtual_arxml_selection", {}).then(next => {
        if (!active || pending.current) return;
        if (next.revision !== expected || next.digest !== selection.digest) {
          epoch.current++; setProjection(null); setSelection(next);
          setError("ARXML selection changed; refresh ARXML to inspect it.");
        }
      }).catch(reason => { if (active) { setProjection(null); setError(String(reason)); } });
    }, 1000);
    return () => { active = false; window.clearInterval(timer); };
  }, [blocked, busy, selection]);

  async function change(kind: "example" | "file" | "clear", file?: File) {
    if (blocked || busy || pending.current || !selection) return;
    pending.current = true; setBusy(true); setError(null); setProjection(null);
    const current = ++epoch.current;
    try {
      let source: string | null = null;
      if (kind === "file") {
        if (!file) return;
        if (file.size > 32768) throw new Error("ARXML source exceeds 32768 bytes");
        // Keep a UTF-8 BOM so both matrix and trace digest the selected file identically.
        source = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(await file.arrayBuffer());
      }
      if (current !== epoch.current) return;
      const args = { token: report.token, revision: report.revision, selectionRevision: selection.revision };
      const next = await invoke<Selection>(kind === "clear" ? "clear_virtual_arxml" : "install_virtual_arxml", kind === "clear" ? args : { ...args, source });
      if (current !== epoch.current) return;
      setSelection(next);
      if (next.digest) {
        const trace = await invoke<Projection>("project_virtual_arxml", {});
        if (current !== epoch.current) return;
        if (trace.instanceId === report.instanceId && trace.token === report.token && trace.revision === report.revision && trace.selectionRevision === next.revision && trace.digest === next.digest) setProjection(trace);
        else setError("ARXML source changed; refresh ARXML to inspect it.");
      }
    } catch (reason) { if (current === epoch.current) { setSelection(null); setError(`${String(reason)}. Refresh ARXML before another selection; no action was retried.`); } }
    finally { pending.current = false; setBusy(false); }
  }
  return <section aria-label="ARXML virtual trace"><h3>ARXML interpretation</h3>
    <p>Passive definition on the fixed virtual motor bus; the channel is a definition selection, not an observed bus identity. Raw trace remains authoritative.</p>
    <button disabled={blocked || busy} onClick={() => { epoch.current++; setRefreshRevision(value => value + 1); }}>Refresh ARXML</button>{" "}
    <button disabled={blocked || busy || !selection} onClick={() => void change("example")}>Select bundled ARXML example</button>{" "}
    <label>Choose local .arxml <input type="file" accept=".arxml" disabled={blocked || busy || !selection} onChange={event => { const file = event.currentTarget.files?.[0]; event.currentTarget.value = ""; if (file) void change("file", file); }} /></label>{" "}
    <button disabled={blocked || busy || !selection?.digest} onClick={() => void change("clear")}>Clear ARXML</button>
    {blocked && <p>ARXML unavailable while a virtual operation or storage job is active.</p>}
    {error && <p role="alert">{error}</p>}
    {selection?.digest && <p>Definition {selection.digest} · channel {selection.channelPath} · selection revision {selection.revision}</p>}
    {projection && <><p>Snapshot of virtual run #{projection.token}, revision {projection.revision}, ARXML selection {projection.selectionRevision}. Another client can change the selection between checks.</p>
      <p>{projection.omittedObservations} earlier observations omitted from the retained window; this is not CAN loss. Raw values are unsigned. Labels come from the selected ARXML definition. Converted values are exact interpretations of that definition, not physical measurements or validated ranges.</p>
      <table><caption>Interpreted values linked to original virtual frames</caption><thead><tr><th>Raw frame</th><th>Message</th><th>Interpretation</th></tr></thead><tbody>
        {projection.rows.filter(row => row.decode.kind !== "noMatch").map(row => <tr key={row.sequence}><td><button aria-pressed={selectedRaw === row.sequence} onClick={() => onSelect(row.sequence)}>#{row.sequence}</button></td><td>{row.decode.messageName}</td><td>{row.decode.kind === "rejected" ? `Rejected: ${row.decode.reason}` : row.decode.samples?.map(sample => `${sample.name}: ${sample.rawValue}${sample.enumLabel != null ? ` (${sample.enumLabel})` : ""}${sample.physicalValue != null ? ` → ${sample.physicalValue.display}${sample.physicalValue.unit != null ? ` ${sample.physicalValue.unit}` : ""}` : ""}`).join(", ")}</td></tr>)}
      </tbody></table></>}
  </section>;
}
