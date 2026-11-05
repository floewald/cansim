import {useState} from 'react';
import {Button,Dialog,DialogActions,DialogBody,DialogContent,DialogSurface,DialogTitle,Tab,TabList} from '@fluentui/react-components';
import {type BenchProject,type ProjectStore} from './project';
import {projectPython} from './pythonSource';
import {SourceFolder} from './SourceFolder';
import {WorkspaceImport} from './WorkspaceImport';

export function ProjectSource({project,store,disabled,onClose,onApplied}:{project:BenchProject;store:ProjectStore;disabled:boolean;onClose:()=>void;onApplied:()=>void}) {
 const [file,setFile]=useState('folder');
 let source:{config:string;panel:string}|null=null,error:string|null=null;
 try {source=projectPython(project);}catch(e){error=String(e);}
 const text=file==='bench'?JSON.stringify(project,null,2):source?.[file==='panel'?'panel':'config']??error??'';
 return <Dialog open onOpenChange={(_,data)=>{if(!data.open)onClose();}}><DialogSurface className="project-source-dialog"><DialogBody><DialogTitle>Project source · {project.name}</DialogTitle><DialogContent>
  <p className="editor-hint">{file==='folder'?'Original Python files · linked locally; run definitions remain frozen.':file==='import'?'Preview the JSON produced by the Python generator, then apply it to the draft.':'Current draft · generated source. Edit your Python files externally, then import their generated JSON.'}</p>
  <TabList selectedValue={file} onTabSelect={(_,data)=>setFile(String(data.value))} aria-label="Configuration file"><Tab value="folder">Workspace folder</Tab><Tab value="config">Setup · Python</Tab><Tab value="panel">Panel · Python</Tab><Tab value="bench">Bench · JSON</Tab><Tab value="import">Import JSON</Tab></TabList>
  {file==='folder'?<SourceFolder store={store} disabled={disabled}/>:file==='import'?<><WorkspaceImport store={store} disabled={disabled} onApplied={onApplied}/>{disabled&&<p className="editor-hint">Import is paused while a run or project operation is active.</p>}</>:<>
  <textarea className="project-source-code" aria-label={file==='bench'?'Bench JSON':file==='panel'?'panels/main.py':'config/workspace.py'} readOnly spellCheck={false} value={text}/>
  {file==='bench'?<p className="editor-hint">Topology, gateway binding and panel are saved together. Live connection and Arm state are never saved in this document.</p>:<details className="source-instructions"><summary>Edit and import Python</summary><p>Start with <code>examples/motor-workspace/servo/</code>, or save these exports under <code>config/workspace.py</code> and <code>panels/main.py</code> in your own directory. From the repository root:</p><pre>python3 examples/motor-workspace/generate.py --workspace YOUR_DIRECTORY --output NEW_FILE.json</pre><p>Run only trusted Python. Choose a new output filename after each edit; generation refuses overwrites. Select <b>Import JSON</b> here to review the result. The original Python is not stored in the bench. Imports currently support on-demand version 2; disable the virtual cycle before exporting for this round-trip.</p></details>}
  </>}
 </DialogContent><DialogActions><Button appearance={file==='import'?'secondary':'primary'} onClick={onClose}>{file==='import'?'Cancel':'Done'}</Button></DialogActions></DialogBody></DialogSurface></Dialog>;
}
