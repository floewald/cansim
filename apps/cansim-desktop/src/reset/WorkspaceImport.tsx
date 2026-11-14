import {useEffect,useRef,useState} from 'react';
import {Button} from '@fluentui/react-components';
import {ProjectStore,type BenchProject,type ImportPreview} from './project';

export function WorkspaceImport({store,disabled,onApplied}:{store:ProjectStore;disabled:boolean;onApplied:()=>void}) {
 const [preview,setPreview]=useState<ImportPreview|null>(null),[filename,setFilename]=useState(''),[busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
 const request=useRef(0);
 const picker=useRef<HTMLInputElement>(null);
 useEffect(()=>()=>{request.current++;},[]);
 async function select(file:File|undefined){
  const id=++request.current;setPreview(null);setFilename(file?.name??'');setError(null);
  if(!file)return;
  setBusy(true);
  try {
   if(file.size>16384)throw Error('Choose a generated workspace JSON file of at most 16 KiB.');
   // Preserve the strict native JSON boundary: File.text() would silently
   // replace malformed UTF-8 bytes in names/labels before validation.
   const text=new TextDecoder('utf-8',{fatal:true}).decode(await file.arrayBuffer());
   if(id!==request.current)return;
   const result=await store.previewImport(text);
   if(id!==request.current)return;
   if(result)setPreview(result);else setError(store.state.error??'Another project operation is in progress. Try again.');
  }catch(e){if(id===request.current)setError(String(e));}
  finally{if(id===request.current)setBusy(false);}
 }
 const incoming:BenchProject|null=preview?JSON.parse(preview.document):null;
 return <section className="workspace-import" aria-label="Import generated workspace">
  <div className="import-file-label"><Button disabled={disabled||busy} onClick={()=>picker.current?.click()}>Choose generated JSON…</Button><span>{filename||'No file selected'}</span><input ref={picker} hidden aria-label="Generated workspace JSON" type="file" accept=".json,application/json" disabled={disabled||busy} onChange={e=>{const file=e.currentTarget.files?.[0];e.currentTarget.value='';void select(file);}}/></div>
  {busy&&<p role="status">Validating…</p>}{error&&<p className="editor-error" role="alert">{error}</p>}
  {incoming&&<div className="import-preview"><strong>{incoming.name}</strong>
   <dl><dt>Panel</dt><dd>{incoming.workspace.panel.title} · {incoming.workspace.panel.widgets.length} controls / readouts</dd><dt>Targets</dt><dd>{incoming.workspace.actions.map(a=>`${a.id}: ${a.target_ticks} ticks`).join(' · ')}</dd><dt>Virtual status</dt><dd>Every {incoming.workspace.status_period_ms} ms · commands on demand</dd></dl>
   <p>Replaces name, presets, status period and panel; clears periodic virtual commands.</p>
   <p className="editor-hint">Gateway and topology retained · unsaved draft changes for the next run.</p>
   <Button appearance="primary" disabled={disabled||busy} onClick={()=>{if(!disabled&&preview&&store.applyImport(preview)){setPreview(null);onApplied();}else setError(store.state.error);}}>Apply to draft</Button>
  </div>}
  {!incoming&&<p className="editor-hint">Supports version 2 panels with on-demand actions. Cyclic version 3 imports are not supported yet.</p>}
 </section>;
}
