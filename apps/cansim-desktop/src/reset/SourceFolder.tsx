import {useEffect,useRef,useState,useSyncExternalStore} from 'react';
import {Button,Field,Input} from '@fluentui/react-components';
import {invoke} from '../desktopBridge';
import type {ProjectStore} from './project';
export function SourceFolder({store,disabled}:{store:ProjectStore;disabled:boolean}){
 const state=useSyncExternalStore(store.subscribe,store.getSnapshot);
 const [path,setPath]=useState(state.sourceFolder??''),[busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
 const generation=useRef(0);useEffect(()=>()=>{generation.current++;},[]);
 async function link(example=false){if(busy||disabled)return;setBusy(true);setError(null);const epoch=++generation.current,authoring=store.authoringEpoch,draft=state.draft;try{const result=await invoke<{path:string}>('inspect_workbench_source_folder',{path:example?null:path});if(epoch!==generation.current)return;if(!store.linkSourceFolder(result.path,authoring,draft))throw Error('The project changed or a run started. Link the folder again.');setPath(result.path);}catch(e){if(epoch===generation.current)setError(String(e));}finally{if(epoch===generation.current)setBusy(false);}}
 async function reveal(){if(busy||!state.sourceFolder)return;setBusy(true);setError(null);try{await invoke('reveal_workbench_source_folder',{path:state.sourceFolder});}catch(e){setError(String(e));}finally{setBusy(false);}}
 return <section className="source-folder"><h3>Python workspace folder</h3><p>Edit these two files in your editor. Cansim never executes them.</p>
 <Field label="Folder path"><Input aria-label="Python workspace folder path" value={path} disabled={disabled||busy} onChange={(_,d)=>setPath(d.value)} placeholder="/path/to/your/workspace"/></Field>
 <div className="property-actions"><Button appearance="primary" disabled={disabled||busy||!path.trim()} onClick={()=>void link()}>Link folder</Button><Button disabled={disabled||busy} onClick={()=>void link(true)}>Use example folder</Button>{state.sourceFolder&&<Button disabled={busy} onClick={()=>void reveal()}>Open folder</Button>}</div>
 {state.sourceFolder&&<><code className="source-folder-path">{state.sourceFolder}</code><div className="source-file-list"><div><strong>config/workspace.py</strong><span>Targets, status timing and optional virtual rest-bus cycle</span></div><div><strong>panels/main.py</strong><span>Input controls, gauges and signal bindings</span></div></div><small>Folder link stays on this computer. Save the project to keep the link with its version.</small></>}
 <details className="source-instructions"><summary>Bring edits into Cansim</summary><p>Run the repository’s generator in your terminal, using this folder and a new output file:</p><pre>python3 examples/motor-workspace/generate.py --workspace YOUR_FOLDER --output NEW_FILE.json</pre><p>On Windows, use <code>python</code> in place of <code>python3</code>.</p><p>Then choose Import JSON to preview and apply it. Linking or opening a folder does not import it or alter a run. Setup and Panel tabs show exports of the current draft, not the files above.</p></details>
 {error&&<p className="editor-error" role="alert">{error}</p>}</section>;
}
