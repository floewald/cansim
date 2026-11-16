import { useState } from 'react';
import { Button, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Field, Input, Select } from '@fluentui/react-components';
import { invoke } from '../desktopBridge';
import type { BenchNetworkCheck, BenchProject, ProjectStore } from './project';
import {BenchTopology} from './BenchTopology';
import {NetworkCheckResult} from './NetworkCheckResult';
import {arrangeBench} from './benchLayout';

export type InterfaceCandidate={endpoint:string;usb?:{product?:string|null;serialNumber?:string|null}|null};
export function InterfaceCandidates({candidates,endpoint,onSelect}:{candidates:InterfaceCandidate[];endpoint:string;onSelect:(endpoint:string)=>void}) {
  return <div className="wizard-candidates" aria-label="Available serial interfaces">{candidates.map(c=><Button key={c.endpoint} aria-pressed={endpoint===c.endpoint} appearance={endpoint===c.endpoint?'primary':'secondary'} onClick={()=>onSelect(c.endpoint)}><span>{c.usb?.product??'Serial interface'}</span><small>{c.endpoint}</small></Button>)}</div>;
}
export function BenchCommands({store,disabled,onAdd,onGateway,onRun}:{
  store:ProjectStore;disabled:boolean;onAdd:()=>void;onGateway:()=>void;onRun:()=>void;
}) {
  const {draft,checkingNetwork}=store.state;
  return <><Button disabled={disabled||!store.dirty} onClick={()=>void store.save()}>Save project</Button>
    <span className="reset-command-divider"/>
    <Button appearance="primary" onClick={onAdd} title={(draft.nodes?.length??0)>=8?'This bench has all eight additional nodes.':undefined} disabled={disabled||(draft.nodes?.length??0)>=8}>Add node</Button>
    <Button disabled={disabled||draft.version===4} onClick={onGateway}>{draft.gateway?'Edit gateway':'Add gateway'}</Button>
    <span className="reset-command-divider"/>
    {draft.version<3&&<Button disabled={disabled} onClick={()=>void store.checkNetwork()}>{checkingNetwork?'Checking network…':'Check network · Virtual'}</Button>}
    <span className="reset-toolbar-spacer"/><Button onClick={onRun}>Go to Run →</Button></>;
}
export function BenchEditor({project,store,disabled,selected,onSelect,onEditNode,onGateway}:{
  project:BenchProject;store:ProjectStore;disabled:boolean;selected:string|null;onSelect:(id:string|null)=>void;onEditNode:(id:string)=>void;onGateway:()=>void;
}) {
  const [hiddenReport,setHiddenReport]=useState<BenchNetworkCheck|null>(null);
  const report=store.state.networkCheck;
  const showReport=report&&hiddenReport!==report;
  function selectTile(id:string|null){setHiddenReport(report);onSelect(id);}
  const node=project.nodes?.find(n=>n.id===selected);
  const bench=!node&&selected!=='controller'&&selected!=='gateway'&&selected!=='ecu';
  async function removeNode() {
    if(disabled||!node||project.version===1)return;
    const next={...project,nodes:project.nodes.filter(n=>n.id!==node.id),placement:project.placement.filter(p=>p.id!==node.id)};
    if(await store.commit(next))onSelect(null);
  }
  return <div className={showReport?"bench-editor showing-check":"bench-editor"}><section className="bench-canvas" aria-label="Test bench topology">
    <div className="editor-canvas-heading"><div><h2>{project.name}</h2><span>{project.version===4?'Configured nodes · Virtual '+(project.can_mode==='fd'?'CAN FD':'Classic CAN'):project.nodes?.length?'Configured nodes · Virtual Classic CAN':'Classic CAN · motor-target-v1'}</span></div>
      <Button appearance="subtle" disabled={disabled} onClick={()=>void store.commit({...project,placement:arrangeBench((project.nodes??[]).map(n=>n.id))})}>Arrange</Button></div>
    <div className="bench-topology-scroll"><BenchTopology project={project} store={store} selected={selected} onSelect={selectTile} disabled={disabled} onGateway={onGateway}/></div>
    <div className="editor-canvas-foot"><span><i className="can-key"/>{project.network}</span><span>Drag or use arrow keys to move a node</span></div>
  </section>
  {showReport?<NetworkCheckResult project={project} report={report} onDismiss={()=>setHiddenReport(report)}/>:
    <aside className="editor-properties">{report&&<Button size="small" onClick={()=>setHiddenReport(null)}>Show check result</Button>}<div className="properties-title"><h3>{bench?'Bench':node?'CAN node':selected==='gateway'?'Gateway':selected==='ecu'?'Motor ECU':'Controller'}</h3>{!bench&&<Button size="small" appearance="subtle" onClick={()=>onSelect(null)}>Bench properties</Button>}</div>
      {bench?<><Field label="Project name"><Input value={project.name} maxLength={120} disabled={disabled} onChange={(_,v)=>store.edit(d=>{d.name=v.value;})}/></Field><Field label="Network"><Input value={project.network} maxLength={64} disabled={disabled} onChange={(_,v)=>store.edit(d=>{d.network=v.value;})}/></Field><Field label="Network mode"><Select value={project.version===4?project.can_mode:'classic'} disabled={disabled||!!project.gateway||!!project.virtual_cycle_ms||!project.nodes?.length} onChange={(_,v)=>{if(v.value==='fd'||project.version===4)void store.commit({...project,version:4,can_mode:v.value as 'classic'|'fd',nodes:(project.nodes??[]).map(n=>({...n,behavior:n.behavior??(n.message?{kind:'on_demand' as const}:{kind:'monitor' as const})})),gateway:null,virtual_cycle_ms:null} as BenchProject);}}><option value="classic">Classic CAN</option><option value="fd">CAN FD · virtual configured nodes</option></Select></Field>{(!!project.gateway||!!project.virtual_cycle_ms||!project.nodes?.length)&&<p className="editor-hint">FD mode requires configured nodes, no gateway and no virtual motor cycle.</p>}<dl className="property-facts"><div><dt>Protocol</dt><dd>{project.version===4&&project.can_mode==='fd'?'CAN FD':'Classic CAN'}</dd></div><div><dt>Profile</dt><dd>{project.nodes?.length?'Configured virtual network':'Motor fixture'}</dd></div></dl></>:node?<><h4 className="bench-property-name">{node.name}</h4><dl className="property-facts">
      <div><dt>Node ID</dt><dd><code>{node.id}</code></dd></div><div><dt>Network</dt><dd>{project.network}</dd></div>
      <div><dt>Behavior</dt><dd>{(node.behavior?.kind??(node.message?'on_demand':'monitor')).replaceAll('_',' ')}</dd></div>
      {node.message&&<><div><dt>Standard CAN ID</dt><dd>0x{node.message.can_id.toString(16).toUpperCase()}</dd></div><div><dt>Format</dt><dd>{node.message.fd?'CAN FD':'Classic CAN'}</dd></div>{node.message.fd&&<div><dt>FD flags</dt><dd>BRS {node.message.fd.bit_rate_switch?'on':'off'} · ESI {node.message.fd.error_state_indicator?'on':'off'}</dd></div>}<div><dt>Data (hex)</dt><dd><code>{node.message.data.length?node.message.data.map(b=>b.toString(16).padStart(2,'0').toUpperCase()).join(' '):'0 bytes'}</code></dd></div></>}
    </dl><Button disabled={disabled} onClick={()=>onEditNode(node.id)}>Edit node</Button><Button appearance="subtle" disabled={disabled} onClick={()=>void removeNode()}>Remove node</Button><p className="editor-hint">Runs on the virtual CAN network.</p></>:selected==='gateway'?<><span className="property-badge">{project.gateway?'Configured · not connected':'No physical interface'}</span><dl className="property-facts"><div><dt>Interface</dt><dd>ESP32 guarded v2</dd></div><div><dt>Endpoint</dt><dd>{project.gateway?.endpoint??'Not selected'}</dd></div><div><dt>Channel</dt><dd>CAN 0</dd></div></dl><Button appearance="primary" disabled={disabled} onClick={onGateway}>{project.gateway?'Edit gateway':'Add gateway'}</Button>{project.gateway&&<Button disabled={disabled} onClick={()=>store.edit(d=>{d.gateway=null;})}>Remove gateway</Button>}<p className="editor-hint">The gateway carries traffic between Cansim and the bus. It is separate from the motor ECU.</p></>:<><Field label="Name"><Input value={selected==='ecu'?project.ecu:project.controller} maxLength={120} disabled={disabled} onChange={(_,v)=>store.edit(d=>{d[selected==='ecu'?'ecu':'controller']=v.value;})}/></Field>
      {selected==='controller'?<><Field label="Virtual rest-bus cycle"><Select value={project.virtual_cycle_ms??'none'} disabled={disabled} onChange={(_,v)=>store.edit(d=>{d.virtual_cycle_ms=v.value==='none'?null:Number(v.value);})}><option value="none">Panel changes only</option>{[10,20,50,100,200,500,1000].map(n=><option key={n} value={n}>{n} ms</option>)}</Select></Field><dl className="property-facts"><div><dt>Command</dt><dd>0x100 · target ticks</dd></div><div><dt>Physical mode</dt><dd>One target per Arm</dd></div></dl><p className="editor-hint">The cycle runs on the virtual clock. Physical periodic transmission is not implemented in this profile.</p></>:<><dl className="property-facts"><div><dt>Status</dt><dd>0x101 · every 100 ms</dd></div><div><dt>Virtual</dt><dd>Simulated motor ECU</dd></div><div><dt>Physical</dt><dd>Connected motor ECU</dd></div></dl><p className="editor-hint">Reported model position is an ECU value, not a measurement of servo shaft angle.</p></>}</>}
    </aside>}</div>;
}

