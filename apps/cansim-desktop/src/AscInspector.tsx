import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';
type Loss = {source_line:number; description:string};
type Inspection = {source_digest:string; losses:Loss[]; frames:{source_line:number;at_ns:string;channel:number;direction:string;frame:{identifier:number;extended:boolean;frame_form:string;dlc:number;data:number[]|null;fd_flags:{bit_rate_switch:boolean;error_state_indicator:string}|null}}[]};
type Export = {source_digest:string;document:string;losses:Loss[];synthetic_metadata:boolean;saved:boolean};
/** Import state is independent of live sessions; source edits invalidate every old result. */
export function AscInspector(){
 const [source,setSource]=useState(''),[report,setReport]=useState<Inspection|null>(null),[output,setOutput]=useState<Export|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
 const epoch=useRef(0),pending=useRef(false);
 useEffect(()=>()=>{epoch.current++;},[]);
 function replace(value:string){epoch.current++;pending.current=false;setBusy(false);setSource(value);setReport(null);setOutput(null);setError(null);}
 async function inspect(){
  if(pending.current)return;pending.current=true;setBusy(true);setError(null);setReport(null);setOutput(null);const current=++epoch.current;
  try{const next=await invoke<Inspection>('inspect_asc_trace',{source});if(current===epoch.current)setReport(next);}
  catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 async function load(file?:File){
  if(!file)return;replace('');const current=epoch.current;pending.current=true;setBusy(true);
  try{if(file.size>32768)throw new Error('ASC exceeds 32768 bytes');const text=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(await file.arrayBuffer());if(current===epoch.current)setSource(text);}
  catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 async function exportFrames(){
  if(pending.current||!report)return;const current=++epoch.current;pending.current=true;setBusy(true);setError(null);setOutput(null);
  try{const next=await invoke<Export>('export_asc_trace',{source,acceptMetadataLoss:true});if(current===epoch.current){if(next.source_digest!==report.source_digest)throw new Error('Export source differs from inspected source');setOutput(next);}}
  catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 return <section className="matrix-explorer" aria-label="Offline ASC trace inspector">
  <h3>ASC trace inspector</h3><p>Open or paste a small trace, then inspect it. This does not change the active run.</p>
  <label>Open ASC file <input type="file" accept=".asc,text/plain" onChange={event=>{void load(event.target.files?.[0]);event.target.value='';}}/></label>
  <label>ASC source<textarea aria-label="ASC source" rows={5} value={source} onChange={event=>replace(event.target.value)}/></label>
  <button disabled={busy||!source} onClick={()=>void inspect()}>Inspect ASC</button>
  {busy&&<p role="status">Processing trace…</p>}{error&&<p role="alert">ASC: {error}</p>}
  {report&&<><p>Unknown external capture fidelity · offsets in nanoseconds · {report.frames.length} frames</p><p>Source SHA256: <code>{report.source_digest}</code></p>
   <table aria-label="Imported ASC frames"><thead><tr><th>Source line</th><th>Offset (ns)</th><th>Channel / direction</th><th>Frame / DLC</th><th>Data / FD flags</th></tr></thead><tbody>{report.frames.map(f=><tr key={f.source_line}><td>{f.source_line}</td><td>{f.at_ns}</td><td>{f.channel} / {f.direction}</td><td>{f.frame.extended?'Extended':'Standard'} 0x{f.frame.identifier.toString(16).toUpperCase()} {f.frame.frame_form} / {f.frame.dlc}</td><td>{f.frame.data?.map(b=>b.toString(16).padStart(2,'0')).join(' ')??'Remote request'}{f.frame.fd_flags&&` · BRS ${f.frame.fd_flags.bit_rate_switch?'on':'off'} · ${f.frame.fd_flags.error_state_indicator}`}</td></tr>)}</tbody></table>
   <h4>Frames-only export losses</h4><ul>{report.losses.map((l,i)=><li key={i}>Line {l.source_line}: {l.description}</li>)}</ul>
   <p>Export replaces the date with a nominal epoch. FD timing and CRC zeroes are placeholders. Rx/Tx are source labels, not proof of acknowledgement. The original text stays above.</p>
   <button disabled={busy} onClick={()=>void exportFrames()}>Export frames only — accept listed losses</button>
  </>}
  {output&&<><p>Generated ASC · not saved. Copy this text to a new .asc file; preserve the original separately.</p><textarea aria-label="Exported ASC" readOnly rows={6} value={output.document}/></>}
 </section>;
}
