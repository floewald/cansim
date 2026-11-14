import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';
type Format = 'asc' | 'blf';
type Reference = {kind:string;byte_offset?:number;object_index?:number;container_file_offset?:number;uncompressed_offset?:number};
type Loss = {source_line?:number; source?:Reference; description:string};
type Inspection = {source_digest:string; losses:Loss[]; frames:{source_line?:number;source?:Reference;at_ns:string;channel:number;direction:string;frame:{identifier:number;extended:boolean;frame_form:string;dlc:number;data:number[]|null;fd_flags:{bit_rate_switch:boolean;error_state_indicator:string}|null}}[]};
type Export = {source_digest:string;document?:string;data_base64?:string;losses:Loss[];synthetic_metadata:boolean;saved:boolean};
type Saved = {outcome:'cancelled'|'saved';source_digest:string;path?:string;bytes?:number};
function reference(line?:number, source?:Reference):string {
 if(line!==undefined)return `Line ${line}`;
 if(source?.kind==='binary_header')return `Header byte ${source.byte_offset}`;
 return `Object ${source?.object_index} · container ${source?.container_file_offset}, decoded offset ${source?.uncompressed_offset}`;
}
/** Import state is independent of live sessions; source edits invalidate every old result. */
export function AscInspector(){
 const [format,setFormat]=useState<Format>('asc'),[filename,setFilename]=useState('');
 const [source,setSource]=useState(''),[report,setReport]=useState<Inspection|null>(null),[output,setOutput]=useState<Export|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
 const [saving,setSaving]=useState(false),[saved,setSaved]=useState<Saved|null>(null);
 const epoch=useRef(0),pending=useRef(false),savingNow=useRef(false);
 useEffect(()=>()=>{epoch.current++;},[]);
 function replace(value:string,nextFormat:Format=format,name=''){
  if(savingNow.current)return;
  epoch.current++;pending.current=false;setBusy(false);setSource(value);setFormat(nextFormat);setFilename(name);setReport(null);setOutput(null);setSaved(null);setError(null);
 }
 async function inspect(){
  if(pending.current)return;pending.current=true;setBusy(true);setError(null);setReport(null);setOutput(null);setSaved(null);const current=++epoch.current;
  try{const next=await invoke<Inspection>(`inspect_${format}_trace`,{source});if(current===epoch.current)setReport(next);}
  catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 async function load(file?:File){
  if(!file||savingNow.current)return;
  const nextFormat:Format=file.name.toLowerCase().endsWith('.blf')?'blf':'asc';
  replace('',nextFormat,file.name);const current=epoch.current;pending.current=true;setBusy(true);
  try{
   if(file.size>32768)throw new Error('Trace exceeds 32768 bytes');
   const bytes=new Uint8Array(await file.arrayBuffer());
   if(bytes.length>32768)throw new Error('Trace exceeds 32768 bytes');
   const value=nextFormat==='asc'?new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes):btoa(String.fromCharCode(...bytes));
   if(current===epoch.current)setSource(value);
  }catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 async function exportFrames(){
  if(pending.current||!report)return;const current=++epoch.current;pending.current=true;setBusy(true);setError(null);setOutput(null);setSaved(null);
  try{const next=await invoke<Export>(`export_${format}_trace`,{source,acceptMetadataLoss:true});if(current===epoch.current){if(next.source_digest!==report.source_digest)throw new Error('Export source differs from inspected source');setOutput(next);}}
  catch(e){if(current===epoch.current)setError(String(e));}
  finally{if(current===epoch.current){pending.current=false;setBusy(false);}}
 }
 async function save(){
  if(pending.current||!report||!output)return;
  const current=++epoch.current;pending.current=true;savingNow.current=true;setBusy(true);setSaving(true);setSaved(null);setError(null);
  try{
   const next=await invoke<Saved>('save_trace_export',{format,source,expectedDigest:report.source_digest,acceptMetadataLoss:true});
   if(current===epoch.current){
    if(next.source_digest!==report.source_digest)throw new Error('Saved export source differs from inspected source');
    setSaved(next);
   }
  }catch(e){if(current===epoch.current)setError(String(e));}
  finally{savingNow.current=false;if(current===epoch.current){pending.current=false;setBusy(false);setSaving(false);}}
 }
 const label=format.toUpperCase();
 return <section className="matrix-explorer" aria-label="Offline trace inspector">
  <h3>Offline trace inspector</h3><p>Open a small ASC or BLF trace to inspect its frames. Up to 32 KiB and 64 frames; supported profiles only. This does not change the active run.</p>
  <label>Trace format <select aria-label="Trace format" value={format} disabled={saving} onChange={event=>replace('',event.target.value as Format)}><option value="asc">ASC text</option><option value="blf">BLF binary</option></select></label>
  <label>Open ASC or BLF file <input type="file" accept=".asc,.blf" disabled={saving} onChange={event=>{void load(event.target.files?.[0]);event.target.value='';}}/></label>
  {filename&&<p>Selected: {filename}</p>}
  {format==='asc'&&<label>ASC source<textarea aria-label="ASC source" rows={5} value={source} disabled={saving} onChange={event=>replace(event.target.value)}/></label>}
  <button disabled={busy||!source} onClick={()=>void inspect()}>Inspect {label}</button>
  {busy&&<p role="status">{saving?'Choose a new destination in the Save dialog. Existing files cannot be replaced.':'Processing trace…'}</p>}{error&&<p role="alert">{label}: {error}</p>}
  {report&&<><p>Unknown external capture fidelity · offsets in nanoseconds · {report.frames.length} frames</p><p>Source SHA256: <code>{report.source_digest}</code></p>
   <table aria-label={`Imported ${label} frames`}><thead><tr><th>Original source</th><th>Offset (ns)</th><th>Channel / direction</th><th>Frame / DLC</th><th>Data / FD flags</th></tr></thead><tbody>{report.frames.map((f,index)=><tr key={index}><td>{reference(f.source_line,f.source)}</td><td>{f.at_ns}</td><td>{f.channel} / {f.direction}</td><td>{f.frame.extended?'Extended':'Standard'} 0x{f.frame.identifier.toString(16).toUpperCase()} {f.frame.frame_form} / {f.frame.dlc}</td><td>{f.frame.data?.map(b=>b.toString(16).padStart(2,'0')).join(' ')??'Remote request'}{f.frame.fd_flags&&` · BRS ${f.frame.fd_flags.bit_rate_switch?'on':'off'} · ${f.frame.fd_flags.error_state_indicator}`}</td></tr>)}</tbody></table>
   <h4>Frames-only export losses</h4><ul>{report.losses.map((l,i)=><li key={i}>{reference(l.source_line,l.source)}: {l.description}</li>)}</ul>
   <p>{format==='asc'?'Export replaces the date with a nominal epoch. FD timing and CRC zeroes are placeholders.':'Export omits original producer and time-origin metadata. Timing zeroes are placeholders; decoded offsets refer to the uncompressed container.'} Rx/Tx are source labels, not proof of acknowledgement. The original remains unchanged.</p>
   <button disabled={busy} onClick={()=>void exportFrames()}>Export frames only — accept listed losses</button>
  </>}
  {output&&<><p>Generated {label}{saved?.outcome==='saved'?` · Saved to ${saved.path}`:' · not saved.'}</p>
   {saved?.outcome==='cancelled'&&<p role="status">Save cancelled. No file created.</p>}
   {format==='asc'&&<textarea aria-label="Exported ASC" readOnly rows={6} value={output.document}/>}
   <button disabled={busy} onClick={()=>void save()}>Save new {label} file…</button>
   <p>Save writes a new frames-only file. Keep the imported original for its full metadata.</p>
  </>}
 </section>;
}
