import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";

type MotorPreset = "forward" | "forward-stop-reverse";
type TraceForm = "ClassicData" | "ClassicRemote" | "FdData";

interface TraceRow {
  sequence: number;
  atNanos: number;
  identifier: string;
  identifierFormat: string;
  form: TraceForm;
  payload: number[];
  hasPayload: boolean;
  decoded: string;
  capturePoint: string;
  provenance: string;
  causedByTx: number | null;
}

interface TracePage {
  rows: TraceRow[];
  hasMore: boolean;
}

interface MotorReport {
  preset: MotorPreset;
  description: string;
  durationNanos: number;
  finalState: {
    positionTicks: number;
    moving: boolean;
    direction: string;
    atMinEndStop: boolean;
    atMaxEndStop: boolean;
  };
  tracePage: TracePage;
}

function formatMilliseconds(nanos: number): string {
  return `${(nanos / 1_000_000).toFixed(3)} ms`;
}

function formatPayload(payload: number[]): string {
  return `[${payload.map((value) => value.toString(16).padStart(2, "0")).join(" ")}]`;
}

function App() {
  const [preset, setPreset] = useState<MotorPreset>("forward");
  const [report, setReport] = useState<MotorReport | null>(null);
  const [traceRows, setTraceRows] = useState<TraceRow[]>([]);
  const [hasMoreTraceRows, setHasMoreTraceRows] = useState(false);
  const [selectedSequence, setSelectedSequence] = useState<number | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formFilter, setFormFilter] = useState<"all" | "classic" | "fd">("all");
  const [cursor, setCursor] = useState(1_000_000_000);

  useEffect(() => {
    let active = true;
    setError(null);
    setReport(null);
    setTraceRows([]);
    setHasMoreTraceRows(false);
    setSelectedSequence(null);
    invoke<MotorReport>("run_motor_preset", { preset })
      .then((nextReport) => {
        if (active) {
          setReport(nextReport);
          setTraceRows(nextReport.tracePage.rows);
          setHasMoreTraceRows(nextReport.tracePage.hasMore);
          setSelectedSequence(nextReport.tracePage.rows[0]?.sequence ?? null);
          setCursor(nextReport.durationNanos);
        }
      })
      .catch((reason: unknown) => {
        if (active) {
          setError(String(reason));
        }
      });
    return () => {
      active = false;
    };
  }, [preset]);

  const visibleRows = useMemo(() => {
    return traceRows.filter((row) => {
      const matchesForm = formFilter === "all" || (formFilter === "classic" ? row.form !== "FdData" : row.form === "FdData");
      return matchesForm && row.atNanos <= cursor;
    });
  }, [cursor, formFilter, traceRows]);

  const statusRows = traceRows.filter((row) => row.form === "FdData");
  const selectedRow = traceRows.find((row) => row.sequence === selectedSequence) ?? null;
  const chartPoint = (row: TraceRow) => {
    const position = Number(row.decoded.match(/position=(\d+)/)?.[1] ?? "0");
    const x = 42 + (row.atNanos * 536) / (report?.durationNanos ?? 1);
    const y = 160 - (position * 124) / 1_000;
    return `${x},${y}`;
  };

  const loadMoreTraceRows = () => {
    setLoadingMore(true);
    setError(null);
    invoke<TracePage>("load_next_trace_page")
      .then((page) => {
        setTraceRows((rows) => [...rows, ...page.rows]);
        setHasMoreTraceRows(page.hasMore);
        setSelectedSequence((current) => current ?? page.rows[0]?.sequence ?? null);
      })
      .catch((reason: unknown) => setError(String(reason)))
      .finally(() => setLoadingMore(false));
  };

  return (
    <main>
      <p className="eyebrow">Virtual only · Tauri tracer probe</p>
      <h1>Cansim motor-v1</h1>
      <p className="subtitle">A native shell over the deterministic Rust application report. No physical adapter is selected or available.</p>

      <section className="toolbar" aria-label="Virtual scenario controls">
        <button className={preset === "forward" ? "selected" : ""} onClick={() => setPreset("forward")}>Run forward</button>
        <button className={preset === "forward-stop-reverse" ? "selected" : ""} onClick={() => setPreset("forward-stop-reverse")}>Run forward / stop / reverse</button>
      </section>

      {error && <p className="error">Virtual preset failed: {error}</p>}
      {!report && !error && <p className="subtitle">Running deterministic virtual scenario…</p>}
      {report && <>
        <section className="grid">
          <article className="card"><h2>Virtual topology</h2><div className="topology"><span>Controller</span><b>→ virtual CAN →</b><span>Motor ECU</span></div><p>Classic command `0x100` · CAN FD status `0x101`</p></article>
          <article className="card"><h2>Latest decoded value</h2><strong>{report.finalState.positionTicks} / 1000 ticks</strong><p>{report.finalState.direction} · moving={String(report.finalState.moving)}</p></article>
          <article className="card"><h2>Scenario</h2><p>{report.description}</p><p>{traceRows.length} raw observations loaded · {formatMilliseconds(report.durationNanos)} virtual</p></article>
        </section>

        <section className="card"><h2>Position from CAN FD status</h2><svg viewBox="0 0 620 190" role="img" aria-label="Motor position over virtual time"><line x1="42" y1="20" x2="42" y2="160" /><line x1="42" y1="160" x2="578" y2="160" /><polyline points={statusRows.map(chartPoint).join(" ")} />{statusRows.map((row) => <circle key={row.atNanos} cx={chartPoint(row).split(",")[0]} cy={chartPoint(row).split(",")[1]} r="4" className={row.atNanos <= cursor ? "active" : "future"} />)}</svg></section>

        <section className="card"><h2>Raw observed trace</h2><div className="filters"><label>Frame form <select value={formFilter} onChange={(event) => setFormFilter(event.target.value as typeof formFilter)}><option value="all">All</option><option value="classic">Classic CAN</option><option value="fd">CAN FD</option></select></label><label>Virtual time through {formatMilliseconds(cursor)}<input type="range" min="0" max={report.durationNanos} step="100000000" value={cursor} onChange={(event) => setCursor(Number(event.target.value))} /></label></div><p className="subtitle" aria-live="polite">Showing {visibleRows.length} loaded observations. Pages are read-only views of the virtual journal.</p><div className="table-wrap"><table><thead><tr><th>Sequence</th><th>Time</th><th>ID</th><th>Form</th><th>Payload</th><th>Decoded meaning</th></tr></thead><tbody>{visibleRows.map((row) => <tr key={row.sequence} className={selectedRow?.sequence === row.sequence ? "selected-row" : ""} onClick={() => setSelectedSequence(row.sequence)}><td>#{row.sequence}</td><td>{formatMilliseconds(row.atNanos)}</td><td><code>{row.identifier}</code></td><td>{row.form}</td><td><code>{row.hasPayload ? formatPayload(row.payload) : "—"}</code></td><td>{row.decoded}</td></tr>)}</tbody></table></div>{hasMoreTraceRows && <button className="load-more" onClick={loadMoreTraceRows} disabled={loadingMore}>{loadingMore ? "Loading virtual page…" : "Load next virtual trace page"}</button>}</section>

        {selectedRow && <section className="card inspector"><h2>Selected raw observation #{selectedRow.sequence}</h2><dl><div><dt>CAN identity</dt><dd><code>{selectedRow.identifier}</code> · {selectedRow.identifierFormat}</dd></div><div><dt>Frame form</dt><dd>{selectedRow.form}</dd></div><div><dt>Virtual timestamp</dt><dd>{formatMilliseconds(selectedRow.atNanos)}</dd></div><div><dt>Capture point</dt><dd>{selectedRow.capturePoint}</dd></div><div><dt>Provenance</dt><dd>{selectedRow.provenance}</dd></div><div><dt>Causing transmission</dt><dd>{selectedRow.causedByTx === null ? "none reported" : `#${selectedRow.causedByTx}`}</dd></div><div><dt>Raw payload</dt><dd><code>{selectedRow.hasPayload ? formatPayload(selectedRow.payload) : "payloadless frame"}</code></dd></div><div><dt>Fixture interpretation</dt><dd>{selectedRow.decoded}</dd></div></dl></section>}
      </>}
      <footer>Probe boundary: generated virtual evidence only. No recording, replay, file access, network access, ESP32 access, or physical transmission.</footer>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<App />);
