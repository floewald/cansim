import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { PhysicalMotorChart } from "./PhysicalMotorChart";
import type { PhysicalBenchSample } from "./physicalChartModel";

interface Receipt {
  attemptId: string; destination: string; sourceLabel: string;
  state: "capturing" | "stopped" | "finalized" | "failed";
  admittedFacts: string; sinkAcknowledgedFacts: string; pendingFacts: number;
  factLimit: number; firstFailure: string | null;
  fixtureEventsWritten: number; fixtureEventsTotal: number; fixtureExhausted: boolean;
}
interface Analysis {
  attemptId: string; sourceLabel: string;
  disposition: "finalized" | "uncleanVerifiedPrefix";
  verifiedFactCount: string; sourceHistoryExhausted: boolean | null;
  facts: { appendSequence: string; deviceTimeUs: string | null; kind: string; detail: string;
    frame: { identifier: string; payload: number[] } | null }[];
  samples: PhysicalBenchSample[];
}
type Action = "start" | "advance" | "stop" | "finalize" | "refresh" | "reopen" | "forget";
const commands: Record<Action, string> = {
  start: "start_fake_motor_recording", advance: "advance_fake_motor_recording",
  stop: "stop_finite_recording", finalize: "finalize_finite_recording",
  refresh: "list_finite_recordings", reopen: "reopen_finite_recording", forget: "forget_finite_recording",
};
const stateLabel = { capturing: "Capturing", stopped: "Stopped — not finalized", finalized: "Finalized", failed: "Failed" };

