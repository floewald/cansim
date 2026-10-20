import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";
import { PhysicalMotorChart } from "./PhysicalMotorChart";
import type { PhysicalBenchSample } from "./physicalChartModel";

interface SavedFrame {
  recordIndex: string; identifier: string; extended: boolean; frameForm: string;
  payload: number[] | null; deviceTimeUs: string;
}
interface SavedRecord { recordIndex: string; hostTimeUs: string; kind: string; frame: SavedFrame | null; }
interface SavedPage {
  attemptId: string; startRecord: string; verifiedRecords: string; nextRecord: string | null;
  recovery: "Finalized" | "Incomplete" | "Damaged"; origin: string; adapter: number; channel: number;
  summary: { state: string; stopConfirmed: boolean; frames: string; firstFault: string | null; omittedRecords: string; omittedBytes: string } | null;
  records: SavedRecord[]; motorSamples: PhysicalBenchSample[];
}
const decimal = (s: unknown): s is string => typeof s === "string" && /^(0|[1-9]\d{0,19})$/.test(s) && BigInt(s) <= 0xffffffffffffffffn;
const text = (s: unknown, max = 256): s is string => typeof s === "string" && s.length <= max;
const integer = (n: unknown, max: number): n is number => typeof n === "number" && Number.isInteger(n) && n >= 0 && n <= max;
function checkedPage(value: SavedPage, id: string, offset: string): SavedPage {
  const invalid = () => { throw new Error("Invalid saved recording page"); };
  if (!value || value.attemptId !== id || value.startRecord !== offset || !decimal(value.verifiedRecords)
    || !["Finalized", "Incomplete", "Damaged"].includes(value.recovery)
    || !["SyntheticCFixture", "LiveEsp32Gateway"].includes(value.origin)
    || !integer(value.adapter, 0xffffffff) || !integer(value.channel, 255)
    || !Array.isArray(value.records) || value.records.length > 128 || !Array.isArray(value.motorSamples)
    || value.motorSamples.length > value.records.length) return invalid();
  const start = BigInt(offset), total = BigInt(value.verifiedRecords);
  const count = start < total ? Number(total - start > 128n ? 128n : total - start) : 0;
  if (value.records.length !== count || value.nextRecord !== (start + BigInt(count) < total ? String(start + BigInt(count)) : null)) return invalid();
  for (const [index, row] of value.records.entries()) {
    if (!row || row.recordIndex !== String(start + BigInt(index)) || !decimal(row.hostTimeUs) || !text(row.kind, 64)) return invalid();
    const f = row.frame;
    if (f !== null && (!f || f.recordIndex !== row.recordIndex || !text(f.identifier, 16) || !/^0x[0-9a-f]+$/.test(f.identifier)
      || typeof f.extended !== "boolean" || !text(f.frameForm, 64) || !decimal(f.deviceTimeUs)
      || (f.payload !== null && (!Array.isArray(f.payload) || f.payload.length > 64 || !f.payload.every(b => integer(b, 255)))))) return invalid();
  }
  for (const sample of value.motorSamples) {
    const row = value.records.find(r => r.recordIndex === sample?.rawSequence);
    if (!row?.frame || !text(sample.segment) || !decimal(sample.deviceTimeUs) || sample.deviceTimeUs !== row.frame.deviceTimeUs
      || !integer(sample.actualPositionTicks, 1000) || !integer(sample.targetPositionTicks, 1000)) return invalid();
  }
  const s = value.summary;
  if (value.recovery === "Finalized" ? !s : s !== null) return invalid();
  if (s && (!text(s.state, 32) || typeof s.stopConfirmed !== "boolean" || !decimal(s.frames) || !decimal(s.omittedRecords)
    || !decimal(s.omittedBytes) || (s.firstFault !== null && !text(s.firstFault, 65536)))) return invalid();
  return value;
}

