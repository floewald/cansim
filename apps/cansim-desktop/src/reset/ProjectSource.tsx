import {useState} from 'react';
import {Button,Dialog,DialogActions,DialogBody,DialogContent,DialogSurface,DialogTitle,Tab,TabList} from '@fluentui/react-components';
import type {BenchProject} from './project';
import {projectPython} from './pythonSource';

export function ProjectSource({project,onClose}:{project:BenchProject;onClose:()=>void}) {
 const [file,setFile]=useState('config');
 let source:{config:string;panel:string}|null=null,error:string|null=null;
 try {source=projectPython(project);}catch(e){error=String(e);}
 const text=file==='bench'?JSON.stringify(project,null,2):source?.[file==='panel'?'panel':'config']??error??'';
 return <Dialog open onOpenChange={(_,data)=>{if(!data.open)onClose();}}><DialogSurface className="project-source-dialog"><DialogBody><DialogTitle>Project source · {project.name}</DialogTitle><DialogContent>
  <p className="editor-hint">Current draft · read-only export. Viewing this code does not execute it or change the running measurement.</p>
  <TabList selectedValue={file} onTabSelect={(_,data)=>setFile(String(data.value))} aria-label="Configuration file"><Tab value="config">Setup · Python</Tab><Tab value="panel">Panel · Python</Tab><Tab value="bench">Bench · JSON</Tab></TabList>
  <textarea className="project-source-code" aria-label={file==='bench'?'Bench JSON':file==='panel'?'panels/main.py':'config/workspace.py'} readOnly spellCheck={false} value={text}/>
  {file==='bench'?<p className="editor-hint">Topology, gateway binding and panel are saved together. Live connection and Arm state are never saved in this document.</p>:<details className="source-instructions"><summary>Use these Python files</summary><p>Save the two files under <code>config/workspace.py</code> and <code>panels/main.py</code> in a new directory. From the repository root:</p><pre>python3 examples/motor-workspace/generate.py --workspace YOUR_DIRECTORY --output NEW_FILE.json</pre><p>The existing generator creates a virtual workspace from trusted Python. The bench topology and gateway remain in Bench JSON. Importing edited Python back into this trial is not implemented.</p></details>}
 </DialogContent><DialogActions><Button appearance="primary" onClick={onClose}>Done</Button></DialogActions></DialogBody></DialogSurface></Dialog>;
}
