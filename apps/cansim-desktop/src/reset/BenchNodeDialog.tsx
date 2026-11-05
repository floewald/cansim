import {useState} from 'react';
import {Button,Dialog,DialogActions,DialogBody,DialogContent,DialogSurface,DialogTitle,Field,Input,Select} from '@fluentui/react-components';
import type {BenchNode,BenchProject,ProjectStore} from './project';
import {placeBenchNode} from './benchLayout';

function defaultCanId(project:BenchProject) {
  let id=0x300;
  while(project.nodes?.some(n=>n.message?.can_id===id))id++;
  return id;
}
function parseMessage(id:string,bytes:string) {
  if(!/^(?:0x)?[0-9a-f]{1,3}$/i.test(id.trim()))
    throw Error('Enter a standard CAN ID in hexadecimal, for example 0x300.');
  const tokens=bytes.trim()?bytes.trim().split(/\s+/):[];
  if(tokens.length>8||tokens.some(b=>!(/^[0-9a-f]{2}$/i).test(b)))
    throw Error('Enter up to eight two-digit hex bytes separated by spaces, or leave the payload empty.');
  return {can_id:parseInt(id,16),data:tokens.map(b=>parseInt(b,16))};
}

export function BenchNodeDialog({project,node,store,disabled,onCancel,onApplied}:{
  project:BenchProject;node:BenchNode|null;store:ProjectStore;disabled:boolean;onCancel:()=>void;onApplied:(id:string)=>void;
}) {
  const [id]=useState(()=>node?.id??'node-'+Array.from(crypto.getRandomValues(new Uint32Array(2)),n=>n.toString(16).padStart(8,'0')).join(''));
  const [name,setName]=useState(node?.name??'');
  const [behavior,setBehavior]=useState(node&&!node.message?'listen':'publish');
  const [canId,setCanId]=useState('0x'+(node?.message?.can_id??defaultCanId(project)).toString(16).toUpperCase());
  const [data,setData]=useState(node?.message?node.message.data.map(b=>b.toString(16).padStart(2,'0').toUpperCase()).join(' '):'01');
  const [error,setError]=useState<string|null>(null);
  const busy=store.state.busy;
  async function apply() {
    if(disabled||busy)return;
    try {
      const updated={id,name,message:behavior==='publish'?parseMessage(canId,data):null};
      const next:BenchProject={...project,version:2,nodes:node
        ? (project.nodes??[]).map(n=>n.id===id?updated:n)
        : [...(project.nodes??[]),updated],
        placement:node?project.placement:[...project.placement,placeBenchNode(id,project.placement)]
      };
      if(await store.commit(next))onApplied(id);
      else setError(store.state.error);
    } catch(e){setError(e instanceof Error?e.message:String(e));}
  }
  return <Dialog open onOpenChange={(_,v)=>{if(!v.open&&!busy)onCancel();}}><DialogSurface><DialogBody>
    <DialogTitle>{node?'Edit node':'Add node'}</DialogTitle>
    <DialogContent className="bench-node-form">
      <div className="node-network-label"><i className="can-key"/><strong>{project.network}</strong><span>Classic CAN</span></div>
      <Field label="Node name"><Input value={name} maxLength={120} placeholder="Telemetry ECU" disabled={disabled} onChange={(_,v)=>setName(v.value)}/></Field>
      <Field label="Behavior"><Select value={behavior} disabled={disabled} onChange={(_,v)=>setBehavior(v.value)}>
        <option value="publish">Publish one frame</option><option value="listen">Listen only</option>
      </Select></Field>
      {behavior==='publish'&&<>
        <Field label="CAN ID (hex)"><Input value={canId} maxLength={6} disabled={disabled} onChange={(_,v)=>setCanId(v.value)}/></Field>
        <Field label="Data bytes (hex)" hint="0–8 bytes, separated by spaces"><Input value={data} maxLength={40} placeholder="01 A0" disabled={disabled} onChange={(_,v)=>setData(v.value)}/></Field>
      </>}
      <p className="editor-hint">This node participates only in the isolated virtual network check.</p>
      {error&&<p className="editor-error" role="alert">{error}</p>}
    </DialogContent>
    <DialogActions><Button disabled={busy} onClick={onCancel}>Cancel</Button><Button appearance="primary" disabled={disabled||busy||!name.trim()} onClick={()=>void apply()}>{node?'Apply changes':'Add to bench'}</Button></DialogActions>
  </DialogBody></DialogSurface></Dialog>;
}
