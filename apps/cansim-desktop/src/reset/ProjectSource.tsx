import {useState,useSyncExternalStore} from 'react';
import {Button,Dialog,DialogActions,DialogBody,DialogContent,DialogSurface,DialogTitle,Tab,TabList} from '@fluentui/react-components';
import {type BenchProject,type ProjectStore} from './project';
import {projectPython} from './pythonSource';
import {SourceFolder} from './SourceFolder';
import {WorkspaceImport} from './WorkspaceImport';

export function ProjectSource({project,store,disabled,onClose,onApplied}:{project:BenchProject;store:ProjectStore;disabled:boolean;onClose:()=>void;onApplied:()=>void}) {
 const state=useSyncExternalStore(store.subscribe,store.getSnapshot);
 const portable=state.portableToken?state.portableSources:null, configured=!!project.nodes?.length;
 const [file,setFile]=useState(portable?'panel':configured?'bench':'folder');
 let source:{config:string;panel:string}|null=null,error:string|null=null;
 if(!portable&&!configured){try {source=projectPython(project);}catch(e){error=String(e);}}
 const text=portable?(file==='panel'?portable.panelSource:file==='panelDocument'?portable.panelDocument:file==='originalBench'?portable.benchSource:JSON.stringify(project,null,2)):
   file==='bench'?JSON.stringify(project,null,2):source?.[file==='panel'?'panel':'config']??error??'';
 return <Dialog open onOpenChange={(_,data)=>{if(!data.open)onClose();}}><DialogSurface className="project-source-dialog"><DialogBody><DialogTitle>Project source · {project.name}</DialogTitle><DialogContent>
  {portable?<>
   <p className="editor-hint">Validated source snapshot from the opened folder. Loading and running never execute Python. Reopen the folder after changing files.</p>
   <TabList selectedValue={file} onTabSelect={(_,data)=>setFile(String(data.value))} aria-label="Configuration file"><Tab value="panel">Panel · Python</Tab><Tab value="panelDocument">Panel · JSON</Tab><Tab value="originalBench">Original bench · JSON</Tab><Tab value="bench">Current draft · JSON</Tab></TabList>
   <textarea className="project-source-code" aria-label={file==='panel'?'Validated panel Python':file==='panelDocument'?'Validated panel JSON':file==='originalBench'?'Validated original bench JSON':'Current bench JSON'} readOnly spellCheck={false} value={text}/>
   <p className="editor-hint">SHA-256 · Python {portable.panelSha256} · Panel JSON {portable.panelDefinitionSha256} · Original bench {portable.benchSha256}</p>
  </>:configured?<>
   <p className="editor-hint">Current configured bench draft. Open a portable project to inspect its validated source files.</p>
   <textarea className="project-source-code" aria-label="Current bench JSON" readOnly spellCheck={false} value={JSON.stringify(project,null,2)}/>
  </>:<>
   <p className="editor-hint">{file==='folder'?'Original Python files · linked locally; run definitions remain frozen.':file==='import'?'Preview the JSON produced by the Python generator, then apply it to the draft.':'Current draft · generated source. Edit your Python files externally, then import their generated JSON.'}</p>
   <TabList selectedValue={file} onTabSelect={(_,data)=>setFile(String(data.value))} aria-label="Configuration file"><Tab value="folder">Workspace folder</Tab><Tab value="config">Setup · Python</Tab><Tab value="panel">Panel · Python</Tab><Tab value="bench">Bench · JSON</Tab><Tab value="import">Import JSON</Tab></TabList>
   {file==='folder'?<SourceFolder store={store} disabled={disabled}/>:file==='import'?<><WorkspaceImport store={store} disabled={disabled} onApplied={onApplied}/>{disabled&&<p className="editor-hint">Import is paused while a run or project operation is active.</p>}</>:<>
    <textarea className="project-source-code" aria-label={file==='bench'?'Bench JSON':file==='panel'?'panels/main.py':'config/workspace.py'} readOnly spellCheck={false} value={text}/>
    {file==='bench'?<p className="editor-hint">Topology, gateway binding and panel are saved together. Live connection and Arm state are never saved in this document.</p>:<details className="source-instructions"><summary>Edit and import Python</summary><p>Start with <code>examples/motor-workspace/servo/</code>, or save these exports under <code>config/workspace.py</code> and <code>panels/main.py</code> in your own directory. From the repository root:</p><pre>python3 examples/motor-workspace/generate.py --workspace YOUR_DIRECTORY --output NEW_FILE.json</pre><p>On Windows, use <code>python</code> in place of <code>python3</code>.</p><p>Run only trusted Python. Choose a new output filename after each edit; generation refuses overwrites. Select <b>Import JSON</b> here to review the result. The original Python is not stored in the bench. Imports currently support on-demand version 2; disable the virtual cycle before exporting for this round-trip.</p></details>}
   </>}
  </>}
 </DialogContent><DialogActions><Button appearance={file==='import'?'secondary':'primary'} onClick={onClose}>{file==='import'?'Cancel':'Done'}</Button></DialogActions></DialogBody></DialogSurface></Dialog>;
}