interface Props { attemptId: string; eligible: boolean; }
export function GuardedSavedRecording({ attemptId, eligible }: Props) {
  const [page, setPage] = useState<SavedPage | null>(null), [selected, setSelected] = useState<string | null>(null);
  const [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const mounted = useRef(true), active = useRef<symbol | null>(null);
  const current = useRef({ attemptId, eligible }); current.current = { attemptId, eligible };
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; active.current = null; }; }, []);
  useEffect(() => {
    // Reset presentation only. Native reads already in progress may complete,
    // but must never publish under a replacement attempt or resumed source.
    active.current = null; setBusy(false); setPage(null); setSelected(null); setError(null);
  }, [attemptId, eligible]);
  const load = async (offset: string) => {
    if (browserPreview || !mounted.current || active.current || !eligible || !decimal(offset)
      || current.current.attemptId !== attemptId || !current.current.eligible) return;
    const request = Symbol(); active.current = request;
    setBusy(true); setPage(null); setSelected(null); setError(null);
    try {
      const value = await invoke<SavedPage>("inspect_guarded_v2_recording", { attemptId, startRecord: offset });
      if (!mounted.current || active.current !== request || current.current.attemptId !== attemptId || !current.current.eligible) return;
      setPage(checkedPage(value, attemptId, offset));
    } catch (reason: unknown) {
      if (mounted.current && active.current === request && current.current.attemptId === attemptId) setError(String(reason));
    } finally {
      if (mounted.current && active.current === request) { active.current = null; setBusy(false); }
    }
  };
  const shown = eligible && page?.attemptId === attemptId ? page : null;
  const row = shown?.records.find(r => r.recordIndex === selected);
  const select = (index: string) => { if (shown?.records.some(r => r.recordIndex === index)) setSelected(index); };
  const previous = shown && BigInt(shown.startRecord) > 0n ? String(BigInt(shown.startRecord) >= 128n ? BigInt(shown.startRecord) - 128n : 0n) : null;
  return <section aria-label="Saved guarded recording">
    <h3>Saved recording inspector</h3>
    <div className="toolbar">
      <button disabled={browserPreview || !eligible || busy} onClick={() => load("0")}>Open saved recording</button>
      <button disabled={browserPreview || busy || previous === null} onClick={() => previous !== null && load(previous)}>Previous saved page</button>
      <button disabled={browserPreview || busy || !shown?.nextRecord} onClick={() => shown?.nextRecord && load(shown.nextRecord)}>Next saved page</button>
    </div>
    {!eligible && <p>Available after Close resources and a finished or closed traffic writer.</p>}
    <p className="signal-source">Read-only · current app’s owned capture.csrs only. Each page replaces the previous 128 original records at most; the reader verifies the complete contiguous prefix.</p>
    {busy && <p role="status">Reading saved recording…</p>}
    {error && <p role="alert" className="error">Saved inspection only: {error}</p>}
    {shown && <>
      <p role="status">Historical · {shown.recovery} file · {shown.verifiedRecords} verified records · page offset {shown.startRecord}</p>
      <p className="signal-source">{shown.origin} · adapter {shown.adapter} / channel {shown.channel} (recorded labels, not discovered ECU identity). File finalization does not prove complete bus capture.</p>
      {shown.summary ? <p>Original source: {shown.summary.state} · Stop: {shown.summary.stopConfirmed ? "confirmed" : "not confirmed"} · frames: {shown.summary.frames} · omitted records/bytes: {shown.summary.omittedRecords}/{shown.summary.omittedBytes} · first fault: {shown.summary.firstFault ?? "none reported"}</p>
        : <p className="warning">Terminal source summary unavailable. Stop, faults and retention: unknown.</p>}
      <PhysicalMotorChart key={`${attemptId}:${shown.startRecord}`} samples={shown.motorSamples} sourceLabel="Historical saved recording · loaded page only"
        selectedSequence={selected} onSelect={select}/>
      <div className="table-wrap"><table><caption>Saved original record page · host and device clocks are separate</caption>
        <thead><tr><th>Record</th><th>Host / µs</th><th>Kind</th><th>CAN identity</th><th>Device / µs</th><th>Payload</th></tr></thead>
        <tbody>{shown.records.map(r => <tr key={r.recordIndex} aria-label={`Saved record ${r.recordIndex}`} tabIndex={0} className={selected === r.recordIndex ? "selected-row" : ""}
          onClick={() => select(r.recordIndex)} onKeyDown={e => {if (e.key === "Enter" || e.key === " ") {e.preventDefault();select(r.recordIndex);}}}>
          <td>{r.recordIndex}</td><td>{r.hostTimeUs}</td><td>{r.kind}</td><td>{r.frame ? `${r.frame.identifier} · ${r.frame.extended ? "Extended" : "Standard"} · ${r.frame.frameForm}` : "—"}</td>
          <td>{r.frame?.deviceTimeUs ?? "—"}</td><td><code>{r.frame?.payload?.map(b => b.toString(16).padStart(2, "0")).join(" ") ?? "—"}</code></td>
        </tr>)}</tbody></table></div>
      <p>{row ? `Selected saved record ${row.recordIndex} · ${row.kind}${row.frame ? ` · ${row.frame.identifier}` : ""}` : "Select a saved row or received chart marker. Selection stays within this page."}</p>
    </>}
  </section>;
}
