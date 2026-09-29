import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";

type MotorPreset = "forward" | "forward-stop-reverse";
type TraceForm = "ClassicData" | "ClassicRemote" | "FdData";

interface TraceRow { sequence: string; atNanos: string; identifier: string; identifierFormat: string; form: TraceForm; payload: number[]; hasPayload: boolean; decoded: string; capturePoint: string; provenance: string; causedByTx: string | null; }
interface TracePage { rows: TraceRow[]; hasMore: boolean; }
interface MotorReport { sessionId: string; preset: MotorPreset; description: string; durationNanos: string; finalState: { positionTicks: number; moving: boolean; direction: string; atMinEndStop: boolean; atMaxEndStop: boolean; }; tracePage: TracePage; }

function milliseconds(nanos: string): number { return Number(BigInt(nanos) / 1_000_000n); }
function formatMilliseconds(nanos: string): string { return `${milliseconds(nanos).toFixed(3)} ms`; }
function formatPayload(payload: number[]): string { return `[${payload.map((value) => value.toString(16).padStart(2, "0")).join(" ")}]`; }

function App() {
  const [preset, setPreset] = useState<MotorPreset>("forward");
  const [runRequest, setRunRequest] = useState(0);
  const [report, setReport] = useState<MotorReport | null>(null);
  const [traceRows, setTraceRows] = useState<TraceRow[]>([]);
  const [hasMoreTraceRows, setHasMoreTraceRows] = useState(false);
  const [selectedSequence, setSelectedSequence] = useState<string | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formFilter, setFormFilter] = useState<"all" | "classic" | "fd">("all");
  const [cursorMilliseconds, setCursorMilliseconds] = useState(1_000);
  const sessionIdRef = useRef<string | null>(null);
  const generationRef = useRef(0);

  useEffect(() => {
    const generation = generationRef.current + 1;
    generationRef.current = generation;
    let active = true;
    sessionIdRef.current = null;
    setError(null); setReport(null); setTraceRows([]); setHasMoreTraceRows(false); setSelectedSequence(null);
    invoke<MotorReport>("run_motor_preset", { preset }).then((nextReport) => {
      if (active && generation === generationRef.current) {
        sessionIdRef.current = nextReport.sessionId;
        setReport(nextReport); setTraceRows(nextReport.tracePage.rows); setHasMoreTraceRows(nextReport.tracePage.hasMore);
        setSelectedSequence(nextReport.tracePage.rows[0]?.sequence ?? null);
        setCursorMilliseconds(milliseconds(nextReport.durationNanos));
      }
    }).catch((reason: unknown) => { if (active) setError(String(reason)); });
    return () => { active = false; };
  }, [preset, runRequest]);

  const visibleRows = useMemo(() => traceRows.filter((row) => {
    const matchingForm = formFilter === "all" || (formFilter === "classic" ? row.form !== "FdData" : row.form === "FdData");
    return matchingForm && milliseconds(row.atNanos) <= cursorMilliseconds;
  }), [cursorMilliseconds, formFilter, traceRows]);
  const statusRows = traceRows.filter((row) => row.form === "FdData");
  const visibleStatusRows = statusRows.filter((row) => milliseconds(row.atNanos) <= cursorMilliseconds);
  const selectedRow = traceRows.find((row) => row.sequence === selectedSequence) ?? null;
  const durationMilliseconds = report ? milliseconds(report.durationNanos) : 1;
  const chartPoint = (row: TraceRow) => {
    const position = Number(row.decoded.match(/position=(\d+)/)?.[1] ?? "0");
    return `${42 + (milliseconds(row.atNanos) * 536) / durationMilliseconds},${160 - (position * 124) / 1_000}`;
  };
  const selectObservation = (row: TraceRow) => {
    setSelectedSequence(row.sequence);
    setCursorMilliseconds(milliseconds(row.atNanos));
  };

  const loadMoreTraceRows = () => {
    const sessionId = sessionIdRef.current;
    const generation = generationRef.current;
    if (!sessionId || loadingMore) return;
    setLoadingMore(true); setError(null);
    invoke<TracePage>("load_next_trace_page", { sessionId }).then((page) => {
      if (sessionIdRef.current === sessionId && generationRef.current === generation) {
        setTraceRows((rows) => [...rows, ...page.rows]); setHasMoreTraceRows(page.hasMore);
        setSelectedSequence((current) => current ?? page.rows[0]?.sequence ?? null);
      }
    }).catch((reason: unknown) => {
      if (sessionIdRef.current === sessionId && generationRef.current === generation) setError(String(reason));
    }).finally(() => { if (generationRef.current === generation) setLoadingMore(false); });
  };

  return <main>
    <p className="eyebrow">Virtual only · Tauri tracer probe</p><h1>Cansim motor-v1</h1>
    <p className="subtitle">A native shell over an application-owned deterministic virtual session. No physical adapter is selected or available.</p>
    <section className="toolbar" aria-label="Virtual scenario controls"><button className={preset === "forward" ? "selected" : ""} onClick={() => { setPreset("forward"); setRunRequest((value) => value + 1); }}>Run forward</button><button className={preset === "forward-stop-reverse" ? "selected" : ""} onClick={() => { setPreset("forward-stop-reverse"); setRunRequest((value) => value + 1); }}>Run forward / stop / reverse</button></section>
    {error && <p className="error">Virtual tracer failed: {error}</p>}
    {!report && !error && <p className="subtitle">Running deterministic virtual scenario…</p>}
    {report && <>
      <section className="grid"><article className="card"><h2>Simulation setup</h2><div className="topology"><span>Controller</span><b>→ virtual CAN →</b><span>Motor ECU</span></div><p>Classic command `0x100` · CAN FD status `0x101`</p></article><article className="card signal-browser"><h2>Signal browser</h2><p className="signal-source">Fixture interpretations · not ARXML</p><button className="signal-item selected" type="button">Motor status / Actual position <small>ticks</small></button><button className="signal-item" type="button" disabled>Motor status / Speed <small>%</small></button><button className="signal-item" type="button" disabled>Motor command / Direction <small>enum</small></button></article><article className="card"><h2>Virtual session</h2><strong>{report.finalState.positionTicks} / 1000 ticks</strong><p>{report.finalState.direction} · moving={String(report.finalState.moving)}</p><p>{traceRows.length} raw observations loaded · {formatMilliseconds(report.durationNanos)} virtual</p></article></section>
      <section className="card"><h2>Graphics · Actual position from CAN FD status</h2><svg viewBox="0 0 620 190" role="img" aria-label="Motor position through selected virtual time"><line x1="42" y1="20" x2="42" y2="160" /><line x1="42" y1="160" x2="578" y2="160" /><polyline points={visibleStatusRows.map(chartPoint).join(" ")} />{statusRows.map((row) => <circle key={row.sequence} cx={chartPoint(row).split(",")[0]} cy={chartPoint(row).split(",")[1]} r="4" className={selectedRow?.sequence === row.sequence ? "selected-sample" : milliseconds(row.atNanos) <= cursorMilliseconds ? "active" : "future"} onClick={() => selectObservation(row)} />)}</svg><p className="subtitle">Selecting a chart point or trace row sets the shared virtual-time cursor.</p></section>
      <section className="card"><h2>Trace · raw observed frames</h2><div className="filters"><label>Frame form <select value={formFilter} onChange={(event) => setFormFilter(event.target.value as typeof formFilter)}><option value="all">All</option><option value="classic">Classic CAN</option><option value="fd">CAN FD</option></select></label><label>Virtual time through {cursorMilliseconds.toFixed(3)} ms<input type="range" min="0" max={durationMilliseconds} step="100" value={cursorMilliseconds} onChange={(event) => setCursorMilliseconds(Number(event.target.value))} /></label></div><p className="subtitle">Showing {visibleRows.length} loaded observations. Pages are read-only views of the virtual journal.</p><div className="table-wrap"><table><thead><tr><th>Sequence</th><th>Time</th><th>ID</th><th>Form</th><th>Payload</th><th>Decoded meaning</th></tr></thead><tbody>{visibleRows.map((row) => <tr key={row.sequence} className={selectedRow?.sequence === row.sequence ? "selected-row" : ""} onClick={() => selectObservation(row)}><td>#{row.sequence}</td><td>{formatMilliseconds(row.atNanos)}</td><td><code>{row.identifier}</code></td><td>{row.form}</td><td><code>{row.hasPayload ? formatPayload(row.payload) : "—"}</code></td><td>{row.decoded}</td></tr>)}</tbody></table></div>{hasMoreTraceRows && <button className="load-more" onClick={loadMoreTraceRows} disabled={loadingMore}>{loadingMore ? "Loading virtual page…" : "Load next virtual trace page"}</button>}</section>
      {selectedRow && <section className="card inspector"><h2>Selected raw observation #{selectedRow.sequence}</h2><dl><div><dt>CAN identity</dt><dd><code>{selectedRow.identifier}</code> · {selectedRow.identifierFormat}</dd></div><div><dt>Frame form</dt><dd>{selectedRow.form}</dd></div><div><dt>Virtual timestamp</dt><dd>{formatMilliseconds(selectedRow.atNanos)}</dd></div><div><dt>Capture point</dt><dd>{selectedRow.capturePoint}</dd></div><div><dt>Provenance</dt><dd>{selectedRow.provenance}</dd></div><div><dt>Causing transmission</dt><dd>{selectedRow.causedByTx === null ? "none reported" : `#${selectedRow.causedByTx}`}</dd></div><div><dt>Raw payload</dt><dd><code>{selectedRow.hasPayload ? formatPayload(selectedRow.payload) : "payloadless frame"}</code></dd></div><div><dt>Fixture interpretation</dt><dd>{selectedRow.decoded}</dd></div></dl></section>}
    </>}
    <footer>Probe boundary: generated virtual evidence only. No recording, replay, file access, network access, ESP32 access, or physical transmission.</footer>
  </main>;
}

createRoot(document.getElementById("root")!).render(<App />);
