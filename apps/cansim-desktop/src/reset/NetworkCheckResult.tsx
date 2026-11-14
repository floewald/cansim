import {Button} from '@fluentui/react-components';
import type {BenchNetworkCheck,BenchProject} from './project';

export function NetworkCheckResult({project,report,onDismiss}:{
  project:BenchProject;report:BenchNetworkCheck;onDismiss:()=>void;
}) {
  function label(id:string) {
    if(id==='controller')return project.controller;
    if(id==='ecu')return project.ecu;
    return project.nodes?.find(n=>n.id===id)?.name??id;
  }
  return <section className="bench-check-result" aria-label="Virtual network check result">
    <div className="check-result-heading"><h3>Virtual network check</h3>
      <Button appearance="subtle" size="small" onClick={onDismiss}>Close result</Button>
    </div>
    <span className="check-result-network">{report.network} · {report.observations.length} {report.observations.length===1?'frame':'frames'}</span>
    <h4>Received frames</h4>
    <ul className="check-deliveries" aria-label="Received frames by node">{report.deliveries.map(d=>
      <li key={d.participant_id} title={d.participant_id}><span>{label(d.participant_id)}</span><strong>{d.received_frames}</strong></li>
    )}</ul>
    {report.observations.length?<table><caption>Observed Classic CAN frames · virtual time</caption><thead>
      <tr><th>Seq.</th><th>Time (ms)</th><th>Source</th><th>CAN ID</th><th>Data (hex)</th></tr>
    </thead><tbody>{report.observations.map(o=>
      <tr key={o.sequence}><td>{o.sequence}</td><td>{Number(o.at_ns)/1e6}</td>
        <td><strong>{label(o.source_participant)}</strong><code>{o.source_participant}</code></td>
        <td>{'0x'+o.frame.identifier.toString(16).toUpperCase()}</td>
        <td>{o.frame.data.length?o.frame.data.map(b=>b.toString(16).padStart(2,'0').toUpperCase()).join(' '):'0 bytes'}</td>
      </tr>)}</tbody></table>:<p>No frames published. Add a one-shot publisher to observe a frame.</p>}
    <details><summary>Delivery details</summary><table><thead><tr><th>Node</th><th>Source ID</th><th>Received</th></tr></thead><tbody>
      {report.deliveries.map(d=><tr key={d.participant_id}><td>{label(d.participant_id)}</td><td><code>{d.participant_id}</code></td><td>{d.received_frames}</td></tr>)}
    </tbody></table></details>
  </section>;
}