export function GatewayWizard({project,store,disabled,onClose}:{project:BenchProject;store:ProjectStore;disabled:boolean;onClose:()=>void}) {
  const [step,setStep]=useState(0),[endpoint,setEndpoint]=useState(project.gateway?.endpoint??''),[network,setNetwork]=useState(project.network);
  const [candidates,setCandidates]=useState<InterfaceCandidate[]>([]);
  const [busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
  async function scan(){if(busy)return;setBusy(true);setError(null);try{const result=await invoke<{candidates:typeof candidates}>('list_serial_device_candidates');setCandidates(result.candidates);}catch(e){setError(String(e));}finally{setBusy(false);}}
  async function finish(){if(busy||disabled)return;setBusy(true);const next=structuredClone(project);next.network=network;next.gateway={provider:'esp32-guarded-v2',endpoint,channel:0,nominal_bitrate_bps:500000};if(await store.commit(next))onClose();setBusy(false);}
  return <Dialog open onOpenChange={(_,d)=>{if(!d.open&&!busy)onClose();}}><DialogSurface className="gateway-dialog"><DialogBody><DialogTitle>{project.gateway?'Edit':'Add'} gateway</DialogTitle><DialogContent>
    <ol className="wizard-steps">{['Interface','Channel','Review'].map((name,i)=><li key={name} aria-current={step===i?'step':undefined}><b>{i+1}</b>{name}</li>)}</ol>
    <div className="wizard-body">{step===0?<><h3>ESP32 guarded v2</h3><p>Choose the gateway’s serial endpoint.</p><Field label="Serial endpoint"><Input value={endpoint} maxLength={256} placeholder="/dev/cu.usbserial-…" onChange={(_,v)=>setEndpoint(v.value)}/></Field><Button disabled={busy} onClick={()=>void scan()}>List connected interfaces</Button>{candidates.length>0&&<InterfaceCandidates candidates={candidates} endpoint={endpoint} onSelect={setEndpoint}/>}<p className="editor-hint">Listing does not open a port. Device labels do not verify gateway role or firmware.</p></>:step===1?<><Field label="Network name"><Input maxLength={64} value={network} onChange={(_,v)=>setNetwork(v.value)}/></Field><dl className="property-facts"><div><dt>Protocol</dt><dd>Classic CAN</dd></div><div><dt>Channel</dt><dd>0</dd></div><div><dt>Bit rate</dt><dd>500 kbit/s</dd></div></dl><p className="editor-hint">These are the supported settings of the guarded gateway profile.</p></>:<><h3>{network}</h3><dl className="property-facts"><div><dt>Gateway</dt><dd>ESP32 guarded v2</dd></div><div><dt>Endpoint</dt><dd>{endpoint}</dd></div><div><dt>CAN</dt><dd>Channel 0 · 500 kbit/s</dd></div></dl><p>Adding this gateway saves configuration in the project. Connect from Run when the bench is ready.</p></>}</div>
    {(error||store.state.error)&&<p role="alert" className="editor-error">{error??store.state.error}</p>}
  </DialogContent><DialogActions><Button disabled={busy} onClick={onClose}>Cancel</Button>{step>0&&<Button disabled={busy} onClick={()=>setStep(step-1)}>Back</Button>}<Button appearance="primary" disabled={disabled||busy||!endpoint.trim()||endpoint!==endpoint.trim()||!network.trim()} onClick={()=>step<2?setStep(step+1):void finish()}>{busy?'Working…':step===2?'Add to bench':'Next'}</Button></DialogActions></DialogBody></DialogSurface></Dialog>;
}
