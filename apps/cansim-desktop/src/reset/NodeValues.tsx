export interface NodeValue {id:string;name:string;role:string;target:number|null;position:number|null;raw:string|null;}
/** Stable participant/message rows. A configured command is not a TX receipt. */
export function NodeValues({nodes,network,onSelect}:{nodes:NodeValue[];network:string;onSelect:(raw:string)=>void}) {
 const value=(n:number|null)=>n??'—';
 return <section className="reset-nodes" aria-label="Latest node values"><div className="node-network"><strong>{network}</strong><span>Classic CAN · latest values</span></div>
  {nodes.map(node=><details className="node-entry" key={node.id} data-node-id={node.id}>
   <summary><span className="node-expander" aria-hidden="true"/><strong>{node.name}</strong><span className="node-role">{node.role}</span><small>{node.id==='gateway'?'Interface':'1 message'}</small></summary>
   {node.id==='gateway'?<p className="node-interface">Bus adapter · CAN 0 · no ECU message bindings</p>:<details className="node-message" key={node.id==='controller'?'0x100':'0x101'} open>
    <summary><span className="node-expander" aria-hidden="true"/><code>{node.id==='controller'?'0x100':'0x101'}</code><strong>{node.id==='controller'?'Target command':'Motor status'}</strong><small>{node.id==='controller'?'Command binding':'Latest received'}</small></summary>
    <table aria-label={`${node.name} ${node.id==='controller'?'command binding':'status signals'}`}><thead><tr><th>Signal</th><th>Value</th><th>Evidence</th></tr></thead><tbody>
     <tr><th scope="row">{node.id==='controller'?'Requested target':'Reported target'}</th><td>{value(node.target)} <small>ticks</small></td><td>{node.id==='controller'?'Panel intent':node.raw?<button className="reset-link" onClick={()=>onSelect(node.raw!)}>{`#${node.raw}`}</button>:'No sample'}</td></tr>
     {node.id!=='controller'&&<tr><th scope="row">Model position</th><td>{value(node.position)} <small>ticks</small></td><td>{node.raw?<button className="reset-link" onClick={()=>onSelect(node.raw!)}>{`#${node.raw}`}</button>:'No sample'}</td></tr>}
    </tbody></table>
   </details>}
  </details>)}
  <div className="reset-table-caption">Expand a node for messages and signals. Values replace earlier samples; model position is not shaft feedback.</div>
 </section>;
}
