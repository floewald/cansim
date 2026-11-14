import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';

const cases = [
  ['missing','Telemetry stops'], ['at_deadline','Valid message at deadline'],
  ['wrong_bus','Wrong bus'], ['extended_id','Extended identifier'],
  ['wrong_form','Wrong frame type'], ['wrong_length','Wrong length'],
  ['evidence_gap','Evidence gap'],
] as const;
type Report = {case:string; model:string; verdict:string; implementation:{digest:string}; definition_digest:string};
type Comparison = {rows:{row_index:number; comparison:string; baseline:Report; candidate:Report}[]};
const names:Record<string,string> = {regression:'Regression',improvement:'Improvement',unchanged_pass:'Unchanged pass',unchanged_fail:'Unchanged fail',inconclusive:'Inconclusive'};

export function TicketComparison() {
  const [baseline,setBaseline]=useState('faulty'),[candidate,setCandidate]=useState('corrected');
  const [selected,setSelected]=useState<string[]>(cases.map(([id])=>id));
  const [result,setResult]=useState<Comparison|null>(null),[error,setError]=useState<string|null>(null),[busy,setBusy]=useState(false);
  const pending=useRef(false),mounted=useRef(false);
  useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;};},[]);
  function clear(){setResult(null);setError(null);}
  async function compare(){
    if(pending.current||selected.length===0)return;
    pending.current=true;setBusy(true);clear();
    try{
      const report=await invoke<Comparison>('compare_local_ticket',{baseline,candidate,cases:selected});
      if(mounted.current)setResult(report);
    }catch(reason){if(mounted.current)setError(String(reason));}
    finally{pending.current=false;if(mounted.current)setBusy(false);}
  }
  return <section aria-label="Ticket batch comparison">
    <h3>Compare receiver models</h3>
    <p>Run each selected case once for each built-in model. These are virtual behavior profiles in this build, not different software builds. Inconclusive results remain unknown.</p>
    <label>Baseline <select aria-label="Comparison baseline" value={baseline} disabled={busy} onChange={e=>{setBaseline(e.target.value);clear();}}><option value="faulty">Faulty · 400 ms</option><option value="corrected">Corrected · 300 ms</option></select></label>
    <label>Candidate <select aria-label="Comparison candidate" value={candidate} disabled={busy} onChange={e=>{setCandidate(e.target.value);clear();}}><option value="faulty">Faulty · 400 ms</option><option value="corrected">Corrected · 300 ms</option></select></label>
    <fieldset disabled={busy}><legend>Cases to compare</legend>{cases.map(([id,label])=><label key={id} style={{display:'block'}}><input type="checkbox" checked={selected.includes(id)} onChange={e=>{const checked=e.target.checked;setSelected(old=>checked?[...old.filter(v=>v!==id),id]:old.filter(v=>v!==id));clear();}}/>{label}</label>)}</fieldset>
    <button disabled={busy||selected.length===0} onClick={()=>void compare()}>Compare selected cases</button>
    {busy&&<p role="status">Comparing selected cases…</p>}
    {error&&<p role="alert">Comparison failed: {error}</p>}
    {result&&<div aria-label="Ticket comparison result">
      <p role="status">{result.rows.filter(r=>r.comparison==='improvement').length} improvement · {result.rows.filter(r=>r.comparison==='regression').length} regression · {result.rows.filter(r=>r.comparison==='inconclusive').length} inconclusive · {result.rows.filter(r=>r.comparison.startsWith('unchanged')).length} unchanged</p>
      <table><thead><tr><th>Case</th><th>Baseline</th><th>Candidate</th><th>Comparison</th></tr></thead><tbody>{result.rows.map(row=><tr key={row.row_index}><td>{cases.find(([id])=>id===row.baseline.case)?.[1]??row.baseline.case}</td><td>{row.baseline.model}: {row.baseline.verdict}</td><td>{row.candidate.model}: {row.candidate.verdict}</td><td>{names[row.comparison]??row.comparison}</td></tr>)}</tbody></table>
      <p>Each case and side has an independent virtual clock and raw frame references. Reports remain in memory; this does not establish a hardware fix.</p>
      {result.rows.map(row=><details key={row.row_index}><summary>Original reports · {row.baseline.case}</summary>
        <p>Definition: <code>{row.baseline.definition_digest}</code> · Source profile: <code>{row.baseline.implementation.digest}</code></p>
        <p>References are scoped to row {row.row_index}, baseline or candidate, then raw sequence.</p>
        <pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(row,null,2)}</pre>
      </details>)}
    </div>}
  </section>;
}
