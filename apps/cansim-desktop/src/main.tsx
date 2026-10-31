import { invoke, browserPreview } from "./desktopBridge";
import { EngineeringChart } from "./EngineeringChart";
import type { ChartSeries } from "./chartModel";
import { PhysicalMotorChart } from "./PhysicalMotorChart";
import { FiniteRecordingControls } from "./FiniteRecordingControls";
import type { PhysicalBenchSample } from "./physicalChartModel";
import { useEffect, useMemo, useRef, useState } from "react";
import { GuardedV2Monitor } from "./GuardedV2Monitor";
import { createRoot } from "react-dom/client";
import { WorkbenchShell } from "./WorkbenchShell";
import { VirtualMotorWorkspace } from "./VirtualMotorWorkspace";
import { DetachedVirtualGraphics } from "./DetachedVirtualGraphics";
import { HardwareWorkspace } from "./HardwareWorkspace";
import { CanHardwareSetup } from "./CanHardwareSetup";
import { LatestMessages } from "./LatestMessages";
import { PhysicalLatestMessages } from "./PhysicalLatestMessages";
import type { PhysicalLatestMessageSnapshot } from "./PhysicalLatestMessages";
import type { LatestMessageSnapshot } from "./LatestMessages";
import type { Appearance, Workspace } from "./WorkbenchShell";
import "./styles.css";

type Mode = "virtual-recordings" | "motor" | "recording" | "finite";
type MotorPreset = "forward" | "forward-stop-reverse";
type TraceForm = "ClassicData" | "ClassicRemote" | "FdData";
interface SignalSample { definitionRevision: string; messageName: string; signalName: string; rawValue: string; enumLabel: string | null; unit: string; warnings: string[]; }
type DefinitionDecode = { kind: "noMatchingMessage" } | { kind: "structuralRejection"; messageName: string; reason: string } | { kind: "decoded"; messageName: string; samples: SignalSample[] };
interface TraceRow { sequence: string; atNanos: string; identifier: string; identifierFormat: string; form: TraceForm; payload: number[]; hasPayload: boolean; fixtureDecoded: string; fixturePositionTicks: number | null; definitionDecode: DefinitionDecode; capturePoint: string; provenance: string; causedByTx: string | null; }
interface SignalCatalogEntry { definitionRevision: string; messageName: string; signalName: string; unit: string; }
interface TracePage { rows: TraceRow[]; hasMore: boolean; definitionRevision: string; signalCatalog: SignalCatalogEntry[]; }
interface MotorReport { sessionId: string; preset: MotorPreset; durationNanos: string; finalState: { positionTicks: number; moving: boolean; direction: string; }; tracePage: TracePage; latestMessages: LatestMessageSnapshot; }
interface RecordingFrame { identifier: string; identifierFormat: string; form: string; payload: number[]; hasPayload: boolean; }
interface RecordingFact { sequence: string; atNanos: string; factType: string; detail: string; health: boolean; frame: RecordingFrame | null; }
type RecordingDisposition = { kind: "finalized"; finalSequence: string; factCount: string } | { kind: "uncleanVerifiedPrefix"; verifiedThrough: string | null; factCount: string };
interface RecordingPage { recordingId: string; disposition: RecordingDisposition; facts: RecordingFact[]; hasMore: boolean; }
interface RecordingReport { inspectionId: string; page: RecordingPage; }
interface PhysicalBenchFrame { identifier: string; identifierFormat: string; form: string; payload: number[]; hasPayload: boolean; }
interface PhysicalBenchFact { appendSequence: string; deviceTimeUs: string | null; kind: string; detail: string; frame: PhysicalBenchFrame | null; }
interface PhysicalBenchReport { sourceLabel: string; adapter: string; channel: string; nominalBitrate: number; finalized: boolean; sourceHistoryExhausted: boolean; facts: PhysicalBenchFact[]; samples: PhysicalBenchSample[]; }
interface LiveGatewayReport { sourceLabel: string; adapter: string; channel: string; historyExhausted: boolean; facts: PhysicalBenchFact[]; samples: PhysicalBenchSample[]; latestMessages: PhysicalLatestMessageSnapshot; }
type H2ControlState = { kind: "disarmed" } | { kind: "armPending"; requestId: string } | { kind: "armed"; expiresAtUs: string } | { kind: "movePending"; requestId: string; targetTicks: number } | { kind: "awaitingControllerResult"; txId: string } | { kind: "commandSettled" } | { kind: "disarmPending"; requestId: string };
interface H2AuditFact { appendSequence: string; deviceTimeUs: string; kind: string; detail: string; physicalHistorySequence: string | null; }
interface H2Diagnostic { capability: { nominalBitrate: number; supportsClassicCan: boolean; supportsCanFd: boolean } | null; currentStatus: { rawHistorySequence: string; actualPositionTicks: number; targetPositionTicks: number } | null; ecuEffect: string; detail: string; concerns: string[]; }
interface LiveH2GatewayReport extends LiveGatewayReport { controlState: H2ControlState; diagnostic: H2Diagnostic; audit: H2AuditFact[]; }

function milliseconds(nanos: string): number { return Number(BigInt(nanos) / 1_000_000n); }
function time(nanos: string): string { return `${milliseconds(nanos).toFixed(3)} ms`; }
function payload(values: number[]): string { return `[${values.map((value) => value.toString(16).padStart(2, "0")).join(" ")}]`; }
function signalKey(signal: SignalCatalogEntry): string { return `${signal.definitionRevision}:${signal.messageName}:${signal.signalName}`; }
function decodeText(value: DefinitionDecode): string { if (value.kind === "noMatchingMessage") return "No included DBC message matches."; if (value.kind === "structuralRejection") return `${value.messageName}: ${value.reason}`; return `${value.messageName}: ${value.samples.map((sample) => `${sample.signalName}=${sample.rawValue}${sample.enumLabel ? ` (${sample.enumLabel})` : ""}`).join(", ")}`; }

