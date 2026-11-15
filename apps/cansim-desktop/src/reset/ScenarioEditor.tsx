import {useState,useSyncExternalStore} from 'react';
import {invoke} from '../desktopBridge';
import {ScenarioEditor as Editor} from './scenarioDraft';
import example from '../../../../examples/scenarios/missing-door.scenario.json?raw';
export function ScenarioEditor(){
 const [editor]=useState(()=>new Editor(invoke));const s=useSyncExternalStore(editor.subscribe,editor.getSnapshot);
 return <section aria-label="Authored regression scenarios"><h2>Regression scenarios</h2><p>Define a virtual bench, stimulus and expected frame counts. Runs use a fresh isolated engine.</p>
 <div><button disabled={s.busy} onClick={()=>void editor.action('open')}>Open scenario</button><button disabled={s.busy||!s.document} onClick={()=>void editor.action('save')}>Save as new file</button><button disabled={s.busy} onClick={()=>editor.edit(example)}>Load example</button></div>
 <label>Scenario JSON<textarea aria-label="Scenario JSON" rows={18} spellCheck={false} disabled={s.busy} value={s.document} onChange={e=>editor.edit(e.target.value)} style={{width:'100%',fontFamily:'monospace'}}/></label>
 <div><button disabled={s.busy||!s.document} onClick={()=>void editor.action('validate')}>Validate</button><button disabled={s.busy||!s.document} onClick={()=>void editor.action('run')}>Run scenario</button></div>
 {s.busy&&<p role="status">Working…</p>}{s.status&&<p role="status">{s.status}</p>}{s.error&&<p role="alert">{s.error}</p>}
 {s.report&&<><h3>{s.report.scenario_id} · {s.report.verdict.toUpperCase()}</h3><p>{s.report.completed_operations} completed operations · {s.report.time_ms} ms virtual time · {s.report.observations.length} original observations</p>{s.report.execution_error&&<p role="alert">{s.report.execution_error}</p>}
 <table><thead><tr><th>Assertion</th><th>Verdict</th><th>Expected</th><th>Observed</th></tr></thead><tbody>{s.report.checks.map(c=><tr key={c.id}><td>{c.id}</td><td>{c.verdict}</td><td>{c.expected}</td><td>{c.actual}</td></tr>)}</tbody></table><details><summary>Original report and identities</summary><pre>{JSON.stringify(s.report,null,2)}</pre></details></>}
 </section>;
}
