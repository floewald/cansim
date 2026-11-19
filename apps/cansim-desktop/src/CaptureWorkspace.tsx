import {useEffect,useRef,useState} from 'react';
import {invoke} from './desktopBridge';
export type CaptureViewStatus={ready:boolean;endpoint:string|null;sourceOpen:boolean;attention:boolean;label:string;frames:string|null;archive:string|null;stopConfirmed:boolean};
type Scope={instance:string;revision:string;grant_epoch:string};
type Target={network:string;provider:string;endpoint:string;channel:number;nominal_bitrate_bps:number;data_bitrate_bps:number|null};
type Definition={id:string;name:string;target:Target;policy:string};
type Recording={submitted:string;acknowledged:string;accepting:boolean;finished:boolean;closed:boolean;first_failure:string|null;limit_reached:boolean};
type Snapshot={limits?:{recorded_lifetime_ms:[number,number]};scope:Scope;definition:Definition|null;grant:string;next_attempt:string;fault:{attempt:string;message:string}|null;attempt:{attempt:string;definition:Definition;source:{phase:string|null;frames:string;records:number;first_record?:number;closed:boolean;first_fault:string|null;reason:string|null};recording?:Recording|null;collected:boolean;stop_confirmed:boolean;export:{state:string;error?:string}|null;archive_path?:string}|null};
type Ai={enabled:boolean;config:string|null};
type Evidence={kind:string;host_time_us:string;frame?:{identifier:number;extended:boolean;frame_form:string;dlc:number;data:number[];fd_flags:unknown};[key:string]:unknown};
type Page={records:Evidence[];next:{session:string;next:number}};
const initial:Definition={id:'c5-capture',name:'C5 capture',target:{network:'FD',provider:'esp32-c5-wire3-rx',endpoint:'/dev/REPLACE-ME',channel:0,nominal_bitrate_bps:500000,data_bitrate_bps:2000000},policy:'read_only'};
function rate(bps:number|null){if(bps===null)return '—';return bps%1000000===0?`${bps/1000000}M`:bps%1000===0?`${bps/1000}k`:`${bps}`;}
function document(d:Definition){return JSON.stringify({version:1,kind:'physical-capture-workspace',id:d.id,name:d.name,target:d.target,automation:{physical_capture:d.policy}},null,2);}
function ActionIcon({kind}:{kind:'start'|'stop'|'save'|'refresh'}){return <svg aria-hidden="true" viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="1.5"><path d={{start:'M5 3 L13 8 L5 13 Z',stop:'M4 4 H12 V12 H4 Z',save:'M3 2 H11 L13 4 V14 H3 Z M5 2 V6 H11 V2 M5 14 V9 H11 V14',refresh:'M13 6 A5 5 0 1 0 13 10 M13 3 V6 H10'}[kind]}/></svg>;}
/** Presentation of the one native owner. Mount, polling and navigation are passive. */
export function CaptureWorkspace({onStatus}:{onStatus?:(status:CaptureViewStatus)=>void}={}){
 const [state,setState]=useState<Snapshot|null>(null),[draft,setDraft]=useState(initial),[busy,setBusy]=useState(false),[uncertain,setUncertain]=useState(false),[error,setError]=useState<string|null>(null),[notice,setNotice]=useState('');
 const [ai,setAi]=useState<Ai>({enabled:false,config:null}),[lifetime,setLifetime]=useState(30),[page,setPage]=useState<Page|null>(null);
 const [mode,setMode]=useState('finite'),[budgetMiB,setBudgetMiB]=useState(64);
 const draftEdited=useRef(false);
 const pending=useRef(false),polling=useRef(false),epoch=useRef(0),alive=useRef(true),latest=useRef<Snapshot|null>(null);
 function accept(next:Snapshot,acknowledge=true){if(latest.current?.attempt?.attempt!==next.attempt?.attempt)setPage(null);latest.current=next;setState(next);if(acknowledge)setUncertain(false);}
 async function refresh(hydrate=false,acknowledge=false){
  if(polling.current||pending.current)return;polling.current=true;const ticket=epoch.current;
  try{const next=await invoke<Snapshot>('get_capture_workspace');if(alive.current&&ticket===epoch.current){accept(next,acknowledge);if(acknowledge)setError(null);if(hydrate&&next.definition&&!draftEdited.current)setDraft(next.definition);}}
  catch(e){if(alive.current&&ticket===epoch.current){setError(String(e));setUncertain(true);}}
  finally{polling.current=false;}
 }
 useEffect(()=>{alive.current=true;void refresh(true);void invoke<Ai>('get_capture_ai_access').then(v=>{if(alive.current)setAi(v);}).catch(e=>{if(alive.current)setError(String(e));});return()=>{alive.current=false;epoch.current++;};},[]);
 // The shared MCP owner can start while this view is idle or hidden. Continue
 // passive reads so navigation never hides an externally admitted source.
 useEffect(()=>{const timer=setInterval(()=>void refresh(),500);return()=>clearInterval(timer);},[]);
 useEffect(()=>{onStatus?.({ready:state!==null,endpoint:state?.attempt?.definition.target.endpoint??state?.definition?.target.endpoint??null,
  sourceOpen:!!state?.attempt&&!state.attempt.source.closed,attention:busy||uncertain||!!error||!!state?.fault||!!state?.attempt?.recording?.first_failure||!!state?.attempt?.recording?.limit_reached,
  label:busy?'Capture request pending':uncertain?'Outcome needs review':state?.fault?'Capture fault':state?.attempt?(state.attempt.source.phase??'Opening'):state?'No capture':'Reading capture state',
  frames:state?.attempt?.source.frames??null,archive:state?.attempt?.recording?(state.attempt.recording.finished?'complete':state.attempt.recording.closed?'incomplete':'recording'):state?.attempt?.export?.state??null,stopConfirmed:state?.attempt?.stop_confirmed??false});
 },[state,busy,uncertain,error,onStatus]);
 async function perform<T>(command:string,args:Record<string,unknown>,apply:(value:T)=>void){
  if(pending.current)return;pending.current=true;setBusy(true);setError(null);setNotice('');const ticket=++epoch.current;
  try{const value=await invoke<T>(command,args);if(alive.current&&ticket===epoch.current)apply(value);}
  catch(e){if(alive.current&&ticket===epoch.current){setError(String(e));setUncertain(true);}}
  finally{pending.current=false;if(alive.current&&ticket===epoch.current)setBusy(false);}
 }
 function mutation(command:string,args:Record<string,unknown>){return perform<Snapshot>(command,args,accept);}
 function operation(name:string,args:Record<string,unknown>){return mutation('capture_workspace_operation',{operation:`cansim_capture_${name}`,arguments:JSON.stringify(args)});}
 function updateDraft(value:Definition){draftEdited.current=true;setDraft(value);}
 function attemptArgs(){return {scope:state?.scope,attempt:state?.attempt?.attempt};}
 async function load(file?:File){
  if(!file||pending.current)return;
  if(file.size>8192){setError('Capture workspace exceeds 8192 bytes');return;}
  pending.current=true;setBusy(true);const ticket=++epoch.current;setError(null);
  try{const source=await file.text();const result=await invoke<{document:string}>('inspect_capture_workspace_definition',{document:source});if(alive.current&&ticket===epoch.current){const d=JSON.parse(result.document);updateDraft({id:d.id,name:d.name,target:d.target,policy:d.automation.physical_capture});setNotice('Definition loaded into settings. Apply settings to use it; capture access remains separate.');}}
  catch(e){if(alive.current&&ticket===epoch.current)setError(String(e));}
  finally{pending.current=false;if(alive.current&&ticket===epoch.current)setBusy(false);}
 }
 const attempt=state?.attempt,editing=busy||!!attempt,blocked=busy||uncertain,recording=attempt?.recording;
 const maximum=mode==='recorded'?(state?.limits?.recorded_lifetime_ms[1]??30000)/1000:30;
 const validBudget=Number.isInteger(budgetMiB)&&budgetMiB>=1&&budgetMiB<=4096;
 function readPage(cursor:Page['next']|null){return perform<Page>('capture_workspace_operation',{operation:'cansim_capture_page',arguments:JSON.stringify({...attemptArgs(),cursor,limit:32})},setPage);}
 const selected=attempt?.definition??state?.definition;
 const releaseReceipt=attempt&&<button disabled={busy||!attempt.collected||attempt.export?.state==='writing'||(!!recording&&!recording.closed)} onClick={()=>void operation('release',attemptArgs())}>Release in-memory receipt</button>;
 return <section className="matrix-explorer c5-workspace" aria-label="C5 capture workspace">
  <header className="c5-heading"><h3>{selected?.name??'CAN FD capture'}</h3>
   {selected&&<p className="capture-target">{selected.target.endpoint} · CAN FD · Channel {selected.target.channel} · {rate(selected.target.nominal_bitrate_bps)} / {rate(selected.target.data_bitrate_bps)} bit/s</p>}
  </header>
  <div className="capture-actions" aria-label="Capture actions">
  <button disabled={busy} onClick={()=>void refresh(false,true)}><ActionIcon kind="refresh"/> Refresh</button>
  <label>Mode <select aria-label="Capture recording mode" value={mode} disabled={editing} onChange={e=>{setMode(e.target.value);if(e.target.value==='finite')setLifetime(Math.min(lifetime,30));}}><option value="finite">Short capture</option><option value="recorded">Recorded capture</option></select></label>
  {mode==='recorded'&&<label>Recording (MiB) <input aria-label="Recording budget in MiB" type="number" min={1} max={4096} value={budgetMiB} disabled={editing} onChange={e=>setBudgetMiB(Number(e.target.value))}/></label>}
  <label>Limit (s) <input aria-label="Maximum source lifetime in seconds" type="number" min={1} max={maximum} value={lifetime} disabled={busy||!!attempt||!state?.definition} onChange={e=>setLifetime(Number(e.target.value))}/></label>
   <button disabled={blocked||!state?.definition||state.grant!=='enabled'||!!attempt||!!state.fault||!Number.isInteger(lifetime)||lifetime<1||lifetime>maximum||(mode==='recorded'&&!validBudget)} onClick={()=>void operation(mode==='recorded'?'start_recorded':'start',{scope:state!.scope,target:state!.definition!.target,attempt:state!.next_attempt,lifetime_ms:lifetime*1000,...(mode==='recorded'?{max_bytes:budgetMiB*1024*1024}:{})})}><ActionIcon kind="start"/> Start</button>
   <button disabled={blocked||!state?.definition||!attempt||attempt.source.closed||!['enabled','consumed'].includes(state.grant)||!!state.fault} onClick={()=>void operation('stop',attemptArgs())}><ActionIcon kind="stop"/> Stop</button>
  <button disabled={busy||!attempt||!attempt.collected||!!attempt.export||!!recording} onClick={()=>void operation('export',attemptArgs())}><ActionIcon kind="save"/> Save</button></div>
  <div className="c5-columns"><div className="c5-measurement">
  <p className="c5-limit">Use Stop before expiry. Device Stop requires confirmation. Provider limit: {maximum} s.</p>
  {error&&<p role="alert">Capture: {error}</p>}{uncertain&&<p role="alert">Refresh before another control action; the last reply may be uncertain.</p>}{notice&&<p role="status">{notice}</p>}
  {state?.definition&&<>
   <div className="capture-status" role="status"><span>Access: <strong>{state.grant}</strong></span>{attempt&&<><span>{attempt.source.phase??'Opening'} · {attempt.source.frames} frames · {attempt.source.closed?'source closed':'source open'}</span><span>Device Stop: {attempt.stop_confirmed?'confirmed':'not confirmed'}</span>{attempt.export&&<span>Archive: {attempt.export.state}{attempt.export.error?` · ${attempt.export.error}`:''}</span>}</>}</div>
   {!attempt&&!state.fault&&state.grant!=='enabled'&&<div className="capture-enable"><span>Before Enable, check this isolated bench, shared ground, termination and actuator state for the displayed target.</span> <button disabled={blocked||!!state.fault||state.definition.policy==='read_only'||state.grant==='enabled'} onClick={()=>void mutation('enable_capture_workspace',{scope:state.scope,document:document(state.definition!),benchReady:true})}>Enable capture</button></div>}
  </>}
  {state?.fault&&<section className="c5-recovery" aria-label="Capture recovery">
   <p role="alert"><strong>Attempt {state.fault.attempt} failed</strong> · {state.fault.message}</p>
   {attempt?releaseReceipt:<button disabled={blocked} onClick={()=>void mutation('review_capture_fault',{scope:state.scope,attempt:state.fault!.attempt})}>Review fault — keep disabled</button>}
  </section>}

  {attempt&&<section aria-label="Retained capture">
   {recording&&<div role={recording.first_failure||recording.limit_reached?'alert':'status'}>Recording: {recording.finished?'saved':recording.closed?'incomplete':recording.accepting?'writing':'finishing'} · {recording.acknowledged} / {recording.submitted} records written{recording.limit_reached?' · budget reached; reception continues':''}{recording.first_failure?` · ${recording.first_failure}`:''}</div>}
   {attempt.source.first_fault&&attempt.source.first_fault!==state?.fault?.message&&<p role="alert">Source fault: {attempt.source.first_fault}</p>}
   <button disabled={busy} onClick={()=>void readPage(page?.next??null)}>Read next evidence page</button>
   {recording&&<><span> Live history from record {attempt.source.first_record??0}. </span><button disabled={busy} onClick={()=>void readPage(null)}>Latest retained evidence</button></>}
  </section>}
  <section className="c5-trace" aria-label="CAN frame trace">
   <header><h4>CAN frames</h4>{page&&<span>{page.records.length} evidence records · next offset {page.next.next}</span>}</header>
   <table><thead><tr><th>Host time (µs)</th><th>CAN ID</th><th>Admission</th><th>Form / DLC</th><th>Payload</th></tr></thead>
    <tbody>{page?.records.map((r,i)=>r.frame&&<tr key={i}><td>{r.host_time_us}</td><td>{r.frame.extended?'Extended':'Standard'} 0x{r.frame.identifier.toString(16).toUpperCase()}</td><td>{r.admitted===true?'Admitted':'Rejected / concerned'}</td><td>{r.frame.frame_form} / {r.frame.dlc}</td><td>{r.frame.data.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</td></tr>)}
     {!page?.records.some(r=>r.frame)&&<tr><td colSpan={5} className="c5-empty">{page?'No CAN frames on this page.':attempt?'Read an evidence page to inspect frames.':'No capture selected.'}</td></tr>}
    </tbody></table>
   {page&&<details><summary>Original records and classifications</summary><pre>{JSON.stringify(page.records,null,2)}</pre></details>}
  </section>
  </div><aside className="c5-inspector" aria-label="Capture inspector">
  <details open={!state?.definition}><summary>Workspace settings</summary>
   <label>Open capture workspace <input type="file" accept=".json" disabled={editing} onChange={e=>{void load(e.target.files?.[0]);e.target.value='';}}/></label>
   <p>Provider: {draft.target.provider}</p>
   <label>Workspace ID <input aria-label="Capture workspace ID" value={draft.id} disabled={editing} onChange={e=>updateDraft({...draft,id:e.target.value})}/></label>
   <label>Name <input aria-label="Capture workspace name" value={draft.name} disabled={editing} onChange={e=>updateDraft({...draft,name:e.target.value})}/></label>
   <label>Gateway endpoint <input aria-label="Capture gateway endpoint" value={draft.target.endpoint} disabled={editing} onChange={e=>updateDraft({...draft,target:{...draft.target,endpoint:e.target.value}})}/></label>
   <label>Automation · physical capture <select aria-label="Physical capture policy" value={draft.policy} disabled={editing} onChange={e=>updateDraft({...draft,policy:e.target.value})}><option value="read_only">Read-only</option><option value="one_capture_per_approval">One capture per approval</option><option value="selected_channel_until_revoked">Selected channel until revoked</option></select></label>
   <button disabled={editing||!state} onClick={()=>void mutation('configure_capture_workspace',{scope:state?.scope,document:document(draft)})}>Apply capture settings</button>
   <button disabled={busy} onClick={()=>void perform<{outcome:string;path?:string}>('save_capture_workspace_definition',{document:document(draft)},v=>setNotice(v.outcome==='saved'?`Workspace saved: ${v.path}`:'Save cancelled; no workspace file saved.'))}>Save new workspace…</button>
   <p>Files save the policy, never live permission. Stop and release a retained capture before applying different settings.</p>
  </details>
  <details><summary>Diagnostics and access</summary>
   {state?.definition&&<button disabled={busy||!['enabled','consumed'].includes(state.grant)} onClick={()=>void mutation('disable_capture_workspace',{scope:state.scope})}>Disable capture access</button>}
   {attempt&&<><p>Capture {attempt.attempt} · {attempt.source.records} evidence records{attempt.source.reason?` · ${attempt.source.reason}`:''}{attempt.archive_path?` · ${attempt.archive_path}`:''}</p>
   {!attempt.source.closed&&<button disabled={busy} onClick={()=>void mutation('close_capture_source',{attempt:attempt.attempt})}>Close source resources</button>}
   <p>Release removes the in-memory receipt; saved files and retained faults remain. Close source resources is separate from device Stop.</p>
   {!state?.fault&&releaseReceipt}</>}
  </details>
  <details><summary>Saved recordings</summary><CaptureRecordings/></details>
  <details><summary>? Help</summary><p>Request Stop before the lifetime expires. Expiry closes host resources and does not prove device Stop.</p><p>Short capture retains a finite receipt for Save. Recorded capture writes automatically up to its storage budget and keeps recent live evidence. A recording failure does not stop reception. Written counters mean accepted file writes; only saved means final verification and sync completed. Capture never transmits application frames.</p></details>
  <details><summary>AI connection for this capture workspace</summary><p>Any MCP client can inspect this owner. Capture actions additionally need the current operator grant and the generated launch flag. AI cannot enable access or clear a fault.</p>
   <button disabled={busy} onClick={()=>void perform<Ai>(ai.enabled?'disable_capture_ai_access':'enable_capture_ai_access',{},setAi)}>{ai.enabled?'Disable capture AI connection':'Share capture with AI'}</button>
   {ai.config&&<label>Private MCP client configuration<textarea aria-label="Capture MCP configuration" readOnly rows={9} value={ai.config}/></label>}
  </details>
  </aside></div>
 </section>;
}

type RecordingCandidate={recording_id:string;name:string;verified:false};
type SavedPage={recording_id:string;historical:true;source:{origin:string;adapter:number;channel:number};recovery:string;verified_records:string;start_record:string;next_record:string|null;summary:{state:string;stop_confirmed:boolean;frames:string;first_fault:string|null}|null;records:Evidence[]};
type RecordingJob={job_id:string;state:'running'|'complete'|'failed';error?:string|null;result?:{recordings?:RecordingCandidate[];truncated?:boolean}&Partial<SavedPage>};
/** Historical file work has its own busy state; it cannot disable live Stop. */
function CaptureRecordings(){
 const [job,setJob]=useState<RecordingJob|null>(null),[candidates,setCandidates]=useState<RecordingCandidate[]>([]),[saved,setSaved]=useState<SavedPage|null>(null),[error,setError]=useState<string|null>(null),[pending,setPending]=useState(false),[truncated,setTruncated]=useState(false);
 const alive=useRef(true),polling=useRef(false),admitting=useRef(false);
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;};},[]);
 function accept(next:RecordingJob){setJob(next);if(next.state==='failed')setError(next.error??'Saved recording query failed');if(next.state==='complete'&&next.result){if(next.result.recordings){setCandidates(next.result.recordings);setTruncated(!!next.result.truncated);}else if(next.result.historical){setSaved(next.result as SavedPage);}}}
 async function call(operation:string,args:Record<string,unknown>){if(admitting.current)return;admitting.current=true;setPending(true);setError(null);try{const next=await invoke<RecordingJob>('capture_workspace_operation',{operation,arguments:JSON.stringify(args)});if(alive.current)accept(next);}catch(e){if(alive.current)setError(String(e));}finally{admitting.current=false;if(alive.current)setPending(false);}}
 useEffect(()=>{if(job?.state!=='running')return;const id=job.job_id;let active=true;const timer=setInterval(()=>{if(polling.current)return;polling.current=true;void invoke<RecordingJob>('capture_workspace_operation',{operation:'cansim_capture_recording_job',arguments:JSON.stringify({job_id:id})}).then(next=>{if(active&&alive.current)accept(next);}).catch(e=>{if(active&&alive.current)setError(String(e));}).finally(()=>{polling.current=false;});},500);return()=>{active=false;clearInterval(timer);};},[job?.job_id,job?.state]);
 async function inspectLatest(){try{const s=await invoke<{recording_job:RecordingJob|null}>('get_capture_workspace');if(alive.current&&s.recording_job){setError(null);accept(s.recording_job);}}catch(e){if(alive.current)setError(String(e));}}
 const busy=pending||job?.state==='running';
 return <section aria-label="Saved C5 recordings"><button disabled={busy} onClick={()=>void call('cansim_capture_recordings',{})}>Refresh recordings</button> <button disabled={pending} onClick={()=>void inspectLatest()}>Inspect saved query</button>
 {job?.state==='running'&&<p role="status">Reading saved evidence…</p>}{error&&<p role="alert">{error} Inspect saved query before repeating a request.</p>}{truncated&&<p>Catalogue scan limit reached; this list is incomplete.</p>}
 {candidates.length>0&&<ul>{candidates.map(c=><li key={c.recording_id}><button disabled={busy} onClick={()=>void call('cansim_capture_recording_page',{recording_id:c.recording_id,start:0,limit:32})}>{c.name}</button> · unverified until read</li>)}</ul>}
 {saved&&<><p>Historical · {saved.recovery} · {saved.verified_records} verified records · Device Stop: {saved.summary?.stop_confirmed?'confirmed in saved receipt':'not established by this file'}</p>
 <p>{saved.source?.origin==='SyntheticCFixture'?'Synthetic fixture':saved.source?.origin==='LiveEsp32Gateway'?'Recorded gateway source':'Unknown provenance'} · Records from {saved.start_record}; file evidence does not describe a current connection.</p><details><summary>Original records</summary><pre>{JSON.stringify(saved.records,null,2)}</pre></details>
 <button disabled={busy||saved.next_record===null} onClick={()=>void call('cansim_capture_recording_page',{recording_id:saved.recording_id,start:Number(saved.next_record),limit:32})}>Next saved page</button></>}
 </section>;
}
