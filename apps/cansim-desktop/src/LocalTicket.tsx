import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';
import {TicketComparison} from './TicketComparison';

type Report = {
  ticket_id: string; ownership: string; model: string; case: string; verdict: string;
  implementation: {digest: string}; fault: {layer: string; from_ns: string; through_ns: string; exception_at_ns: string | null};
  evidence_gap: {from_ns: string; through_ns: string; omitted_frames: number; omitted_evaluations: number} | null;
  symptom: string; definition_digest: string; evidence_complete: boolean;
  evaluations: {at_ns: string; healthy: boolean; expected_healthy: boolean; last_value: string | null; last_sequence: string | null}[];
  frames: {sequence: string; at_ns: string; endpoint: string; frame: {identifier: number; identifier_format: string; frame_form: string; data: number[]}; delivered_to_receiver: boolean; accepted_by_receiver: boolean}[];
};
export function LocalTicket({onStatusChange}: {onStatusChange?: (status: string | null) => void}) {
  const [model,setModel] = useState('faulty'), [testCase,setTestCase] = useState('missing');
  const [report,setReport] = useState<Report | null>(null), [error,setError] = useState<string | null>(null), [busy,setBusy] = useState(false);
  const pending = useRef(false), mounted = useRef(false);
  useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;};},[]);
  useEffect(()=>{onStatusChange?.(busy ? 'Ticket: running' : error ? `Ticket: ${error}` : report ? `LOCAL-001: ${report.verdict}` : null);},[busy,error,report,onStatusChange]);
  async function run() {
    if(pending.current)return;
    pending.current=true;setBusy(true);setReport(null);setError(null);
    try {const result=await invoke<Report>('run_local_ticket',{model,case:testCase});if(mounted.current)setReport(result);}
    catch(reason){if(mounted.current)setError(String(reason));}
    finally{pending.current=false;if(mounted.current)setBusy(false);}
  }
  return <section aria-label="Local ticket regression">
    <h3>LOCAL-001 · Detect stale telemetry</h3>
    <p>Run an isolated virtual regression. Status must become stale after 300 ms without a matching message. The deliberately faulty model waits 400 ms. This example uses no hardware and does not change the active workspace.</p>
    <label>Receiver model <select aria-label="Ticket receiver model" value={model} disabled={busy} onChange={e=>{setModel(e.target.value);setReport(null);setError(null);}}>
      <option value="faulty">Faulty · 400 ms</option><option value="corrected">Corrected · 300 ms</option>
    </select></label>
    <label>Test case <select aria-label="Ticket test case" value={testCase} disabled={busy} onChange={e=>{setTestCase(e.target.value);setReport(null);setError(null);}}>
      <option value="missing">Telemetry stops</option><option value="at_deadline">Valid message at deadline</option><option value="wrong_bus">Wrong bus at deadline</option><option value="extended_id">Extended identifier at deadline</option><option value="wrong_form">Wrong frame type at deadline</option><option value="wrong_length">Wrong length at deadline</option><option value="evidence_gap">Evidence gap</option>
    </select></label>
    <button disabled={busy} onClick={()=>void run()}>Run ticket regression</button>
    {busy && <p role="status">Running ticket regression…</p>}
    {error && <p role="alert">Ticket run failed: {error}</p>}
    {report && <div aria-label="Ticket regression result">
      <p role="status"><strong>{report.verdict.toUpperCase()}</strong> · symptom {report.symptom.replaceAll('_',' ')} · {report.model} / {report.case}</p>
      <p>A FAIL is the ticket's behavior assertion failing, not a failed test tool. An evidence gap makes the result inconclusive.</p>
      <p>Definition <code>{report.definition_digest}</code> · {report.evidence_complete ? 'Complete bounded virtual evidence' : 'Incomplete evidence'} · report in memory</p>
      <p>Implementation <code>{report.implementation.digest}</code> · source profile identity, not executable hash</p>
      <p>Fault layer: {report.fault.layer} · suppression from {Number(report.fault.from_ns)/1e6} to {Number(report.fault.through_ns)/1e6} ms{report.fault.exception_at_ns != null ? ` · delivery exception at ${Number(report.fault.exception_at_ns)/1e6} ms` : ''}</p>
      {report.evidence_gap && <p>Evidence gap: {Number(report.evidence_gap.from_ns)/1e6}–{Number(report.evidence_gap.through_ns)/1e6} ms inclusive · {report.evidence_gap.omitted_frames} frames and {report.evidence_gap.omitted_evaluations} evaluations omitted. No silence inference for this interval.</p>}
      <table><thead><tr><th>Virtual time (ms)</th><th>Receiver</th><th>Expected</th><th>Last value</th><th>Raw reference</th></tr></thead><tbody>{report.evaluations.map(e=><tr key={e.at_ns}><td>{Number(e.at_ns)/1e6}</td><td>{e.healthy?'Healthy':'Stale'}</td><td>{e.expected_healthy?'Healthy':'Stale'}</td><td>{e.last_value ?? 'Unavailable'}</td><td>{e.last_sequence == null ? 'None' : `#${e.last_sequence}`}</td></tr>)}</tbody></table>
      <details><summary>Original frames and receiver delivery</summary><table><thead><tr><th>Raw reference</th><th>Time (ms)</th><th>Bus</th><th>Frame</th><th>Bytes</th><th>Receiver delivery</th></tr></thead><tbody>{report.frames.map(f=><tr key={f.sequence}><td>#{f.sequence}</td><td>{Number(f.at_ns)/1e6}</td><td>{f.endpoint}</td><td>{f.frame.identifier_format} 0x{f.frame.identifier.toString(16)} {f.frame.frame_form}</td><td>{f.frame.data.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</td><td>{!f.delivered_to_receiver?'Suppressed':f.accepted_by_receiver?'Accepted':'Ignored identity'}</td></tr>)}</tbody></table></details>
    </div>}
    <TicketComparison/>
  </section>;
}