export function FiniteRecordingControls() {
  const [attempts, setAttempts] = useState<Receipt[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [rawSelection, setRawSelection] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const inFlight = useRef(false);
  const lifetime = useRef(0);
  const mounted = useRef(false);
  useEffect(() => {
    mounted.current = true; lifetime.current++;
    // Window lifetime never owns intake or finalization. Cancel presentation
    // only; a remounted window can explicitly recover app-owned handles.
    setBusy(false); inFlight.current = false;
    return () => { mounted.current = false; lifetime.current++; };
  }, []);
  const selected = attempts.find(a => a.attemptId === selectedId);
  const unfinished = attempts.some(a => a.state === "capturing" || a.state === "stopped");
  function allowed(action: Action): boolean {
    if (browserPreview || inFlight.current) return false;
    if (action === "refresh") return true;
    if (uncertain) return false;
    if (action === "start") return !unfinished && attempts.length < 8;
    if (!selected) return false;
    if (action === "advance") return selected.state === "capturing" && !selected.fixtureExhausted;
    if (action === "stop") return selected.state === "capturing";
    if (action === "finalize") return selected.state === "stopped";
    if (action === "forget") return selected.state === "finalized" || selected.state === "failed";
    return selected.state !== "capturing";
  }
  async function act(action: Action) {
    if (!allowed(action)) return;
    inFlight.current = true; setBusy(true); setError(null);
    const generation = lifetime.current, id = selectedId;
    const current = () => mounted.current && lifetime.current === generation;
    try {
      // Start resolves storage and source in native code. Never send caller
      // paths, ports, events or a completion hint from this window.
      const result = await invoke<Receipt | Receipt[] | Analysis | null>(commands[action],
        action === "start" || action === "refresh" ? undefined : { attemptId: id });
      if (!current()) return;
      if (action === "refresh") {
        const list = result as Receipt[];
        const retained = list.find(a => a.attemptId === id);
        setAttempts(list); setSelectedId(retained?.attemptId ?? list.at(-1)?.attemptId ?? null);
        if (!retained) { setAnalysis(null); setRawSelection(null); }
        setUncertain(false);
      } else if (action === "forget") {
        setAttempts(previous => previous.filter(a => a.attemptId !== id));
        setSelectedId(null); setAnalysis(null); setRawSelection(null);
      } else {
        const item = result as Receipt | Analysis;
        if (action !== "start" && item.attemptId !== id) throw new Error("Native reply belongs to a different recording attempt");
        if (action === "reopen") { setAnalysis(item as Analysis); setRawSelection(null); }
        else {
          const receipt = item as Receipt;
          setAttempts(previous => [...previous.filter(a => a.attemptId !== receipt.attemptId), receipt]);
          setSelectedId(receipt.attemptId);
          if (action === "start") { setAnalysis(null); setRawSelection(null); }
        }
      }
    } catch (reason) {
      if (current()) { setError(String(reason)); setUncertain(true); }
    } finally {
      if (current()) { inFlight.current = false; setBusy(false); }
    }
  }
  if (browserPreview) return <p>Finite recording controls are unavailable in browser preview. Open the native desktop app; there is no simulated success fallback.</p>;
  const button = (action: Action, label: string) => <button className={action === "start" ? "wb-command-primary wb-command-record" : undefined} aria-label={label} disabled={busy || !allowed(action)} onClick={() => act(action)}>{label}</button>;
  return <section aria-label="Finite recording controls">
    <p className="subtitle">Fake gateway test — not live hardware. Four fixed events include a receive-overflow fact. Each Advance persists one event; this is not a timed or live ESP capture.</p>
    <section className="toolbar" aria-label="Recording actions">
      {button("refresh", "Refresh attempts / health")}
      {button("start", "Start fake recording")}
      {button("advance", "Advance one fixture event")}
      {button("stop", "Stop intake")}
      {button("finalize", "Finalize")}
      {button("reopen", "Reopen saved evidence")}
      {button("forget", "Forget handle (keep files)")}
    </section>
    <p className="signal-source">Settings binds the folder at Start. Navigation does not stop intake. Handles last for this app process (maximum eight); Forget removes metadata only, never files.</p>
    {busy && <p role="status">Waiting for native recording result…</p>}
    {error && <p className="error" role="alert">{error}</p>}
    {uncertain && <p className="warning">Health may have changed. Refresh attempts / health before another action; no retry was sent.</p>}
    <label>Recording attempt<select aria-label="Recording attempt" disabled={busy} value={selectedId ?? ""} onChange={event => {
      if (inFlight.current) return;
      setSelectedId(event.target.value || null); setAnalysis(null); setRawSelection(null);
    }}><option value="">Select an owned attempt</option>{attempts.map(a => <option key={a.attemptId} value={a.attemptId}>#{a.attemptId} · {stateLabel[a.state]}</option>)}</select></label>
    {!selected ? <p>No selected receipt. Refresh to recover attempts already owned by this running app, or Start a new fake recording.</p> : <section className="card" aria-label="Recording health">
      <h2>{stateLabel[selected.state]}</h2>
      <p>{selected.sourceLabel} · attempt #{selected.attemptId}</p>
      <dl><div><dt>Bound destination</dt><dd>{selected.destination}</dd></div>
        <div><dt>Admitted</dt><dd>{selected.admittedFacts}</dd></div><div><dt>Acknowledged</dt><dd>{selected.sinkAcknowledgedFacts}</dd></div>
        <div><dt>Pending</dt><dd>{selected.pendingFacts}</dd></div><div><dt>Fact bound</dt><dd>{selected.factLimit}</dd></div>
        <div><dt>Fixture progress</dt><dd>{selected.fixtureEventsWritten} / {selected.fixtureEventsTotal}</dd></div>
        <div><dt>First failure</dt><dd>{selected.firstFailure ?? "None reported"}</dd></div></dl>
      {selected.fixtureExhausted && <p>Fixture exhausted. Stop intake explicitly; exhaustion does not finalize the recording.</p>}
      <p className="signal-source">Finalized means writer integrity/completion, not loss-free capture or proof of motor motion.</p>
    </section>}
    {analysis && <>
      <section className="card"><h2>{analysis.disposition === "finalized" ? "Finalized saved evidence" : "Unclean verified prefix"}</h2>
        <p>Attempt #{analysis.attemptId} · {analysis.verifiedFactCount} verified facts · historical snapshot at last Reopen.</p>
        <p>Source retention completeness: {analysis.sourceHistoryExhausted === null ? "unknown" : analysis.sourceHistoryExhausted ? "exhausted" : "not exhausted"}</p>
      </section>
      <section className="card" data-view-pane="chart"><h2>Historical target / position</h2>
        <PhysicalMotorChart samples={analysis.samples} sourceLabel={`${analysis.sourceLabel} · saved evidence`}
          selectedSequence={rawSelection} onSelect={setRawSelection} interrupted={analysis.disposition !== "finalized"}/>
      </section>
      <section className="card" data-view-pane="trace"><h2>Saved raw facts</h2><div className="table-wrap"><table>
        <thead><tr><th>Append</th><th>Device time</th><th>Fact</th><th>Evidence</th><th>Raw frame</th></tr></thead>
        <tbody>{analysis.facts.map(fact => <tr key={fact.appendSequence} data-raw-row={fact.appendSequence} tabIndex={0}
          aria-current={rawSelection === fact.appendSequence ? "true" : undefined}
          className={rawSelection === fact.appendSequence ? "selected-row" : ""}
          onClick={() => setRawSelection(fact.appendSequence)} onKeyDown={event => {
            if (event.key === "Enter" || event.key === " ") { event.preventDefault(); setRawSelection(fact.appendSequence); }
          }}><td>#{fact.appendSequence}</td><td>{fact.deviceTimeUs === null ? "host-only" : `${fact.deviceTimeUs} µs`}</td>
          <td>{fact.kind}</td><td>{fact.detail}</td><td>{fact.frame ? <code>{fact.frame.identifier} · {fact.frame.payload.map(byte => byte.toString(16).padStart(2, "0")).join(" ")}</code> : "—"}</td></tr>)}</tbody>
      </table></div></section>
    </>}
  </section>;
}
