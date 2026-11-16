import {useEffect,useSyncExternalStore} from 'react';
import {Button,Input,Field} from '@fluentui/react-components';
import {invoke} from '../desktopBridge';
import {ConfiguredArchives} from './configuredArchives';
const frameDetails=(o:{frame_form?:string;dlc?:number;fd_flags?:{bit_rate_switch:boolean;error_state_indicator:boolean}|null;data:number[]})=>o.frame_form==='fd_data'?`FD · DLC ${o.dlc} · BRS ${o.fd_flags?.bit_rate_switch?'on':'off'} · ESI ${o.fd_flags?.error_state_indicator?'on':'off'}`:`Classic · DLC ${o.dlc??o.data.length}`;
export const configuredArchives=new ConfiguredArchives(invoke);
export function ConfiguredRecordingBrowser(){
 const s=useSyncExternalStore(configuredArchives.subscribe,configuredArchives.getSnapshot);
 useEffect(()=>{const timer=window.setInterval(()=>void configuredArchives.poll(),250);return()=>window.clearInterval(timer);},[]);
 useEffect(()=>{if(s.openedJobId)void configuredArchives.queryHistory();},[s.openedJobId]);
 const busy=s.busy||s.uncertain||s.job?.phase==='running',r=s.opened;
 return <section aria-label="Saved configured runs"><Button disabled={busy} onClick={()=>void configuredArchives.list()}>Refresh configured recordings</Button>
 {s.rows.map(row=><Button key={row.id} disabled={busy} onClick={()=>void configuredArchives.open(row.id)}>{row.id.slice(0,12)}…</Button>)}
 {s.truncated&&<p>Catalogue limit reached. Only a bounded set of candidates is listed.</p>}
 {s.job&&<p role="status">{s.job.kind} · {s.job.phase}{s.job.result?.recording_id?' · '+s.job.result.recording_id.slice(0,12):''}</p>}
 {s.uncertain&&<Button disabled={s.busy} onClick={()=>void configuredArchives.recover()}>Inspect pending recording work</Button>}
 {s.error&&<p role="alert">{s.error}</p>}
 {r?.state&&<><h3>{r.state.network} · saved run</h3><p>{r.state.observations.length} original observations · historical virtual time. Opening does not replay the run.</p>
 <details><summary>Frozen configuration</summary><code>{r.state.document_sha256}</code><pre>{r.document}</pre></details>
 <div style={{display:'flex',gap:12,flexWrap:'wrap',alignItems:'end'}}>
 {([['source','Source'],['canId','CAN ID · decimal or 0x'],['fromNs','From · ns'],['toNs','To · ns']] as const).map(([key,label])=><Field key={key} label={label}><Input value={s.historyDraft[key]} onChange={(_,data)=>configuredArchives.editHistory({...s.historyDraft,[key]:data.value})}/></Field>)}
 <Button disabled={s.historyBusy} onClick={()=>void configuredArchives.queryHistory()}>Apply filters</Button></div>
 {s.historyBusy&&<p role="status">Reading saved observations…</p>}
 {s.historyError&&<p role="alert">{s.historyError}</p>}
 {s.history&&<><p>{s.history.matched} matching observations of {s.history.retained} retained. Bounds include both endpoints.</p>
 {!s.history.matched&&<p>No matching observations in this saved snapshot. This does not establish physical silence or recording completeness.</p>}
 <table><thead><tr><th>Sequence</th><th>Time · ns</th><th>Source</th><th>CAN ID</th><th>Form</th><th>Bytes</th></tr></thead><tbody>{s.history.rows.map(o=><tr key={o.sequence}><td>{o.sequence}</td><td>{o.time_ns}</td><td>{o.source}</td><td>{'0x'+o.can_id.toString(16)}</td><td>{frameDetails(o)}</td><td>{o.data.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</td></tr>)}</tbody></table>
 <Button disabled={s.historyBusy||s.history.query.offset===0} onClick={()=>void configuredArchives.queryHistory(Math.max(0,s.history!.query.offset-128))}>Previous</Button>
 <span> Matches {s.history.matched?s.history.query.offset+1:0}–{s.history.next_offset} </span>
 <Button disabled={s.historyBusy||!s.history.has_more} onClick={()=>void configuredArchives.queryHistory(s.history!.next_offset)}>Next</Button></>}

 </>}
 {!r&&!s.rows.length&&<p>Refresh the list, then open a saved configured run.</p>}
 </section>;
}
