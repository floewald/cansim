import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';
type Preview = {ticket:{key:string;summary:string;updated:string;source_digest:string;description:unknown;acceptance:unknown;original_response:string};draft:{text:string;request_body:unknown}|null};
export function JiraTicket(){
  const [site,setSite]=useState('fixture'),[key,setKey]=useState('DEMO-1'),[acceptance,setAcceptance]=useState('customfield_10001');
  const [document,setDocument]=useState(''),[text,setText]=useState(''),[preview,setPreview]=useState<Preview|null>(null),[error,setError]=useState<string|null>(null),[busy,setBusy]=useState(false);
  const pending=useRef(false),mounted=useRef(false);
  useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;};},[]);
  const clear=()=>{setPreview(null);setError(null);};
  async function run(action:'example'|'inspect'|'draft'){
    if(pending.current)return;pending.current=true;setBusy(true);clear();
    try{
      if(action==='example'){
        const source=await invoke<string>('jira_ticket_example');
        if(mounted.current){setDocument(source);setSite('fixture');setKey('DEMO-1');setAcceptance('customfield_10001');setText('');}
      }else{
        const result=await invoke<Preview>('prepare_jira_ticket',{siteLabel:site,issueKey:key,acceptanceField:acceptance||null,document,resultText:action==='draft'?text:null});
        if(mounted.current)setPreview(result);
      }
    }catch(reason){if(mounted.current)setError(String(reason));}
    finally{pending.current=false;if(mounted.current)setBusy(false);}
  }
  return <section aria-label="Offline Jira ticket">
    <h3>Offline Jira ticket</h3>
    <p>Inspect a saved Jira Cloud issue response and prepare an authored result. No account is needed for the owned example. This does not connect to Jira or publish a comment.</p>
    <button disabled={busy} onClick={()=>void run('example')}>Load owned example</button>
    <div className="controls">
      <label>Site label<input aria-label="Ticket site label" value={site} disabled={busy} onChange={e=>{setSite(e.target.value);clear();}}/></label>
      <label>Exact issue key<input aria-label="Exact issue key" value={key} disabled={busy} onChange={e=>{setKey(e.target.value);clear();}}/></label>
      <label>Acceptance field (optional)<input aria-label="Acceptance field" value={acceptance} disabled={busy} onChange={e=>{setAcceptance(e.target.value);clear();}}/></label>
    </div>
    <label style={{display:'block'}}>Issue response JSON<textarea aria-label="Issue response JSON" rows={6} style={{width:'100%',boxSizing:'border-box'}} value={document} disabled={busy} onChange={e=>{setDocument(e.target.value);clear();}}/></label>
    <p>Paste response text, not a URL or credentials. Maximum 16 KiB. Imported text and links remain data; they do not run a scenario.</p>
    <button disabled={busy||!document.trim()} onClick={()=>void run('inspect')}>Inspect ticket</button>
    <label style={{display:'block'}}>Authored result summary<textarea aria-label="Authored result summary" rows={3} style={{width:'100%',boxSizing:'border-box'}} value={text} disabled={busy} onChange={e=>{setText(e.target.value);clear();}}/></label>
    <button disabled={busy||!document.trim()||!text.trim()} onClick={()=>void run('draft')}>Prepare result draft</button>
    {busy&&<p role="status">Preparing local ticket preview…</p>}
    {error&&<p role="alert">Ticket preparation failed: {error}</p>}
    {preview&&<div aria-label="Offline ticket preview">
      <h4>{preview.ticket.key} · {preview.ticket.summary}</h4>
      <p>Not checked against a live Jira site · imported update token: {preview.ticket.updated}</p>
      <p>Original response SHA256: <code>{preview.ticket.source_digest}</code></p>
      <details><summary>Description and selected acceptance data</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify({description:preview.ticket.description,acceptance:preview.ticket.acceptance},null,2)}</pre></details>
      <details><summary>Original response</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{preview.ticket.original_response}</pre></details>
      {preview.draft&&<section aria-label="Prepared Jira draft"><h4>Prepared locally · not published</h4><p>This is authored text, not an automatically verified test verdict.</p><p style={{whiteSpace:'pre-wrap'}}>{preview.draft.text}</p><details><summary>Comment request preview</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(preview.draft.request_body,null,2)}</pre></details></section>}
    </div>}
  </section>;
}