function PhysicalMotorBench() {
  const [report, setReport] = useState<PhysicalBenchReport | null>(null); const [error, setError] = useState<string | null>(null); const [selected, setSelected] = useState<string | null>(null);
  useEffect(() => { let active = true; invoke<PhysicalBenchReport>("open_development_physical_motor_bench").then((value) => { if (!active) return; setReport(value); setSelected(value.samples[0]?.rawSequence ?? value.facts[0]?.appendSequence ?? null); }).catch((reason: unknown) => active && setError(String(reason))); return () => { active = false; }; }, []);
  if (error) return <p className="error">Fake Motor Bench fixture failed: {error}</p>;
  if (!report) return <p className="subtitle">Opening the host-generated fake physical snapshot…</p>;
  const maximum = Math.max(1, ...report.samples.flatMap((sample) => [sample.actualPositionTicks, sample.targetPositionTicks]));
  const start = Number(report.samples[0]?.deviceTimeUs ?? 0); const end = Number(report.samples.at(-1)?.deviceTimeUs ?? start + 1); const duration = Math.max(1, end - start);
  const x = (sample: PhysicalBenchSample) => 42 + ((Number(sample.deviceTimeUs) - start) * 536) / duration;
  const y = (value: number) => 160 - (value * 124) / maximum;
  const segments = [...new Set(report.samples.map((sample) => sample.segment))];
  return <><p className="subtitle"><strong className="warning">{report.sourceLabel}</strong> This is a read-only, host-generated snapshot for UI development; it neither discovers nor controls an ESP32.</p><section className="grid"><article className="card"><h2>Selected adapter profile</h2><strong>adapter {report.adapter} · channel {report.channel}</strong><p>{report.nominalBitrate.toLocaleString()} bit/s · Classic CAN only · no live port</p></article><article className="card"><h2>Snapshot state</h2><strong>{report.finalized ? "Finalized private snapshot" : "Unclean verified prefix"}</strong><p>{report.sourceHistoryExhausted ? "Source retention was exhausted before this snapshot." : "No retained-history refusal in this fixed fixture."}</p><p className="signal-source">Finalized does not prove complete electrical-bus capture.</p></article><article className="card"><h2>Controls</h2><strong className="warning">Receive-only mock</strong><p>Arm, Apply, Stop, serial selection, and raw send remain unavailable until H1.4.</p></article></section><section className="card" data-view-pane="chart"><h2>Target versus actual position</h2><svg viewBox="0 0 620 190"><line x1="42" y1="20" x2="42" y2="160" /><line x1="42" y1="160" x2="578" y2="160" />{segments.map((segment) => { const samples = report.samples.filter((sample) => sample.segment === segment); return <g key={segment}><polyline className="target-line" points={samples.map((sample) => `${x(sample)},${y(sample.targetPositionTicks)}`).join(" ")} /><polyline points={samples.map((sample) => `${x(sample)},${y(sample.actualPositionTicks)}`).join(" ")} />{samples.map((sample) => <circle key={sample.rawSequence} cx={x(sample)} cy={y(sample.actualPositionTicks)} r="4" className={selected === sample.rawSequence ? "selected-sample" : "active"} onClick={() => setSelected(sample.rawSequence)} />)}</g>; })}</svg><p className="subtitle">Cyan = actual; amber = target. Lines deliberately break after loss/discontinuity. Select a point to link its immutable raw fact.</p></section><section className="card" data-view-pane="trace"><h2>Physical-history trace</h2><div className="table-wrap"><table><thead><tr><th>Append</th><th>Device time</th><th>Typed fact</th><th>Evidence</th><th>Raw frame</th></tr></thead><tbody>{report.facts.map((fact) => <tr key={fact.appendSequence} className={selected === fact.appendSequence ? "selected-row" : fact.kind.includes("loss") ? "health-row" : ""} onClick={() => setSelected(fact.appendSequence)}><td>#{fact.appendSequence}</td><td>{fact.deviceTimeUs ? `${fact.deviceTimeUs} µs` : "host-only"}</td><td>{fact.kind}</td><td>{fact.detail}</td><td>{fact.frame ? <code>{fact.frame.identifier} · {payload(fact.frame.payload)}</code> : "—"}</td></tr>)}</tbody></table></div></section></>;
}

function LiveEsp32Gateway() {
  const [port, setPort] = useState(""); const [adapter, setAdapter] = useState("1"); const [channel, setChannel] = useState("0");
  const [report, setReport] = useState<LiveGatewayReport | null>(null); const [error, setError] = useState<string | null>(null);
  const [active, setActive] = useState(false); const [selected, setSelected] = useState<string | null>(null);
  const [connected, setConnected] = useState(false); const [connecting, setConnecting] = useState(false);
  const generation = useRef(0); const connectPending = useRef(false);
  useEffect(() => () => { generation.current++; void invoke("stop_live_h1_gateway_receive"); }, []);
  useEffect(() => {
    if (!active) return;
    const epoch = generation.current; let polling = false; let cancelled = false;
    const timer = window.setInterval(() => {
      if (polling || cancelled) return;
      polling = true;
      invoke<LiveGatewayReport>("poll_live_h1_gateway_receive").then(value => {
        if (!cancelled && generation.current === epoch) setReport(value);
      }).catch((reason: unknown) => {
        if (!cancelled && generation.current === epoch) { setError(String(reason)); setActive(false); }
      }).finally(() => { polling = false; });
    }, 300);
    return () => { cancelled = true; window.clearInterval(timer); };
  }, [active]);
  const connect = () => {
    if (connectPending.current || connected) return;
    connectPending.current = true; setConnecting(true);
    const epoch = ++generation.current;
    setError(null); setReport(null); setSelected(null);
    invoke<LiveGatewayReport>("start_live_h1_gateway_receive", { port, adapter, channel }).then(value => {
      if (generation.current === epoch) { setReport(value); setConnected(true); setActive(true); }
    }).catch((reason: unknown) => {
      if (generation.current === epoch) setError(String(reason));
    }).finally(() => {
      if (generation.current === epoch) { connectPending.current = false; setConnecting(false); }
    });
  };
  const stop = () => {
    const epoch = ++generation.current;
    setActive(false);
    // A failed poll is not connection release. Keep Disconnect available until
    // the native owner acknowledges closure; stale poll replies cannot revive it.
    invoke("stop_live_h1_gateway_receive").then(() => {
      if (generation.current === epoch) { setConnected(false); setReport(null); setSelected(null); setError(null); }
    }).catch((reason: unknown) => { if (generation.current === epoch) setError(String(reason)); });
  };
  return <section className="card"><h2>Live ESP32 gateway · receive-only</h2><p className="subtitle">Enter a port yourself; Cansim does not discover ports. Connect sends only the binary capability handshake. No CAN transmit, control permission, or recording control is available here.</p><section className="filters"><label>Serial port<input value={port} placeholder="/dev/cu.usbserial-0001" onChange={(event) => setPort(event.target.value)} disabled={connected || connecting} /></label><label>Adapter<input value={adapter} inputMode="numeric" onChange={(event) => setAdapter(event.target.value)} disabled={connected || connecting} /></label><label>Channel<input value={channel} inputMode="numeric" onChange={(event) => setChannel(event.target.value)} disabled={connected || connecting} /></label><button onClick={connect} disabled={connected || connecting || !port}>{connecting ? "Connecting…" : connected ? "Connection open" : "Connect receive-only"}</button>{connected && <button onClick={stop}>Disconnect</button>}</section>{error && <p className="error">Live gateway: {error}</p>}{!report && !error && <p className="subtitle">The current fake Motor Bench above remains the UI-development fixture. Use this panel only after flashing the H1 receive-only gateway image.</p>}{report && <><p><strong className="warning">{report.sourceLabel}</strong></p><section className="grid"><article className="card"><h2>Selected source</h2><strong>adapter {report.adapter} · channel {report.channel}</strong><p>Explicitly selected by the operator · 115,200 bit/s USB protocol</p></article><article className="card"><h2>Capture state</h2><strong>{active ? "Receiving" : "Stopped"}</strong><p>{report.facts.length} facts in the current UI page</p><p>{report.historyExhausted ? "Retention exhausted: the session refused later facts." : "No retained-history refusal reported."}</p></article><article className="card"><h2>Safety boundary</h2><strong className="warning">Observe only</strong><p>Transmission, controller configuration, and automated port discovery are unavailable.</p></article></section>{report.samples.length > 0 && <><section className="card"><h2>Latest decoded motor status</h2><strong>{report.samples.at(-1)?.actualPositionTicks} / {report.samples.at(-1)?.targetPositionTicks} ticks</strong><p>Derived only from an exact observed `motor-target-v1` status frame.</p></section><section className="card" data-view-pane="chart"><h2>Live target versus actual position</h2><PhysicalMotorChart samples={report.samples} sourceLabel={`${report.sourceLabel} · adapter ${report.adapter} / channel ${report.channel}`} selectedSequence={selected} onSelect={setSelected} interrupted={!active || error !== null} exhausted={report.historyExhausted}/></section></>}<PhysicalLatestMessages snapshot={report.latestMessages} selectedSequence={selected} loadedSequences={new Set(report.facts.map(fact => fact.appendSequence))} onSelect={setSelected} interrupted={!active || error !== null} exhausted={report.historyExhausted}/><section className="card" data-view-pane="trace"><h2>Live physical trace</h2><div className="table-wrap"><table><thead><tr><th>Append</th><th>Device time</th><th>Typed fact</th><th>Evidence</th><th>Raw frame</th></tr></thead><tbody>{report.facts.map((fact) => <tr key={fact.appendSequence} data-raw-row={fact.appendSequence} tabIndex={0} aria-current={selected === fact.appendSequence ? "true" : undefined} onClick={() => setSelected(fact.appendSequence)} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); setSelected(fact.appendSequence); } }} className={selected === fact.appendSequence ? "selected-row" : fact.kind.toLowerCase().includes("loss") ? "health-row" : ""}><td>#{fact.appendSequence}</td><td>{fact.deviceTimeUs ? `${fact.deviceTimeUs} µs` : "host-only"}</td><td>{fact.kind}</td><td>{fact.detail}</td><td>{fact.frame ? <code>{fact.frame.identifier} · {payload(fact.frame.payload)}</code> : "—"}</td></tr>)}</tbody></table></div></section></>}</section>;
}

function h2StateLabel(state: H2ControlState | null): string {
  if (!state) return "Connecting";
  switch (state.kind) {
    case "disarmed": return "Disarmed";
    case "armPending": return `Arming · request #${state.requestId}`;
    case "armed": return `Armed until ${state.expiresAtUs} µs`;
    case "movePending": return `Submitting target ${state.targetTicks}`;
    case "awaitingControllerResult": return `Awaiting controller TX #${state.txId}`;
    case "commandSettled": return "Target result received — disarm required";
    case "disarmPending": return `Disarming · request #${state.requestId}`;
  }
}

function LiveReceiveEvidence({ facts, interrupted, exhausted }: {
  facts: readonly PhysicalBenchFact[]; interrupted: boolean; exhausted: boolean;
}) {
  // Render received evidence without a motor-ID assumption. Null-frame facts
  // (capabilities, controller results and loss) are not CAN observations. This
  // bounded report is historical evidence, not a bus-health/freshness engine.
  const frames = facts.filter(fact => fact.frame !== null);
  const last = frames.at(-1);
  return <section className="card inspector" aria-label="CAN receive evidence">
    <h2>CAN receive evidence</h2>
    <dl>
      <div><dt>Retained CAN frames in this report</dt><dd><output aria-label="Retained CAN frame count">{frames.length}</output></dd></div>
      <div><dt>Last retained frame</dt><dd>{last ? <>
        <code>{last.frame!.identifier} · {last.frame!.identifierFormat} · {last.frame!.form}</code>
        <p>Last retained frame #{last.appendSequence} · {last.deviceTimeUs === null ? "device time unavailable" : `${last.deviceTimeUs} µs device time`}</p>
      </> : "No CAN frames retained"}</dd></div>
    </dl>
    {!last && <p>Opening serial or receiving capabilities does not prove CAN traffic. Keep both boards powered and check the ECU firmware, CANH-to-CANH, CANL-to-CANL, common ground and matching bitrate.</p>}
    {interrupted && <p className="warning">Observation interrupted — retained frames are historical evidence, not recovered live tracking.</p>}
    {exhausted && <p className="warning">Receive intake refused later facts — this report cannot show further traffic.</p>}
    <p className="signal-source">Counts cover this bounded retained report, not complete bus capture. Device time is not host wall time; no last-received age or live freshness is inferred.</p>
  </section>;
}

function H2Evidence({ report, pollingFailed, selected, onSelect }: { report: LiveH2GatewayReport; pollingFailed: boolean; selected: string | null; onSelect: (sequence: string) => void }) {
  const diagnostic = report.diagnostic;
  const retained = report.samples.at(-1);
  const current = pollingFailed ? null : diagnostic.currentStatus;
  const status = current ?? retained;
  return <>
    <LiveReceiveEvidence facts={report.facts} interrupted={pollingFailed} exhausted={report.historyExhausted}/>
    <section className="grid">
      <article className="card">
        <h2>Last observed motor status</h2>
        <strong>{status ? `${status.actualPositionTicks} / ${status.targetPositionTicks} ticks` : "Unavailable — no status retained"}</strong>
        <p>{current ? "Latest retained observation in an uninterrupted segment." : retained ? "Historical only — current status unavailable after interrupted observation." : "Wait for an exact motor status observation."}</p>
        <p className="signal-source">Actual / target from periodic status; no current-motion or causal command acknowledgement claim.</p>
      </article>
      <article className="card">
        <h2>Reported gateway capability</h2>
        <strong>{diagnostic.capability ? `${diagnostic.capability.nominalBitrate.toLocaleString()} bit/s` : "Unavailable — waiting for report"}</strong>
        {diagnostic.capability && <p>Classic CAN: {diagnostic.capability.supportsClassicCan ? "supported" : "unsupported"} · CAN FD: {diagnostic.capability.supportsCanFd ? "supported" : "unsupported"}</p>}
        {!diagnostic.capability && <p>Check that the selected port belongs to the gateway running the H2 image, not the ECU or earlier ping firmware. Close any serial monitor using that port. Do not bypass the control-permission guard while waiting.</p>}
      </article>
      <article className="card">
        <h2>Controller and ECU evidence</h2>
        <strong>{diagnostic.ecuEffect}</strong>
        <p>{diagnostic.detail}</p>
        <p className="signal-source">A later periodic status is retained evidence, not proof that this command caused it.</p>
      </article>
    </section>
    <section className="card">
      <h2>Retained diagnostic concerns</h2>
      {pollingFailed && <p className="warning">Observation interrupted. Arm, Apply, and target editing are blocked for this session. Request Disarm and wait for gateway confirmation, then Disconnect and connect a fresh session. Successful polling alone does not restore authority or status continuity.</p>}
      {diagnostic.concerns.length ? <ul>{diagnostic.concerns.map((concern, index) => <li key={index}>{concern}</li>)}</ul> : <p>No loss, protocol fault, disconnect, or unknown terminal concern retained.</p>}
      <p className={report.historyExhausted ? "warning" : ""}>{report.historyExhausted ? "Retention exhausted: later physical facts were refused; current status is unavailable." : "Bounded in-memory evidence; no retained-history refusal reported."}</p>
      <p className="signal-source">This session is not a durable live recording.</p>
    </section>
    {report.samples.length > 0 && <section className="card" data-view-pane="chart">
      <h2>Retained target versus actual position</h2>
      <PhysicalMotorChart samples={report.samples}
        sourceLabel={`${report.sourceLabel} · adapter ${report.adapter} / channel ${report.channel}`}
        selectedSequence={selected} onSelect={onSelect} interrupted={pollingFailed} exhausted={report.historyExhausted}/>
    </section>}
  </>;
}

function LiveH2Gateway() {
  const [port, setPort] = useState(""); const [adapter, setAdapter] = useState("1"); const [channel, setChannel] = useState("0"); const [target, setTarget] = useState("725"); const [report, setReport] = useState<LiveH2GatewayReport | null>(null); const [error, setError] = useState<string | null>(null); const [active, setActive] = useState(false); const [pollingFailed, setPollingFailed] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  useEffect(() => { if (!active) return; let polling = false; const timer = window.setInterval(() => { if (polling) return; polling = true; invoke<LiveH2GatewayReport>("poll_live_h2_gateway").then((value) => { setReport(value); setError(null); }).catch((reason: unknown) => { setError(String(reason)); setPollingFailed(true); }).finally(() => { polling = false; }); }, 250); return () => window.clearInterval(timer); }, [active]);
  const state = report?.controlState ?? null; const targetValue = Number(target); const validTarget = Number.isInteger(targetValue) && targetValue >= 0 && targetValue <= 1000;
  const connect = () => { setError(null); invoke<LiveH2GatewayReport>("start_live_h2_gateway", { port, adapter, channel }).then((value) => { setReport(value); setSelected(null); setActive(true); setPollingFailed(false); }).catch((reason: unknown) => setError(String(reason))); };
  const arm = () => { setError(null); invoke<LiveH2GatewayReport>("arm_live_h2_gateway").then(setReport).catch((reason: unknown) => setError(String(reason))); };
  const apply = () => { if (!validTarget) { setError("Target must be a whole number from 0 to 1000."); return; } setError(null); invoke<LiveH2GatewayReport>("apply_live_h2_target", { targetTicks: targetValue }).then(setReport).catch((reason: unknown) => setError(String(reason))); };
  const disarm = () => { setError(null); invoke<LiveH2GatewayReport>("disarm_live_h2_gateway").then(setReport).catch((reason: unknown) => setError(String(reason))); };
  const disconnect = () => { invoke("stop_live_h2_gateway").then(() => { setActive(false); setReport(null); setSelected(null); setError(null); }).catch((reason: unknown) => setError(String(reason))); };
  const hasFixtureCapabilities = report?.facts.some((fact) => fact.kind === "Gateway capabilities") ?? false; const canArm = active && !pollingFailed && hasFixtureCapabilities && state?.kind === "disarmed"; const canApply = active && !pollingFailed && state?.kind === "armed" && validTarget; const canDisarm = active && (state?.kind === "armed" || state?.kind === "commandSettled"); const canDisconnect = active && state?.kind === "disarmed";
  return <section className="card h2-panel"><h2>Live ESP32 H2 gateway · guarded motor target</h2><p className="subtitle">This is the transmit tracer bullet. Select a port explicitly, then the gateway must report capability before Arm grants a short-lived permission. The only command is one integer target for the fixed motor fixture — no raw CAN editor, cyclic send, or automatic retry.</p><section className="filters"><label>Serial port<input value={port} placeholder="/dev/cu.usbserial-0001" onChange={(event) => setPort(event.target.value)} disabled={active} /></label><label>Adapter<input value={adapter} inputMode="numeric" onChange={(event) => setAdapter(event.target.value)} disabled={active} /></label><label>Channel<input value={channel} inputMode="numeric" onChange={(event) => setChannel(event.target.value)} disabled={active} /></label><button onClick={connect} disabled={active || !port}>{active ? "Serial open" : "Connect guarded H2"}</button></section>{error && <p className="error">Guarded H2 gateway: {error}</p>}{!report && !error && <p className="subtitle">Requires the separately built H2 gateway image. Do not use this panel until the H2 profile and isolated-bench preflight are complete.</p>}{report && <><section className="grid"><article className="card"><h2>Selected source</h2><strong>adapter {report.adapter} · channel {report.channel}</strong><p>Classic CAN · 500,000 bit/s fixture profile · explicitly selected port</p></article><article className="card"><h2>Control permission</h2><strong className={state?.kind === "armed" ? "warning" : ""}>{h2StateLabel(state)}</strong><p>{hasFixtureCapabilities ? "Exact H2 capability report retained." : "Waiting for an exact H2 capability report before arming."}</p><p>{report.historyExhausted ? "Retention exhausted: later physical facts were refused." : "No retained-history refusal reported."}</p></article></section><H2Evidence report={report} pollingFailed={pollingFailed} selected={selected} onSelect={setSelected} /><section className="card"><h2>Command lifecycle</h2><p className="signal-source">Disconnect is intentionally unavailable until the gateway has confirmed Disarm. A device-side fault or lost connection is not silently treated as safe.</p><p className="signal-source">Arm permits one target within the displayed expiry. Disarm revokes that permission; it does not stop the motor, undo a sent command, stop receiving, or disconnect.</p><section className="filters"><label>Fixture target (0–1000)<input value={target} inputMode="numeric" onChange={(event) => setTarget(event.target.value)} disabled={!active || pollingFailed || state?.kind !== "armed"} /></label><button onClick={arm} disabled={!canArm}>Arm</button><button onClick={apply} disabled={!canApply}>Apply target</button><button onClick={disarm} disabled={!canDisarm}>Disarm</button><button onClick={disconnect} disabled={!canDisconnect}>Disconnect</button></section></section><section className="card"><h2>Guarded command audit</h2><div className="table-wrap"><table><thead><tr><th>Audit</th><th>Gateway time</th><th>Lifecycle fact</th><th>Evidence</th><th>Raw link</th></tr></thead><tbody>{report.audit.length === 0 ? <tr><td colSpan={5}>No authority or controller outcome yet.</td></tr> : report.audit.map((fact) => <tr key={fact.appendSequence}><td>#{fact.appendSequence}</td><td>{fact.deviceTimeUs} µs</td><td>{fact.kind}</td><td>{fact.detail}</td><td>{fact.physicalHistorySequence ? `physical #${fact.physicalHistorySequence}` : "—"}</td></tr>)}</tbody></table></div></section><section className="card" data-view-pane="trace"><h2>Live physical trace</h2><div className="table-wrap"><table><thead><tr><th>Append</th><th>Device time</th><th>Typed fact</th><th>Evidence</th><th>Raw frame</th></tr></thead><tbody>{report.facts.map((fact) => <tr key={fact.appendSequence} data-raw-row={fact.appendSequence} tabIndex={0} aria-current={selected === fact.appendSequence ? "true" : undefined} onClick={() => setSelected(fact.appendSequence)} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); setSelected(fact.appendSequence); } }} className={selected === fact.appendSequence ? "selected-row" : fact.kind.toLowerCase().includes("loss") ? "health-row" : ""}><td>#{fact.appendSequence}</td><td>{fact.deviceTimeUs ? `${fact.deviceTimeUs} µs` : "host-only"}</td><td>{fact.kind}</td><td>{fact.detail}</td><td>{fact.frame ? <code>{fact.frame.identifier} · {payload(fact.frame.payload)}</code> : "—"}</td></tr>)}</tbody></table></div></section></>}</section>;
}

export function App() {
  const [workspace, setWorkspace] = useState<Workspace>(browserPreview ? "analysis" : "bench");
  const [virtualToolbarTarget, setVirtualToolbarTarget] = useState<HTMLDivElement | null>(null);
  const [appearance, setAppearance] = useState<Appearance>("dark");
  const [physicalToolsVisited, setPhysicalToolsVisited] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [chartsVisible, setChartsVisible] = useState(true);
  const [tracesVisible, setTracesVisible] = useState(true);
  const [mode, setMode] = useState<Mode>(browserPreview ? "motor" : "virtual-recordings");
  const [preset, setPreset] = useState<MotorPreset>("forward"); const [run, setRun] = useState(0);
  const [motor, setMotor] = useState<MotorReport | null>(null); const [rows, setRows] = useState<TraceRow[]>([]); const [catalog, setCatalog] = useState<SignalCatalogEntry[]>([]); const [selectedTrace, setSelectedTrace] = useState<string | null>(null); const [hasMore, setHasMore] = useState(false); const [motorError, setMotorError] = useState<string | null>(null);
  const [recording, setRecording] = useState<RecordingReport | null>(null); const [recordingFacts, setRecordingFacts] = useState<RecordingFact[]>([]); const [selectedFact, setSelectedFact] = useState<string | null>(null); const [recordingError, setRecordingError] = useState<string | null>(null); const [recordingLoading, setRecordingLoading] = useState(false);
  const motorSession = useRef<string | null>(null); const recordingInspection = useRef<string | null>(null);
  const motorPageRequest = useRef<string | null>(null);

  useEffect(() => { let active = true; motorSession.current = null; motorPageRequest.current = null; setHasMore(false); setMotorError(null); setMotor(null); setRows([]); setCatalog([]); setSelectedTrace(null); invoke<MotorReport>("run_motor_preset", { preset }).then((report) => { if (!active) return; motorSession.current = report.sessionId; setMotor(report); setRows(report.tracePage.rows); setCatalog(report.tracePage.signalCatalog); setSelectedTrace(report.tracePage.rows[0]?.sequence ?? null); setHasMore(report.tracePage.hasMore); }).catch((reason: unknown) => active && setMotorError(String(reason))); return () => { active = false; motorSession.current = null; }; }, [preset, run]);

  const selectedRow = rows.find((row) => row.sequence === selectedTrace) ?? null;
  // The monitor can reference an immutable observation whose trace page is not
  // loaded. Show that exact raw snapshot, never fall back to another frame or
  // fetch a page as a side effect of inspecting it.
  const selectedLatest = motor?.latestMessages.rows.find(row => row.latestSequence === selectedTrace) ?? null;
  const selectedRaw = selectedRow ? { sequence: selectedRow.sequence, atNanos: selectedRow.atNanos,
    identifier: selectedRow.identifier, identifierFormat: selectedRow.identifierFormat, form: selectedRow.form,
    payload: selectedRow.payload, hasPayload: selectedRow.hasPayload }
    : selectedLatest ? { sequence: selectedLatest.latestSequence, atNanos: selectedLatest.observedAtNanos,
      identifier: selectedLatest.identifier, identifierFormat: selectedLatest.identifierFormat, form: selectedLatest.form,
      payload: selectedLatest.payload, hasPayload: selectedLatest.hasPayload } : null;
  const chartSeries = useMemo<ChartSeries[]>(() => {
    const segment = motor?.sessionId ?? "unloaded";
    const at = (row: TraceRow) => Number(BigInt(row.atNanos)) / 1_000_000;
    const positions = rows.filter(row => row.fixturePositionTicks != null).map(row => ({
      timeMs: at(row), value: row.fixturePositionTicks!, rawSequence: row.sequence, segment,
    }));
    return [{
      id: "fixture-position", label: "Position · fixture", unit: "ticks", colour: "var(--wb-signal-actual)",
      group: "Fixture decoder",
      minimum: 0, maximum: Math.max(1, ...positions.map(sample => sample.value)),
      interpolation: "step" as const, samples: positions,
    }, ...catalog.map((entry, index) => {
      const samples = rows.flatMap(row => row.definitionDecode.kind === "decoded"
        ? row.definitionDecode.samples.filter(sample => signalKey(sample) === signalKey(entry))
          .map(sample => ({ timeMs: at(row), value: Number(sample.rawValue), rawSequence: row.sequence, segment })) : []);
      const finite = samples.filter(sample => Number.isFinite(sample.value));
      return {
        id: signalKey(entry), label: entry.signalName, unit: entry.unit, group: entry.messageName,
        colour: ["var(--wb-signal-target)", "var(--chart-direction)", "var(--chart-speed)"][index % 3],
        minimum: Math.min(0, ...finite.map(sample => sample.value)), maximum: Math.max(1, ...finite.map(sample => sample.value)),
        interpolation: "step" as const, samples, defaultVisible: entry.signalName === "SpeedPercent",
      };
    })];
  }, [rows, catalog, motor?.sessionId]);
  const healthCount = recordingFacts.filter((fact) => fact.health).length;
  const selectedRecordingFact = recordingFacts.find((fact) => fact.sequence === selectedFact) ?? null;

  const loadMotor = () => {
    const sessionId = motorSession.current;
    if (!sessionId || !hasMore || motorPageRequest.current === sessionId) return;
    motorPageRequest.current = sessionId;
    // A previous session's late page (or failure) must not join a new source's
    // table/chart. One outstanding page also prevents double-click duplicates.
    invoke<TracePage>("load_next_trace_page", { sessionId }).then((page) => {
      if (motorSession.current !== sessionId) return;
      setRows(current => [...current, ...page.rows]); setHasMore(page.hasMore);
    }).catch((reason: unknown) => { if (motorSession.current === sessionId) setMotorError(String(reason)); })
      .finally(() => { if (motorPageRequest.current === sessionId) motorPageRequest.current = null; });
  };
  const invalidateRecordingPresentation = (reason: unknown) => { recordingInspection.current = null; setRecording(null); setRecordingFacts([]); setSelectedFact(null); setRecordingError(String(reason)); };
  const openFixture = () => { setRecordingLoading(true); recordingInspection.current = null; setRecordingError(null); setRecording(null); setRecordingFacts([]); setSelectedFact(null); invoke<RecordingReport>("open_development_recording_fixture").then((report) => { recordingInspection.current = report.inspectionId; setRecording(report); setRecordingFacts(report.page.facts); setSelectedFact(report.page.facts[0]?.sequence ?? null); }).catch(invalidateRecordingPresentation).finally(() => setRecordingLoading(false)); };
  const loadRecording = () => { if (!recordingInspection.current || !recording?.page.hasMore || recordingLoading) return; setRecordingLoading(true); invoke<RecordingPage>("load_next_recording_fact_page", { inspectionId: recordingInspection.current }).then((page) => { setRecording((current) => current ? { ...current, page } : current); setRecordingFacts((current) => [...current, ...page.facts]); }).catch(invalidateRecordingPresentation).finally(() => setRecordingLoading(false)); };

  const navigate = (next: Workspace) => {
    // Visiting a workspace is not a connection or authority operation. Keep
    // visited physical tools mounted: H1 cleanup otherwise closes serial.
    if (next === "operate") setPhysicalToolsVisited(true);
    setSettingsOpen(false);
    setWorkspace(next);
  };
  const toolbar = workspace === "analysis"
    ? <><label>Analysis source<select aria-label="Analysis source" value={mode} onChange={event => {
      if ((event.target.value === "virtual-recordings" && !browserPreview) || event.target.value === "motor" || event.target.value === "recording" || event.target.value === "finite") setMode(event.target.value);
    }}><option value="virtual-recordings" disabled={browserPreview}>Saved virtual recordings</option><option value="motor">Virtual motor · completed fixture</option><option value="recording" disabled={browserPreview}>Recording inspector · development fixture</option><option value="finite" disabled={browserPreview}>Finite recording · fake gateway test</option></select></label><span className="wb-toolbar-note">{browserPreview ? "Browser preview · historical Rust snapshots · no hardware" : mode === "virtual-recordings" ? "Original virtual recordings · no replay or physical adapter" : mode === "finite" ? "Manual finite fake-source capture · no physical adapter" : "Completed historical analysis · no physical adapter"}</span></>
    : <span className="wb-toolbar-note">{workspace === "hardware" ? "Device inventory / CAN channel bindings" : workspace === "bench" ? "Buses / ECUs / simulation models" : "Measurement connection and guarded example controls"}</span>;

  return <WorkbenchShell workspace={workspace} onWorkspaceChange={navigate}
    appearance={appearance} onAppearanceChange={setAppearance}
    settingsOpen={settingsOpen} onToggleSettings={() => setSettingsOpen(value => !value)}
    chartsVisible={chartsVisible} tracesVisible={tracesVisible}
    onChartsVisibleChange={setChartsVisible} onTracesVisibleChange={setTracesVisible}
    onRestorePanes={() => { setChartsVisible(true); setTracesVisible(true); }}
    physicalToolsVisited={physicalToolsVisited} toolbar={toolbar} virtualToolbarRef={setVirtualToolbarTarget}>
    <section data-workspace="hardware" hidden={workspace !== "hardware"}><HardwareWorkspace /><CanHardwareSetup /></section>
    {/* One owner survives every workspace switch; its setup and operation
        presentations are hidden independently inside the component. */}
    <VirtualMotorWorkspace toolbarTarget={virtualToolbarTarget} area={workspace} active={workspace === "operate" && !settingsOpen} showAnalysisRecordings={mode === "virtual-recordings"} onOpenOperate={() => navigate("operate")}
      onOpenRecordings={() => { setMode("virtual-recordings"); navigate("analysis"); }} />
    <section data-workspace="analysis" hidden={workspace !== "analysis" || mode === "virtual-recordings"}>
    <h1>{mode === "motor" ? "Independent virtual example" : mode === "finite" ? "Finite recording demo" : "Recording inspector"}</h1>
    {/* Keep recording presentation mounted; hiding a workspace is not Stop. */}
    <div hidden={mode !== "finite"}><FiniteRecordingControls /></div>
    {mode === "motor" && <>
      <p className="subtitle">{browserPreview ? "Completed Rust snapshots · read-only browser mode · no hardware" : "Completed motor-v1 example · independent of saved virtual recordings · included DBC v0 · no hardware selected"}</p>
      <section className="toolbar">
        <button className={preset === "forward" ? "selected" : ""} onClick={() => { setPreset("forward"); setRun(value => value + 1); }}>{browserPreview ? "View forward" : "Run forward"}</button>
        <button className={preset === "forward-stop-reverse" ? "selected" : ""} onClick={() => { setPreset("forward-stop-reverse"); setRun(value => value + 1); }}>{browserPreview ? "View forward / stop / reverse" : "Run forward / stop / reverse"}</button>
      </section>
      {motorError && <p className="error">Virtual tracer failed: {motorError}</p>}
      {motor && <>
        <div className="analysis-session-strip"><span>Controller → virtual CAN → Motor ECU</span><span>Command 0x100 · FD status 0x101</span><span>{rows.length} loaded frames {hasMore ? "· partial view" : "· all fixture frames loaded"}</span></div>
        <div className="virtual-workbench" aria-label="Virtual workbench panes"><div className="virtual-workbench-observations">
        <section className="card" data-view-pane="chart"><h2>Signal chart</h2>
          <EngineeringChart series={chartSeries} selectedSequence={selectedTrace} onSelect={setSelectedTrace}
            sourceLabel={`Completed virtual session · position: fixture decoder · command: DBC ${motor.tracePage.definitionRevision}`}/>
        </section>
        <LatestMessages snapshot={motor.latestMessages} selectedSequence={selectedTrace} loadedSequences={new Set(rows.map(row => row.sequence))} onSelect={setSelectedTrace}/>
        <section className="card" data-view-pane="trace"><h2>Trace · raw observed frames</h2>
          <div className="table-wrap"><table><thead><tr><th>Sequence</th><th>Time</th><th>ID</th><th>Payload</th><th>Included DBC outcome</th></tr></thead>
            <tbody>{rows.map(row => <tr key={row.sequence} className={selectedRow?.sequence === row.sequence ? "selected-row" : ""} onClick={() => setSelectedTrace(row.sequence)}>
              <td><button className="trace-select" aria-label={`Inspect raw frame ${row.sequence}`} onClick={() => setSelectedTrace(row.sequence)}>#{row.sequence}</button></td><td>{time(row.atNanos)}</td><td><code>{row.identifier}</code></td><td><code>{row.hasPayload ? payload(row.payload) : "—"}</code></td><td>{decodeText(row.definitionDecode)}</td>
            </tr>)}</tbody></table></div>
          {hasMore && <button className="load-more" onClick={loadMotor}>Load next virtual trace page</button>}
        </section>
        </div><aside className="virtual-workbench-details">
          <section className="card" aria-label="Virtual example summary"><h2>Motor example · virtual</h2>
            <p className="signal-source">Final simulated state, not the selected chart point</p>
            <div className="virtual-position">{motor.finalState.positionTicks} <small>ticks</small></div>
            <p className="signal-source">Virtual only · Classic commands / FD status</p>
            <details className="example-context"><summary>About this example</summary><p>Completed motor-v1 fixture, not the ESP motor-target-v1 profile or physical shaft feedback. Presets run through the existing Rust application; target/servo controls require the separate guarded-v2 native binding.</p></details>
          </section>
          <section className="card inspector" aria-label="Selected frame" data-selected-sequence={selectedRaw?.sequence ?? selectedTrace ?? ""}><h2>Selected frame {selectedRaw ? `#${selectedRaw.sequence}` : ""}</h2>
            <p className="signal-source">Select a chart marker, message reference or raw row.</p>
            {selectedRaw ? <><dl><div><dt>Source</dt><dd>Virtual session {motor.sessionId}</dd></div>
              <div><dt>Virtual time</dt><dd>{time(selectedRaw.atNanos)}</dd></div>
              <div><dt>CAN identity</dt><dd>{selectedRaw.identifier} · {selectedRaw.identifierFormat} · {selectedRaw.form}</dd></div>
              <div><dt>Raw payload</dt><dd><code>{selectedRaw.hasPayload ? payload(selectedRaw.payload) : "Payloadless frame"}</code></dd></div>
              {selectedRow?.fixturePositionTicks != null && <div><dt>Fixture-decoded position</dt><dd>{selectedRow.fixturePositionTicks} ticks</dd></div>}
            </dl>{selectedRow ? <p>{decodeText(selectedRow.definitionDecode)}</p>
              : <p className="signal-source">Trace page not loaded. Exact raw snapshot from latest-message monitor; no page fetched and no decoding inferred.</p>}</>
              : <p>No loaded raw observation for this selection.</p>}
          </section>
        </aside></div>
      </>}
    </>}
    {mode === "recording" && <><p className="subtitle">Private v1, virtual historical evidence, read-only. This development hook opens one fixed pre-created fixture; it has no file picker, replay, decoder, or physical-bus action.</p><section className="toolbar"><button onClick={openFixture} disabled={recordingLoading}>{recordingLoading ? "Opening fixture…" : "Open development recording fixture"}</button></section>{recordingError && <p className="error">Recording inspector: {recordingError}</p>}{!recording && !recordingError && <p className="subtitle">Prepare the fixed fixture with the documented recording-v1 CLI demo, then open it here.</p>}{recording && <><section className="grid"><article className="card"><h2>Artifact status</h2>{recording.page.disposition.kind === "finalized" ? <><strong>Finalized private snapshot</strong><p>Final sequence #{recording.page.disposition.finalSequence} · {recording.page.disposition.factCount} facts</p><p className="signal-source">Writer finalization/integrity status only; not a physical-capture completeness claim.</p></> : <><strong className="warning">Unclean verified prefix</strong><p>Verified through {recording.page.disposition.verifiedThrough ? `#${recording.page.disposition.verifiedThrough}` : "no facts"} · {recording.page.disposition.factCount} facts</p><p className="warning">No missing-tail facts or synthetic gap are inferred.</p></>}</article><article className="card"><h2>Recording identity</h2><strong>#{recording.page.recordingId}</strong><p>Virtual logical capture · private v1 · read-only</p><p>{recordingFacts.length} loaded historical facts · {healthCount} health rows on loaded pages</p></article><article className="card"><h2>Non-claims</h2><p>No replay, simulation re-run, DBC/ARXML decode, file write/repair, hardware capture, or transmission.</p></article></section><section className="card"><h2>Historical fact table</h2><p className="subtitle">Facts remain in persisted journal order. Health rows are ordinary evidence, not a hidden status channel.</p><div className="table-wrap"><table><thead><tr><th>Sequence</th><th>Virtual time</th><th>Typed fact</th><th>Evidence</th><th>Frame</th></tr></thead><tbody>{recordingFacts.map((fact) => <tr key={fact.sequence} className={selectedRecordingFact?.sequence === fact.sequence ? "selected-row" : fact.health ? "health-row" : ""} onClick={() => setSelectedFact(fact.sequence)}><td>#{fact.sequence}</td><td>{time(fact.atNanos)}</td><td>{fact.factType}</td><td>{fact.detail}</td><td>{fact.frame ? <code>{fact.frame.identifier} · {fact.frame.form} · {fact.frame.hasPayload ? payload(fact.frame.payload) : "payloadless"}</code> : "—"}</td></tr>)}</tbody></table></div>{recording.page.hasMore && <button className="load-more" onClick={loadRecording} disabled={recordingLoading}>{recordingLoading ? "Loading historical page…" : "Load next historical page"}</button>}</section>{selectedRecordingFact && <section className="card inspector"><h2>Selected historical fact #{selectedRecordingFact.sequence}</h2><dl><div><dt>Type</dt><dd>{selectedRecordingFact.factType}</dd></div><div><dt>Virtual timestamp</dt><dd>{time(selectedRecordingFact.atNanos)}</dd></div><div><dt>Typed evidence</dt><dd>{selectedRecordingFact.detail}</dd></div>{selectedRecordingFact.frame && <><div><dt>CAN identity</dt><dd><code>{selectedRecordingFact.frame.identifier}</code> · {selectedRecordingFact.frame.identifierFormat}</dd></div><div><dt>Raw payload</dt><dd><code>{selectedRecordingFact.frame.hasPayload ? payload(selectedRecordingFact.frame.payload) : "payloadless frame"}</code></dd></div></>}</dl></section>}</>}</>}
    </section>
    <section data-workspace="operate" hidden={workspace !== "operate"}>
      {browserPreview ? <p className="subtitle">Hardware operation is unavailable in browser preview. Use the native desktop app for explicit connection and guarded controls.</p> : physicalToolsVisited && <><GuardedV2Monitor/><details><summary>Legacy v1 development tools — incompatible with the guarded-v2 gateway</summary><PhysicalMotorBench/><LiveEsp32Gateway/><LiveH2Gateway/></details></>}
    </section>
  </WorkbenchShell>;
}
createRoot(document.getElementById("root")!).render(window.location.search === "?view=virtual-graphics" ? <DetachedVirtualGraphics />
  : window.location.search === "" || window.location.search === "?preview=1" ? <App /> : <main>Unsupported view.</main>);
