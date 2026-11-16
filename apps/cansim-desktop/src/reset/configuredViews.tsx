import {Button} from '@fluentui/react-components';
import type {ConfiguredDecision} from './configuredSession';
import type {RunContext} from './RunViews';

const hex = (data: number[]) => data.map(b => b.toString(16).padStart(2,'0').toUpperCase()).join(' ');
export const frameDetails = (o:{frame_form?:string;dlc?:number;fd_flags?:{bit_rate_switch:boolean;error_state_indicator:boolean}|null;data:number[]}) => o.frame_form==='fd_data'?`FD · DLC ${o.dlc} · BRS ${o.fd_flags?.bit_rate_switch?'on':'off'} · ESI ${o.fd_flags?.error_state_indicator?'on':'off'}`:`Classic · DLC ${o.dlc??o.data.length}`;
const identifier = (id:number) => '0x'+id.toString(16).toUpperCase();

export function configuredControls(c: RunContext) {
  const report = c.configured.report;
  const binding = report?.project;
  const panel = binding?.panel;
  const latest = binding?.signal_samples.at(-1);
  const disabled = !report?.running || c.configured.busy || c.configured.uncertain;
  const nodes = c.project?.nodes?.filter(n => n.message && (n.behavior?.kind ?? 'on_demand') === 'on_demand') ?? [];
  return <section className="run-panel"><div className="run-panel-heading"><h3>{panel?.title ?? 'CAN controls'}</h3></div>
    {!c.project && <p>Recovered virtual run. Stop it to load another project.</p>}
    <div className="run-panel-grid">{nodes.map(node =>
      <Button key={node.id} disabled={disabled} onClick={()=>void c.configuredSession.operate({kind:'send',nodeId:node.id})}>
        {panel?.control_node === node.id ? panel.control_label : node.name}
      </Button>)}
      {panel && <div className="run-widget value"><span>{panel.value_label}</span>
        {latest ? <button className="reset-link" onClick={()=>c.select(String(latest.sequence))}>{latest.label ?? latest.raw_value}</button> : <strong>—</strong>}
      </div>}
    </div>
    {c.project && !nodes.length && <p>Step the clock to run scheduled messages.</p>}
  </section>;
}

function decisionText(c: RunContext, d: ConfiguredDecision) {
  const name = c.project?.nodes?.find(n=>n.id===d.node_id)?.name ?? d.node_id;
  if (d.verdict==='accepted') return name+' · accepted';
  const prior = d.last_accepted_sequence === null ? '' : ' · last accepted #'+d.last_accepted_sequence;
  return name+' · '+d.verdict.replaceAll('_',' ')+prior;
}

export function configuredTrace(c: RunContext) {
  const report = c.configured.report;
  const byInput = new Map<number, ConfiguredDecision[]>();
  for (const decision of report?.decisions ?? []) {
    const group = byInput.get(decision.input_sequence);
    if (group) group.push(decision);
    else byInput.set(decision.input_sequence, [decision]);
  }
  return <section className="reset-nodes" aria-label="Virtual CAN trace"><h3>CAN trace</h3>
    {report?.observations.length ?
      <table className="configured-trace"><thead><tr><th>Frame</th><th>Time</th><th>Source</th><th>CAN ID</th><th>Form</th><th>Data</th><th>Receiver result</th></tr></thead>
        <tbody>{report.observations.map(o=><tr key={o.sequence} data-selected={c.selected===String(o.sequence)}>
          <td><button className="reset-link" aria-pressed={c.selected===String(o.sequence)} onClick={()=>c.select(String(o.sequence))}>#{o.sequence}</button></td>
          <td>{o.time_ns / 1e6} ms</td>
          <td>{c.project?.nodes?.find(n=>n.id===o.source)?.name ?? o.source}</td>
          <td>{identifier(o.can_id)}</td><td>{frameDetails(o)}</td><td><code>{hex(o.data)}</code></td>
          <td>{byInput.get(o.sequence)?.map(d=><span className={'receiver-verdict '+(d.verdict==='accepted'?'':'rejected')} key={d.node_id}>{decisionText(c,d)}</span>)}</td>
        </tr>)}</tbody></table> : <p>{report?'Send a message or step the clock to see traffic.':'Start the configured bench to see its traffic.'}</p>}
  </section>;
}

export function configuredNodes(c: RunContext) {
  const report = c.configured.report;
  return <section className="reset-nodes" aria-label="Latest node values">
    <div className="node-network"><strong>{report?.network ?? c.project?.network}</strong><span>{(c.project?.version===4&&c.project.can_mode==='fd')||report?.observations.some(o=>o.frame_form==='fd_data')?'CAN FD':'Classic CAN'} · virtual</span></div>
    {c.project?.nodes?.map(node => {
      const latest = report?.observations.filter(o=>o.source===node.id).at(-1);
      const sample = report?.project?.signal_samples.filter(s=>s.source===node.id).at(-1);
      const count = report?.receivers.find(r=>r.id===node.id)?.received;
      return <details className="node-entry" key={node.id}><summary>
        <strong>{node.name}</strong><span>{(node.behavior?.kind ?? (node.message?'on_demand':'monitor')).replaceAll('_',' ')}</span></summary>
        <p>{count === undefined ? 'Waiting for Start' : count+' frames received'}</p>
        {latest && <p><button className="reset-link" onClick={()=>c.select(String(latest.sequence))}>#{latest.sequence} · {identifier(latest.can_id)} · {frameDetails(latest)} · {hex(latest.data)}</button></p>}
        {sample && <p><button className="reset-link" onClick={()=>c.select(String(sample.sequence))}>{sample.message}.{sample.signal} · {sample.label ?? sample.raw_value}</button></p>}
      </details>;
    })}
  </section>;
}
