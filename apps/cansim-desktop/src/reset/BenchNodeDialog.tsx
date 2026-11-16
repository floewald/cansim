import {useState} from 'react';
import {Button,Dialog,DialogActions,DialogBody,DialogContent,DialogSurface,DialogTitle,Field,Input,Select} from '@fluentui/react-components';
import type {BenchNode,BenchProject,ProjectStore} from './project';
import {placeBenchNode} from './benchLayout';

function defaultCanId(project:BenchProject) {
  let id=0x300;
  while(project.nodes?.some(n=>n.message?.can_id===id))id++;
  return id;
}
function parseMessage(id:string,bytes:string,fd=false) {
  if(!/^(?:0x)?[0-9a-f]{1,3}$/i.test(id.trim()))
    throw Error('Enter a standard CAN ID in hexadecimal, for example 0x300.');
  const tokens=bytes.trim()?bytes.trim().split(/\s+/):[];
  if(tokens.some(b=>!(/^[0-9a-f]{2}$/i).test(b))||!(fd?[0,1,2,3,4,5,6,7,8,12,16,20,24,32,48,64].includes(tokens.length):tokens.length<=8))
    throw Error(fd?'Enter 0–8, 12, 16, 20, 24, 32, 48 or 64 two-digit hex bytes.':'Enter up to eight two-digit hex bytes separated by spaces, or leave the payload empty.');
  return {can_id:parseInt(id,16),data:tokens.map(b=>parseInt(b,16))};
}

