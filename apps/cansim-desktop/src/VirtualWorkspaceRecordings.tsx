import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { EngineeringChart } from "./EngineeringChart";

export interface VirtualRecording {
  id: string; sessionToken: string; profile: string; state: "recording" | "stopped" | "saved" | "failed" | "discarded";
  completedFactWrites: string; finalizedFactCount: string | null; failure: string | null;
}
// Discard changes the disposition, but it does not make a failed write count
// complete or turn an unfinalized attempt into verified saved facts.
export function recordingWriteCount(recording: VirtualRecording): string {
  return recording.state === "failed" || recording.failure != null
    ? `at least ${recording.completedFactWrites} confirmed fact writes`
    : `${recording.completedFactWrites} completed fact writes`;
}
interface RecordingFact {
  sequence: string; atNanos: string; factType: string; detail: string; health: boolean;
  frame: null | { identifier: string; identifierFormat: string; form: string; payload: number[]; hasPayload: boolean };
}
interface RecordingStatus {
  rawSequence: string; atNs: string; targetTicks: number; actualTicks: number;
  enabled: boolean; moving: boolean; rollingCounter: number;
}
export interface VirtualRecordingPage {
  recordingId: string; profile: "motor-target-v1";
  disposition: { kind: "finalized"; final_sequence: string; fact_count: string }
    | { kind: "uncleanVerifiedPrefix"; verified_through: string | null; fact_count: string };
  facts: RecordingFact[]; statusSamples: RecordingStatus[]; hasMore: boolean; nextSequence: string | null;
}
export interface VirtualWorkspaceJob {
  id: string; kind: string; state: "running" | "succeeded" | "failed"; stage: string;
  completedFactWrites: string; error: string | null; recording: VirtualRecording | null;
  inspectionId: string | null; page: VirtualRecordingPage | null;
  catalog?: {id: string; label: string}[] | null;
}
/** Job IDs are created by the shared application owner, not by the client. */
export function virtualJobOwner(id: string): string | null {
  const marker = id.lastIndexOf(":job:");
  return marker > 0 && /^[1-9]\d*$/.test(id.slice(marker + 5)) ? id.slice(0, marker) : null;
}
const decimal = (value: unknown): value is string => typeof value === "string" && /^[1-9]\d{0,19}$/.test(value) && BigInt(value) <= 0xffffffffffffffffn;
export function checkedPage(page: VirtualRecordingPage): VirtualRecordingPage {
  // The file's canonical writer ID is not its process-owned handle. The exact
  // submitted job + selected owned handle bind this page, not string equality
  // between two deliberately different identity domains.
  if (!page || !decimal(page.recordingId) || page.profile !== "motor-target-v1" || !Array.isArray(page.facts)
    || page.facts.length > 256 || !["finalized", "uncleanVerifiedPrefix"].includes(page.disposition?.kind)
    || typeof page.hasMore !== "boolean" || (page.hasMore ? !decimal(page.nextSequence) : page.nextSequence !== null)) {
    throw new Error("Invalid or foreign virtual recording page");
  }
  for (const fact of page.facts) {
    if (!decimal(fact.sequence) || !/^(0|[1-9]\d*)$/.test(fact.atNanos) || typeof fact.factType !== "string" || typeof fact.detail !== "string"
      || (fact.frame && (!Array.isArray(fact.frame.payload) || fact.frame.payload.length > 64
        || !fact.frame.payload.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255)))) throw new Error("Invalid original virtual recording fact");
  }
  if (!Array.isArray(page.statusSamples) || page.statusSamples.length > page.facts.length || page.statusSamples.some(sample =>
    !decimal(sample.rawSequence) || !/^(0|[1-9]\d*)$/.test(sample.atNs) || BigInt(sample.atNs) > 0xffffffffffffffffn
    || !Number.isInteger(sample.actualTicks) || sample.actualTicks < 0 || sample.actualTicks > 65535
    || !Number.isInteger(sample.targetTicks) || sample.targetTicks < 0 || sample.targetTicks > 65535
    || typeof sample.enabled !== "boolean" || typeof sample.moving !== "boolean"
    || !Number.isInteger(sample.rollingCounter) || sample.rollingCounter < 0 || sample.rollingCounter > 255
    || !page.facts.some(fact => fact.sequence === sample.rawSequence && fact.atNanos === sample.atNs && fact.frame))) {
    throw new Error("Invalid saved recording status projection");
  }
  return page;
}
interface PendingPage { jobId: string; recordingId: string; offset: string; history: string[]; }
interface Props {
  ownerInstance?: string;
  revealRequest?: number;
  recording?: VirtualRecording; job: VirtualWorkspaceJob | null; blocked: boolean; uncertain: boolean;
  onJob(job: VirtualWorkspaceJob): void;
  onRequestBusy(value: boolean): void;
}

