import { useEffect, useRef, useState } from 'react';
import { invoke } from './desktopBridge';

type Network = { id: string; protocol: 'can'; fd_enabled: boolean };
type Port = { id: string; protocol: 'can' };
type Participant = { id: string; ports: Port[] };
type Connection = { participant_id: string; port_id: string; network_id: string };
type Binding = { controller_participant: string; controller_port: string; motor_participant: string; motor_port: string; target_ticks: number | string };
type Project = { version: number; kind: string; profile: string; topology: {version: number; project_id: string; revision: string; name: string; mode: string; networks: Network[]; participants: Participant[]; connections: Connection[]}; bindings: Binding[] };
type Report = { project: {name: string; project_id: string; revision: string; networks: {id: string; fd_enabled: boolean}[]; participants: {id: string; ports: {id: string}[]}[]; connections: Connection[]}; profile: string; status_period_ms: number; at_ns: string; bindings: Binding[]; motors: {network_id: string; motor_participant: string; position_ticks: number}[]; observations: {sequence: string; at_ns: string; network_id: string; source_participant: string; source_port: string; identifier: number; identifier_format: string; frame_form: string; data: number[]}[] };
const portKey = (participant: string, port: string) => JSON.stringify([participant, port]);

export function VirtualMotorProject({onStatusChange}: {onStatusChange?: (status: string | null) => void}) {
  const [draft, setDraft] = useState<Project | null>(null);
  const [validated, setValidated] = useState<string | null>(null);
  const [savePath, setSavePath] = useState('');
  const [openPath, setOpenPath] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [result, setResult] = useState<{report: Report; earlier: boolean} | null>(null);
  const generation = useRef(0), saveGeneration = useRef(0), openGeneration = useRef(0), pending = useRef(false), mounted = useRef(false);
  // Handlers belong to one rendered draft and destination; queued older handlers cannot submit them.
  const renderGeneration = generation.current, renderSaveGeneration = saveGeneration.current, renderOpenGeneration = openGeneration.current;
  useEffect(() => { mounted.current = true; return () => {mounted.current = false; generation.current++;}; }, []);
  useEffect(() => {onStatusChange?.(busy ? 'Virtual project: running' : error ? `Virtual project: ${error}` : null);}, [busy, error, onStatusChange]);

  function edit(update: (value: Project) => void) {
    generation.current++; setValidated(null); setError(null); setNotice(null);
    setDraft(value => {if (!value) return value; const next = JSON.parse(JSON.stringify(value)) as Project; update(next); return next;});
    setResult(value => value ? {...value, earlier:true} : null);
  }
  function document(): string {
    if (!draft) throw Error('Load a project first');
    const copy = JSON.parse(JSON.stringify(draft)) as Project;
    for (const binding of copy.bindings) {
      const value = String(binding.target_ticks);
      if (!/^(0|[1-9][0-9]*)$/.test(value) || Number(value) > 1000) throw Error('Target must be whole ticks from 0 to 1000');
      binding.target_ticks = Number(value);
    }
    return JSON.stringify(copy);
  }
  async function work(kind: 'example' | 'open' | 'validate' | 'save' | 'run') {
    if (pending.current || renderGeneration !== generation.current || (kind === 'save' && renderSaveGeneration !== saveGeneration.current) || (kind === 'open' && renderOpenGeneration !== openGeneration.current)) return;
    let input: string | null = null;
    try {
      if (kind === 'validate') input = document();
      if (kind === 'save' || kind === 'run') { if (!validated) return; input = validated; }
    } catch (reason) { setError(String(reason)); return; }
    const epoch = generation.current, destinationEpoch = saveGeneration.current, sourceEpoch = openGeneration.current, path = kind === 'save' ? savePath : openPath;
    pending.current = true; setBusy(true); setError(null); setNotice(null);
    try {
      if (kind === 'example' || kind === 'open' || kind === 'validate') {
        const json = await invoke<string>(kind === 'open' ? 'open_virtual_motor_project' : 'inspect_virtual_motor_project', kind === 'open' ? {path} : {document:input});
        if (!mounted.current || epoch !== generation.current || (kind === 'open' && sourceEpoch !== openGeneration.current)) return;
        const next = JSON.parse(json) as Project;
        generation.current++; setDraft(next); setValidated(json); setResult(null);
        setNotice(kind === 'open' ? `Opened and validated ${path}.` : 'Project validated.');
      } else if (kind === 'save') {
        const saved = await invoke<string>('save_new_virtual_motor_project', {document:input, path});
        if (mounted.current) setNotice(epoch === generation.current && destinationEpoch === saveGeneration.current ? `Saved new project: ${saved}` : `Saved earlier validated project: ${saved}; the draft or destination has since changed.`);
      } else {
        const report = await invoke<Report>('execute_virtual_motor_project', {document:input});
        if (mounted.current) setResult({report, earlier:epoch !== generation.current});
      }
    } catch (reason) {
      if (mounted.current && ((epoch === generation.current && (kind !== 'open' || sourceEpoch === openGeneration.current)) || kind === 'save')) {
        // A failed write may have created a partial file, even if the draft changed.
        setError(kind === 'save' ? `Save to ${path}: ${String(reason)}` : String(reason));
      }
    }
    finally {pending.current = false; if (mounted.current) setBusy(false);}
  }
  const topology = draft?.topology;
  const ports = topology?.participants.flatMap(p => p.ports.map(port => ({participant:p.id, port:port.id}))) ?? [];
  return <section aria-label="Configurable virtual motor project">
    <h3>Configure virtual motor project</h3>
    <p>Connect virtual CAN ports and assign motor fixtures. This separate, finite simulation sends one command per fixture and advances 100 ms. It does not change the active workspace, record, use hardware, or simulate LIN or CAN FD behavior. Model position is not physical feedback.</p>
    <button onClick={() => void work('example')} disabled={busy}>Load two-motor project example</button>{' '}
    <label>Open project file path<input aria-label="Open project file path" value={openPath} onChange={event => {openGeneration.current++; setOpenPath(event.target.value);}} placeholder="Absolute path to saved project" /></label>{' '}
    <button onClick={() => void work('open')} disabled={busy || !openPath.trim()}>Open saved project</button>
    {busy && <p role="status">Processing virtual project…</p>}{error && <p role="alert" className="error">Virtual project: {error}</p>}{notice && <p role="status">{notice}</p>}
    {draft && topology && <>
      <div className="filters"><label>Project name<input aria-label="Project name" value={topology.name} onChange={event => edit(p => {p.topology.name = event.target.value;})}/></label>
      <label>Project ID<input aria-label="Project ID" value={topology.project_id} onChange={event => edit(p => {p.topology.project_id = event.target.value;})}/></label>
      <label>Revision<input aria-label="Project revision" value={topology.revision} onChange={event => edit(p => {p.topology.revision = event.target.value;})}/></label></div>
      <p>Revision is an authored label, not a content identity. All ports must connect to a virtual CAN network.</p>
      <h4>Virtual CAN networks</h4>
      {topology.networks.map((network, i) => <div className="filters" key={i}><label>Network {i+1} ID<input aria-label={`Network ${i+1} ID`} value={network.id} onChange={event => edit(p => {const old = p.topology.networks[i].id, next = event.target.value; p.topology.networks[i].id = next; p.topology.connections.forEach(c => {if(c.network_id === old) c.network_id = next;});})}/></label>
        <label>FD permitted in topology<input type="checkbox" checked={network.fd_enabled} onChange={event => edit(p => {p.topology.networks[i].fd_enabled = event.target.checked;})}/></label>
        <button onClick={() => edit(p => {p.topology.networks.splice(i,1);})}>Remove network {i+1}</button></div>)}
      <button onClick={() => edit(p => {p.topology.networks.push({id:`can_${p.topology.networks.length+1}`,protocol:'can',fd_enabled:false});})} disabled={topology.networks.length >= 16}>Add network</button>
      <h4>Participants and CAN ports</h4>
      {topology.participants.map((participant, i) => <div key={i}><div className="filters"><label>Participant {i+1} ID<input aria-label={`Participant ${i+1} ID`} value={participant.id} onChange={event => edit(p => {const old = p.topology.participants[i].id, next = event.target.value; p.topology.participants[i].id = next; p.topology.connections.forEach(c=>{if(c.participant_id===old)c.participant_id=next;}); p.bindings.forEach(b=>{if(b.controller_participant===old)b.controller_participant=next;if(b.motor_participant===old)b.motor_participant=next;});})}/></label>
        <button onClick={() => edit(p => {const id=p.topology.participants[i].id;p.topology.participants.splice(i,1);p.topology.connections=p.topology.connections.filter(c=>c.participant_id!==id);})}>Remove participant {i+1}</button></div>
        {participant.ports.map((port,j) => {const connection=topology.connections.find(c=>c.participant_id===participant.id && c.port_id===port.id); return <div className="filters" key={j}><label>Port {i+1}.{j+1} ID<input aria-label={`Port ${i+1}.${j+1} ID`} value={port.id} onChange={event => edit(p=>{const id=p.topology.participants[i].id, old=p.topology.participants[i].ports[j].id, next=event.target.value;p.topology.participants[i].ports[j].id=next;p.topology.connections.forEach(c=>{if(c.participant_id===id&&c.port_id===old)c.port_id=next;});p.bindings.forEach(b=>{if(b.controller_participant===id&&b.controller_port===old)b.controller_port=next;if(b.motor_participant===id&&b.motor_port===old)b.motor_port=next;});})}/></label>
          <label>Connected network<select aria-label={`Port ${i+1}.${j+1} network`} value={connection?.network_id ?? ''} onChange={event=>edit(p=>{const c=p.topology.connections.find(c=>c.participant_id===participant.id&&c.port_id===port.id); if(c)c.network_id=event.target.value;})}><option value="">Choose network</option>{topology.networks.map((n,k)=><option key={k} value={n.id}>{n.id}</option>)}</select></label>
          <button onClick={()=>edit(p=>{p.topology.participants[i].ports.splice(j,1);p.topology.connections=p.topology.connections.filter(c=>!(c.participant_id===participant.id&&c.port_id===port.id));})}>Remove port {i+1}.{j+1}</button></div>;})}
        <button onClick={()=>edit(p=>{const pt=`can_${p.topology.participants[i].ports.length+1}`;p.topology.participants[i].ports.push({id:pt,protocol:'can'});p.topology.connections.push({participant_id:participant.id,port_id:pt,network_id:p.topology.networks[0]?.id ?? ''});})} disabled={participant.ports.length >= 4}>Add port to participant {i+1}</button></div>)}
      <button onClick={()=>edit(p=>{const id=`participant_${p.topology.participants.length+1}`;p.topology.participants.push({id,ports:[{id:'can',protocol:'can'}]});p.topology.connections.push({participant_id:id,port_id:'can',network_id:p.topology.networks[0]?.id ?? ''});})} disabled={topology.participants.length >= 32}>Add participant</button>
      <h4>Motor fixture bindings</h4><p>One fixture per network; its controller and motor must use different ports on that network. FD permission does not make this fixture use CAN FD.</p>
      {draft.bindings.map((binding,i)=><div className="filters" key={i}>{(['controller','motor'] as const).map(role=><label key={role}>{role === 'controller' ? 'Controller' : 'Motor'} port<select aria-label={`${role === 'controller' ? 'Controller' : 'Motor'} ${i+1} port`} value={portKey(binding[`${role}_participant`],binding[`${role}_port`])} onChange={event=>edit(p=>{const [participant,port]=event.target.value ? JSON.parse(event.target.value) as string[] : ['', ''];p.bindings[i][`${role}_participant`]=participant;p.bindings[i][`${role}_port`]=port;})}><option value="">Choose port</option>{ports.map((p,k)=><option key={k} value={portKey(p.participant,p.port)}>{p.participant}/{p.port}</option>)}</select></label>)}
        <label>Target {i+1} ticks<input aria-label={`Target ${i+1} ticks`} type="number" min="0" max="1000" step="1" value={binding.target_ticks} onChange={event=>edit(p=>{p.bindings[i].target_ticks=event.target.value;})}/></label>
        <button onClick={()=>edit(p=>{p.bindings.splice(i,1);})}>Remove binding {i+1}</button></div>)}
      <button onClick={()=>edit(p=>{p.bindings.push({controller_participant:'',controller_port:'',motor_participant:'',motor_port:'',target_ticks:0});})} disabled={draft.bindings.length >= 8}>Add motor fixture</button>
      <div className="filters"><button onClick={()=>void work('validate')} disabled={busy}>Validate project</button><button onClick={()=>void work('run')} disabled={busy || !validated}>Run validated project</button>
        <label>New project file path<input aria-label="New project file path" value={savePath} onChange={event=>{saveGeneration.current++;setSavePath(event.target.value);}} placeholder="Absolute path to a new file"/></label><button onClick={()=>void work('save')} disabled={busy || !validated || !savePath.trim()}>Save new project</button></div>
      <p>Saving creates a new file only. Existing files are not replaced. Validate again after editing.</p>
    </>}
    {result && <div aria-label="Configurable virtual motor results"><h4>{result.earlier ? 'Results from an earlier validated draft' : 'Results from validated project'}</h4><p>{result.report.project.name} · {result.report.project.project_id} · revision {result.report.project.revision} · {result.report.profile} · {result.report.status_period_ms} ms status period · {result.report.at_ns} ns virtual time</p>
      <ul>{result.report.motors.map(m=>{const b=result.report.bindings.find(x=>x.motor_participant===m.motor_participant && result.report.project.connections.some(c=>c.participant_id===x.motor_participant && c.port_id===x.motor_port && c.network_id===m.network_id));return <li key={`${m.network_id}:${m.motor_participant}`}>{m.network_id} · {m.motor_participant} · target {b?.target_ticks ?? 'unavailable'} ticks · model position {m.position_ticks} ticks</li>;})}</ul>
      <details><summary>Frozen setup used for this run</summary>
        <p>Networks: {result.report.project.networks.map(n => `${n.id}${n.fd_enabled ? ' (FD allowed in topology)' : ''}`).join(', ')}</p>
        <p>Ports: {result.report.project.connections.map(c => `${c.participant_id}/${c.port_id} → ${c.network_id}`).join(', ')}</p>
        <p>Fixtures: {result.report.bindings.map(b => `${b.controller_participant}/${b.controller_port} → ${b.motor_participant}/${b.motor_port}, target ${b.target_ticks} ticks`).join('; ')}</p>
      </details>
      <h5>Original virtual observations</h5><ul>{result.report.observations.map(o=><li key={o.sequence}>#{o.sequence} · {o.at_ns} ns · {o.network_id} · {o.source_participant}/{o.source_port} · {o.identifier_format} · {o.frame_form} · 0x{o.identifier.toString(16).toUpperCase()} · {o.data.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</li>)}</ul></div>}
  </section>;
}