export function BenchNodeDialog({project,node,store,disabled,onCancel,onApplied}:{
  project:BenchProject;node:BenchNode|null;store:ProjectStore;disabled:boolean;onCancel:()=>void;onApplied:(id:string)=>void;
}) {
  const [id]=useState(()=>node?.id??'node-'+Array.from(crypto.getRandomValues(new Uint32Array(2)),n=>n.toString(16).padStart(8,'0')).join(''));
  const [name,setName]=useState(node?.name??'');
  const [behavior,setBehavior]=useState<string>(node?.behavior?.kind??(node&&!node.message?'monitor':'on_demand'));
  const [canId,setCanId]=useState('0x'+(node?.message?.can_id??defaultCanId(project)).toString(16).toUpperCase());
  const [data,setData]=useState(node?.message?node.message.data.map(b=>b.toString(16).padStart(2,'0').toUpperCase()).join(' '):'01');
  const [format,setFormat]=useState(node?.message?.fd?'fd':'classic');
  const [brs,setBrs]=useState(node?.message?.fd?.bit_rate_switch?'true':'false'),[esi,setEsi]=useState(node?.message?.fd?.error_state_indicator?'true':'false');
  const [period,setPeriod]=useState(node?.behavior?.kind==='periodic'?String(node.behavior.period_ms):'100');
  const [trigger,setTrigger]=useState((node?.behavior?.kind==='receive'||node?.behavior?.kind==='receive_fd'||node?.behavior?.kind==='authenticated_receive')?'0x'+node.behavior.trigger_can_id.toString(16).toUpperCase():'0x300');
  const [error,setError]=useState<string|null>(null);
  const busy=store.state.busy;
  async function apply() {
    if(disabled||busy)return;
    try {
      if(behavior==='periodic'&&(!/^\d+$/.test(period)||!Number.isSafeInteger(Number(period))||Number(period)<1))throw Error('Enter a positive period in milliseconds.');
      const nodeBehavior = behavior==='periodic'?{kind:'periodic' as const,period_ms:Number(period)}:behavior==='receive'||behavior==='receive_fd'?{kind:behavior as 'receive'|'receive_fd',trigger_can_id:parseMessage(trigger,'').can_id}:behavior==='authenticated_receive'?{kind:'authenticated_receive' as const,trigger_can_id:parseMessage(trigger,'').can_id}:behavior==='monitor'?{kind:'monitor' as const}:{kind:'on_demand' as const};
      if(format==='fd'&&(project.version!==4||project.can_mode!=='fd'))throw Error('Select CAN FD network mode first.');
      if(behavior==='authenticated_receive'&&format==='fd')throw Error('Authenticated receiver replies must use Classic CAN.');
      const message=parseMessage(canId,data,format==='fd');
      const updated={id,name,message:behavior==='monitor'?null:format==='fd'?{...message,fd:{bit_rate_switch:brs==='true',error_state_indicator:esi==='true'}}:message,behavior:nodeBehavior};
      // Upgrade all legacy nodes together; v3 requires an explicit behavior.
      const existing=(project.nodes??[]).map(n=>({...n,behavior:n.behavior??(n.message?{kind:'on_demand' as const}:{kind:'monitor' as const})}));
      const next={...project,version:project.version===4?4:3,nodes:node
        ? existing.map(n=>n.id===id?updated:n)
        : [...existing,updated],
        placement:node?project.placement:[...project.placement,placeBenchNode(id,project.placement)]
      } as BenchProject;
      if(await store.commit(next))onApplied(id);
      else setError(store.state.error);
    } catch(e){setError(e instanceof Error?e.message:String(e));}
  }
  return <Dialog open onOpenChange={(_,v)=>{if(!v.open&&!busy)onCancel();}}><DialogSurface><DialogBody>
    <DialogTitle>{node?'Edit node':'Add node'}</DialogTitle>
    <DialogContent className="bench-node-form">
      <div className="node-network-label"><i className="can-key"/><strong>{project.network}</strong><span>{project.version===4&&project.can_mode==='fd'?'CAN FD':'Classic CAN'}</span></div>
      <Field label="Node name"><Input value={name} maxLength={120} placeholder="Telemetry ECU" disabled={disabled} onChange={(_,v)=>setName(v.value)}/></Field>
      <Field label="Behavior"><Select value={behavior} disabled={disabled} onChange={(_,v)=>setBehavior(v.value)}>
        <option value="on_demand">On demand</option><option value="periodic">Periodic</option><option value="receive">Respond to CAN ID</option>{project.version===4&&project.can_mode==='fd'&&<option value="receive_fd">Respond to CAN FD ID</option>}<option value="monitor">Listen only</option>{behavior==='authenticated_receive'&&<option value="authenticated_receive">Authenticated receiver · demo</option>}
      </Select></Field>
      {behavior!=='monitor'&&<>
        {project.version===4&&project.can_mode==='fd'&&<Field label="Frame format"><Select value={format} disabled={disabled} onChange={(_,v)=>setFormat(v.value)}><option value="classic">Classic</option><option value="fd">CAN FD</option></Select></Field>}
        {format==='fd'&&<><Field label="Bit rate switch"><Select value={brs} onChange={(_,v)=>setBrs(v.value)}><option value="false">Off</option><option value="true">On</option></Select></Field><Field label="Error state indicator"><Select value={esi} onChange={(_,v)=>setEsi(v.value)}><option value="false">Off</option><option value="true">On</option></Select></Field></>}
        <Field label="CAN ID (hex)"><Input value={canId} maxLength={6} disabled={disabled} onChange={(_,v)=>setCanId(v.value)}/></Field>
        <Field label="Data bytes (hex)" hint={format==='fd'?'0–8, 12, 16, 20, 24, 32, 48 or 64 bytes':'0–8 bytes, separated by spaces'}><Input value={data} maxLength={191} placeholder="01 A0" disabled={disabled} onChange={(_,v)=>setData(v.value)}/></Field>
      </>}
      {behavior==='periodic'&&<Field label="Period (ms)"><Input value={period} disabled={disabled} onChange={(_,v)=>setPeriod(v.value)}/></Field>}
      {(behavior==='receive'||behavior==='receive_fd'||behavior==='authenticated_receive')&&<Field label="Trigger CAN ID (hex)"><Input value={trigger} disabled={disabled} onChange={(_,v)=>setTrigger(v.value)}/></Field>}
      <p className="editor-hint">These settings apply to the virtual run on {project.network}.</p>
      {error&&<p className="editor-error" role="alert">{error}</p>}
    </DialogContent>
    <DialogActions><Button disabled={busy} onClick={onCancel}>Cancel</Button><Button appearance="primary" disabled={disabled||busy||!name.trim()} onClick={()=>void apply()}>{node?'Apply changes':'Add to bench'}</Button></DialogActions>
  </DialogBody></DialogSurface></Dialog>;
}
