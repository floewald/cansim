import {useEffect,useSyncExternalStore} from 'react';
import {Button} from '@fluentui/react-components';
import {invoke} from '../desktopBridge';
import {ConfiguredArchives} from './configuredArchives';
export const configuredArchives=new ConfiguredArchives(invoke);
export function ConfiguredRecordingBrowser(){
 const s=useSyncExternalStore(configuredArchives.subscribe,configuredArchives.getSnapshot);
 useEffect(()=>{const timer=window.setInterval(()=>void configuredArchives.poll(),250);return()=>window.clearInterval(timer);},[]);
 const busy=s.busy||s.uncertain||s.job?.phase==='running',r=s.opened;
 return <section aria-label="Saved configured runs"><Button disabled={busy} onClick={()=>void configuredArchives.list()}>Refresh configured recordings</Button>
 {s.rows.map(row=><Button key={row.id} disabled={busy} onClick={()=>void configuredArchives.open(row.id)}>{row.id.slice(0,12)}…</Button>)}
 {s.truncated&&<p>Catalogue limit reached. Only a bounded set of candidates is listed.</p>}
 {s.job&&<p role="status">{s.job.kind} · {s.job.phase}{s.job.result?.recording_id?' · '+s.job.result.recording_id.slice(0,12):''}</p>}
 {s.uncertain&&<Button disabled={s.busy} onClick={()=>void configuredArchives.recover()}>Inspect pending recording work</Button>}
 {s.error&&<p role="alert">{s.error}</p>}
 {r?.state&&<><h3>{r.state.network} · saved run</h3><p>{r.state.observations.length} original observations · historical virtual time. Opening does not replay the run.</p>
 <details><summary>Frozen configuration</summary><code>{r.state.document_sha256}</code><pre>{r.document}</pre></details>
 <table><thead><tr><th>Sequence</th><th>Time · ns</th><th>Source</th><th>CAN ID</th><th>Bytes</th></tr></thead><tbody>{r.state.observations.map(o=><tr key={o.sequence}><td>{o.sequence}</td><td>{o.time_ns}</td><td>{o.source}</td><td>{'0x'+o.can_id.toString(16)}</td><td>{o.data.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</td></tr>)}</tbody></table>
 </>}
 {!r&&!s.rows.length&&<p>Refresh the list, then open a saved configured run.</p>}
 </section>;
}