/** Historical reader only. It never copies the live display cache or drives time. */
export function VirtualWorkspaceRecordings({ownerInstance, recording, job, blocked, uncertain, onJob, onRequestBusy, revealRequest = 0}: Props) {
  const [attempts, setAttempts] = useState<VirtualRecording[]>([]);
  const [catalog, setCatalog] = useState<{id:string; label:string}[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(recording?.id ?? null);
  const [page, setPage] = useState<VirtualRecordingPage | null>(null);
  const [selectedFact, setSelectedFact] = useState<string | null>(null);
  const [inspectionId, setInspectionId] = useState<string | null>(null);
  const [offset, setOffset] = useState("1");
  const [history, setHistory] = useState<string[]>([]);
  const [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const [uncertainRead, setUncertainRead] = useState(false);
  const mounted = useRef(false), generation = useRef(0), inFlight = useRef(false);
  const pending = useRef<PendingPage | null>(null);
  const pendingDiscovery = useRef<string | null>(null);
  const previousOwner = useRef<string | undefined>(undefined);
  const sourceOwner = useRef<string | undefined>(undefined);
  const currentOwner = useRef(ownerInstance); currentOwner.current = ownerInstance;
  const selection = useRef(selectedId); selection.current = selectedId;
  const readerDetails = useRef<HTMLDetailsElement>(null);
  useEffect(() => { if (revealRequest && readerDetails.current) readerDetails.current.open = true; }, [revealRequest]);
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; generation.current++; pending.current = null; onRequestBusy(false); }; }, []);
  useEffect(() => {
    if (!ownerInstance) return;
    if ((previousOwner.current && previousOwner.current !== ownerInstance) || (sourceOwner.current && sourceOwner.current !== ownerInstance)) {
      // Keep the empty-to-same-owner transition, but never attach a foreign
      // owner's handles, pending replies or historical page to this owner.
      generation.current++; pending.current = null; pendingDiscovery.current = null; inFlight.current = false;
      sourceOwner.current = undefined;
      setAttempts([]); setCatalog([]); setSelectedId(null); setPage(null); setInspectionId(null); setOffset("1"); setHistory([]); setBusy(false); setError(null); setUncertainRead(false); onRequestBusy(false);
    }
    previousOwner.current = ownerInstance;
  }, [ownerInstance]);
  function acceptJobOwner(job: VirtualWorkspaceJob) {
    const source = virtualJobOwner(job.id);
    if (!source || (currentOwner.current && currentOwner.current !== source)) throw new Error("Recording job belongs to a different virtual owner");
    sourceOwner.current = source;
  }
  useEffect(() => {
    if (!job || pendingDiscovery.current !== job.id || job.state === "running") return;
    pendingDiscovery.current = null;
    if (job.state !== "succeeded") { setError(job.error ?? "Virtual recording discovery failed"); return; }
    if (!Array.isArray(job.catalog) || job.catalog.length > 128 || job.catalog.some(item => !item || typeof item.id !== "string" || !item.id || item.id.length > 128 || typeof item.label !== "string" || !item.label || item.label.length > 180) || new Set(job.catalog.map(item => item.id)).size !== job.catalog.length) {
      setError("Invalid virtual recording discovery result"); return;
    }
    setCatalog(job.catalog); setSelectedId(previous => attempts.some(item => item.id === previous) ? previous : job.catalog?.[0]?.id ?? null);
    pending.current = null; setPage(null); setInspectionId(null); setOffset("1"); setHistory([]);
  }, [job]);
  useEffect(() => {
    if (!recording) return;
    setAttempts(previous => [...previous.filter(item => item.id !== recording.id), recording]);
    setSelectedId(previous => previous ?? recording.id);
  }, [recording?.id, recording?.state, recording?.completedFactWrites, recording?.failure]);
  useEffect(() => {
    const expected = pending.current;
    if (!expected || !job || job.id !== expected.jobId || job.state === "running" || selection.current !== expected.recordingId) return;
    pending.current = null;
    try {
      if (job.state !== "succeeded") throw new Error(job.error ?? "Saved recording read failed");
      if (!job.inspectionId || !job.page) throw new Error("Saved recording job completed without an immutable page");
      setPage(checkedPage(job.page)); setSelectedFact(null); setInspectionId(job.inspectionId);
      setOffset(expected.offset); setHistory(expected.history);
    } catch (reason) { setError(String(reason)); }
  }, [job]);
  const selected = attempts.find(item => item.id === selectedId);
  const selectedCatalog = catalog.find(item => item.id === selectedId);
  const mayRead = !browserPreview && !blocked && !busy && !uncertain && !uncertainRead && ((selected && selected.state !== "recording") || !!selectedCatalog);
  async function discover() {
    if (browserPreview || blocked || inFlight.current || uncertainRead || !mounted.current) return;
    inFlight.current = true; setBusy(true); setError(null); onRequestBusy(true);
    const epoch = ++generation.current;
    try {
      const next = await invoke<VirtualWorkspaceJob>("discover_virtual_recordings", {});
      if (!mounted.current || epoch !== generation.current) return;
      acceptJobOwner(next);
      pendingDiscovery.current = next.id; onJob(next);
    } catch (reason) {
      if (mounted.current && epoch === generation.current) { setError(String(reason)); setUncertainRead(true); }
    } finally { if (mounted.current && epoch === generation.current) { inFlight.current = false; setBusy(false); onRequestBusy(false); } }
  }
  async function refresh() {
    if (browserPreview || blocked || inFlight.current || !mounted.current) return;
    inFlight.current = true; setBusy(true); setError(null); onRequestBusy(true);
    const epoch = ++generation.current;
    try {
      const rows = await invoke<VirtualRecording[]>("list_virtual_recordings", {});
      if (!mounted.current || epoch !== generation.current) return;
      if (!Array.isArray(rows) || rows.length > 8 || rows.some(row => !row.id || row.profile !== "motor-target-v1")) throw new Error("Invalid owned virtual recording list");
      const retained = rows.some(row => row.id === selection.current) || catalog.some(item => item.id === selection.current);
      setAttempts(rows); setSelectedId(previous => rows.some(row => row.id === previous) || catalog.some(item => item.id === previous) ? previous : rows.at(-1)?.id ?? null);
      if (!retained) {pending.current = null; setPage(null); setInspectionId(null); setOffset("1"); setHistory([]);}
      // A list refresh does not prove an uncertain Open/read never happened.
      // Require explicit recovery via the job shown above, not a hidden retry.
    } catch (reason) { if (mounted.current && epoch === generation.current) setError(String(reason)); }
    finally { if (mounted.current && epoch === generation.current) { inFlight.current = false; setBusy(false); onRequestBusy(false); } }
  }
  async function load(first: string | null, previous: string[]) {
    if (!mayRead || !selectedId || inFlight.current || !mounted.current || (first !== null && (!inspectionId || !decimal(first)))) return;
    const id = selectedId, epoch = ++generation.current;
    inFlight.current = true; setBusy(true); setError(null); onRequestBusy(true);
    try {
      const next = await invoke<VirtualWorkspaceJob>(first === null ? (selectedCatalog ? "open_virtual_catalog_recording" : "open_virtual_recording") : "read_virtual_recording", first === null
        ? { recordingId: id } : { inspectionId, firstSequence: first, limit: 256 });
      if (!mounted.current || epoch !== generation.current || selection.current !== id) return;
      acceptJobOwner(next);
      pending.current = {jobId:next.id, recordingId:id, offset:first ?? "1", history:previous};
      onJob(next);
    } catch (reason) {
      if (mounted.current && epoch === generation.current) { setError(String(reason)); setUncertainRead(true); }
    } finally { if (mounted.current && epoch === generation.current) { inFlight.current = false; setBusy(false); onRequestBusy(false); } }
  }
  return <details ref={readerDetails} aria-label="Saved virtual recordings">
    <summary>Saved virtual recordings</summary>
    <p>Choose a recording and Open to inspect its original evidence. Find searches the virtual folder for earlier recordings; Open verifies the selected file. This does not replay the run.</p>
    {recording?.state === "saved" && selectedId && selectedId !== recording.id && <p>Run #{recording.sessionToken} was saved; a different recording is selected. Choose the run you want to inspect.</p>}
    <div className="filters">
      <label>Recording<select aria-label="Virtual recording" value={selectedId ?? ""} disabled={busy || blocked} onChange={event => {
        if (inFlight.current || blocked) return;
        generation.current++; pending.current = null;
        setSelectedId(event.target.value || null); setPage(null); setInspectionId(null); setOffset("1"); setHistory([]); setError(null); setUncertainRead(false);
      }}><option value="">Select a recording</option>{attempts.map(item => <option key={item.id} value={item.id} title={item.id}>Run #{item.sessionToken} · {item.state} · {item.state === "saved" && item.finalizedFactCount !== null ? `${item.finalizedFactCount} facts` : recordingWriteCount(item)}</option>)}{catalog.map(item => <option key={item.id} value={item.id}>Found · {item.label} · not yet verified</option>)}</select></label>
      <button onClick={() => load(null, [])} disabled={!mayRead}>Open virtual recording</button>
      <button onClick={discover} disabled={busy || blocked || browserPreview || uncertainRead}>Find saved virtual recordings</button>
      <button onClick={refresh} disabled={busy || blocked || browserPreview}>Refresh virtual recordings</button>
      <button onClick={() => history.length > 0 && load(history.at(-1)!, history.slice(0,-1))} disabled={!mayRead || !inspectionId || history.length === 0}>Previous virtual recording page</button>
      <button onClick={() => page?.nextSequence && load(page.nextSequence, [...history, offset])} disabled={!mayRead || !inspectionId || !page?.hasMore}>Next virtual recording page</button>
    </div>
    {busy && <p role="status">Submitting one read-only recording job…</p>}
    {error && <p className="error" role="alert">Saved inspection only: {error}</p>}
    {uncertainRead && <div className="warning"><p>Read admission reply was lost or rejected. Inspect/recover the current job above; no Open or range request was retried. Engine mutation uncertainty is separate.</p>
      <button disabled={blocked || busy} onClick={() => {setUncertainRead(false);setError(null);}}>Acknowledge recording read uncertainty</button>
    </div>}
    {selected && <details><summary>Recording provenance</summary><p>Owned handle: <code>{selected.id}</code> · virtual run #{selected.sessionToken} · {selected.profile}.</p></details>}
    {selectedCatalog && <p>Discovered candidate · {selectedCatalog.label} · finalization and fact count are verified only when opened.</p>}
    {page && <section aria-label="Historical virtual recording page">
      <h3>{page.disposition.kind === "finalized" ? "Finalized saved evidence" : "Unclean verified prefix"}</h3>
      <p>{page.recordingId} · {page.profile} · {page.disposition.fact_count} verified facts · page from original sequence {offset}. Historical virtual nanoseconds, not wall-clock or hardware time.</p>
      <h3>Saved recording status</h3>
      <p>Only exact observed motor-target-v1 status frames from this page. Model ticks are not measured shaft position; markers do not imply continuity across missing evidence.</p>
      {page.statusSamples.length ? <EngineeringChart key={`${inspectionId}:${offset}`} compactLegend overlaySharedScale
        series={([['actualTicks', 'Reported model position', 'var(--wb-signal-actual)'], ['targetTicks', 'Reported target', 'var(--wb-signal-target)']] as const).map(([field, label, colour]) => ({
          id: field, label, colour, unit: 'ticks', minimum: 0, maximum: 1000, interpolation: 'step' as const,
          // Distinct segments prevent connectors implying continuity between observations.
          samples: page.statusSamples.map(sample => ({timeMs: Number(BigInt(sample.atNs) - BigInt(page.statusSamples[0].atNs)) / 1_000_000, value: sample[field], rawSequence: sample.rawSequence, segment: sample.rawSequence})),
        }))} selectedSequence={selectedFact} onSelect={setSelectedFact} sourceLabel="Saved virtual recording · loaded page only" timeLabel="Time since first page status (ms)"
        legendLabel="Last loaded · time since first status on this page" sampleTimeContext="since first status on this page" />
        : <p>No matching status observations on this page.</p>}
      {selectedFact && <p>Selected original fact #{selectedFact} · virtual {page.facts.find(fact => fact.sequence === selectedFact)?.atNanos} ns</p>}
      <details><summary>Original virtual facts · {page.facts.length} loaded (maximum256)</summary>
        <div className="table-wrap"><table><caption>Original virtual fact page · immutable reader, not live display export</caption>
          <thead><tr><th>Sequence</th><th>Virtual ns</th><th>Fact</th><th>Detail</th><th>Frame</th></tr></thead>
          <tbody>{page.facts.map(fact => <tr key={fact.sequence} className={selectedFact === fact.sequence ? "selected-row" : undefined}><td><button onClick={() => setSelectedFact(fact.sequence)} aria-label={`Select original fact ${fact.sequence}`}>{fact.sequence}</button></td><td>{fact.atNanos}</td><td>{fact.factType}{fact.health ? " · health fact" : ""}</td><td>{fact.detail}</td>
            <td>{fact.frame ? `${fact.frame.identifier} · ${fact.frame.identifierFormat} · ${fact.frame.form} · ${fact.frame.hasPayload ? fact.frame.payload.map(byte => byte.toString(16).padStart(2,"0")).join(" ") : "no payload"}` : "—"}</td></tr>)}</tbody>
        </table></div>
      </details>
      <p>Finalization describes writer completion, not physical capture or measured actuator motion. Only the loaded page is displayed; paging replaces rows.</p>
    </section>}
  </details>;
}
