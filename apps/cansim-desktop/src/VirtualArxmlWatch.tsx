import {useEffect, useRef, useState} from 'react';
import {invoke} from './desktopBridge';

type Selection = {revision: string; digest: string | null; channelPath: string | null};
type Source = {sequence: string; at_ns: string; endpoint: string; capture_point: string; provenance: {kind: string; id: string}; caused_by_tx: string | null; frame: {identifier: number; extended: boolean; frame_form: string; dlc: number; data: number[]}};
type Value = Source & {raw_value: string; enum_label: string | null; physical_value: {numerator: string; denominator: string; display: string; unit: string | null} | null};
type Item = {identifier: number; frame_form: string; message_name: string; signal_name: string; sample: Value | null; later_rejection: (Source & {reason: string}) | null};
type Watch = {instance_id: string; session_token: string; session_revision: string; selection_revision: string; definition_digest: string; channel_path: string; virtual_time_ns: string; omitted_observations: string; items: Item[]};
type Run = {instanceId: string; token: string; revision: string; sessionRef: string};
export type WatchFocusIdentity = {instanceId: string; sessionRef: string; revision: string; selectionRevision: string; digest: string; channelPath: string};
type Choice = {key: string; digest: string; channel: string; selectionRevision: string; run: string};
const key = (item: Item) => JSON.stringify([item.identifier,item.frame_form,item.message_name,item.signal_name]);
const hex = (value: number) => `0x${value.toString(16).toUpperCase()}`;

/** A view of bounded retained observations; it never changes the run or interpretation. */
export function VirtualArxmlWatch({report, blocked, onInspect, onChoiceChange}: {report: Run; blocked: boolean; onChoiceChange?(): void; onInspect(sequence: string, identity: WatchFocusIdentity): void | Promise<void>}) {
  const [selection,setSelection]=useState<Selection|null>(null), [watch,setWatch]=useState<Watch|null>(null), [choice,setChoice]=useState<Choice|null>(null);
  const [error,setError]=useState<string|null>(null), [refresh,setRefresh]=useState(0);
  const epoch=useRef(0);
  const runIdentity=`${report.instanceId}:${report.token}`;
  useEffect(()=>{
    const current=++epoch.current;
    setWatch(null);
    if (blocked) {setSelection(null);setChoice(null);return;}
    void (async()=>{
      try {
        const next=await invoke<Selection>('get_virtual_arxml_selection',{});
        if(current!==epoch.current)return;
        setSelection(next); setError(null);
        setChoice(old=>old && old.run===runIdentity && old.digest===next.digest && old.channel===next.channelPath && old.selectionRevision===next.revision ? old : null);
        if(!next.digest || !next.channelPath)return;
        const value=await invoke<Watch>('project_virtual_arxml_watch',{instanceId:report.instanceId,token:report.token,revision:report.revision,selectionRevision:next.revision});
        if(current!==epoch.current)return;
        if(value.instance_id!==report.instanceId || value.session_token!==report.sessionRef || value.session_revision!==report.revision || value.selection_revision!==next.revision || value.definition_digest!==next.digest || value.channel_path!==next.channelPath) {
          setError('Run or ARXML selection changed; refresh the workspace to inspect the watch.');return;
        }
        setWatch(value);
      } catch(reason) {if(current===epoch.current){setWatch(null);setError(String(reason));}}
    })();
    return ()=>{epoch.current++;};
  },[runIdentity,report.revision,blocked,refresh]);
  useEffect(()=>{
    if(blocked || !selection)return;
    let active=true;
    const timer=window.setInterval(()=>{void invoke<Selection>('get_virtual_arxml_selection',{}).then(next=>{
      if(!active)return;
      if(next.revision!==selection.revision || next.digest!==selection.digest || next.channelPath!==selection.channelPath) {
        epoch.current++;setWatch(null);setChoice(null);setSelection(next);setRefresh(value=>value+1);
      }
    }).catch(reason=>{if(active){epoch.current++;setWatch(null);setChoice(null);setError(String(reason));}});},1000);
    return ()=>{active=false;window.clearInterval(timer);};
  },[blocked,selection]);
  const current=watch && selection && !blocked && watch.instance_id===report.instanceId && watch.session_token===report.sessionRef && watch.session_revision===report.revision && watch.selection_revision===selection.revision && watch.definition_digest===selection.digest && watch.channel_path===selection.channelPath ? watch : null;
  const selected=choice && current && choice.run===runIdentity && choice.digest===current.definition_digest && choice.channel===current.channel_path && choice.selectionRevision===current.selection_revision ? current.items.find(item=>key(item)===choice.key) : undefined;
  const renderEpoch=epoch.current;
  return <section aria-label="ARXML signal watch">
    <h4>Watch a signal</h4><button disabled={blocked} onClick={()=>{epoch.current++;setWatch(null);setRefresh(value=>value+1);}}>Refresh signal watch</button><p>Choose a signal from the run-bound ARXML. This temporary watch uses the latest successfully decoded observation in the retained virtual window; it is not a physical measurement or a control binding.</p>
    {blocked ? <p>Watch unavailable while the workspace is busy or uncertain.</p> : !selection?.digest ? <p>In Virtual operation, choose Raw trace view, then select the bundled ARXML example or a local ARXML to watch its signals.</p> : !current ? <p>Loading or refreshing the current run and definition…</p> : <>
      <p>Definition <code>{current.definition_digest}</code> · channel {current.channel_path} · selection revision {current.selection_revision} · run {current.session_token} revision {current.session_revision}</p>
      <label>Signal to watch<select aria-label="Signal to watch" value={selected ? choice?.key : ''} onChange={event=>{epoch.current++;onChoiceChange?.();const item=current.items.find(value=>key(value)===event.target.value);setChoice(item ? {key:key(item),digest:current.definition_digest,channel:current.channel_path,selectionRevision:current.selection_revision,run:runIdentity} : null);}}>
        <option value="">Choose signal</option>{current.items.map(item=><option key={key(item)} value={key(item)}>{item.message_name} · {hex(item.identifier)} · {item.frame_form} · {item.signal_name}</option>)}
      </select></label>
      <p>{current.omitted_observations} earlier observations omitted from the retained window; this is not CAN loss.</p>
      {selected && (selected.sample ? <><p>{selected.message_name} / {selected.signal_name}: raw {selected.sample.raw_value}{selected.sample.enum_label != null ? ` (${selected.sample.enum_label})` : ''}{selected.sample.physical_value && <> → {selected.sample.physical_value.display}{selected.sample.physical_value.unit != null ? ` ${selected.sample.physical_value.unit}` : ''}</>} · frame #{selected.sample.sequence} at {selected.sample.at_ns} ns</p>
        <p>Original frame: endpoint {selected.sample.endpoint} · {selected.sample.capture_point} · {selected.sample.provenance.kind} {selected.sample.provenance.id} · {selected.sample.frame.extended ? 'extended' : 'standard'} {hex(selected.sample.frame.identifier)} · {selected.sample.frame.frame_form} · DLC {selected.sample.frame.dlc} · <code>{selected.sample.frame.data.map(byte=>byte.toString(16).padStart(2,'0')).join(' ')}</code>{selected.sample.caused_by_tx != null ? ` · caused by transmission ${selected.sample.caused_by_tx}` : ''}</p>
        <button onClick={()=>{if(renderEpoch===epoch.current)return onInspect(selected.sample!.sequence,{instanceId:current.instance_id,sessionRef:current.session_token,revision:current.session_revision,selectionRevision:current.selection_revision,digest:current.definition_digest,channelPath:current.channel_path});}}>Inspect watched frame</button></> : <p>No matching observation in the retained window.</p>)}
      {selected?.later_rejection && <p>{selected.sample ? 'Later rejected matching frame #' : 'Rejected matching frame #'}{selected.later_rejection.sequence} at {selected.later_rejection.at_ns} ns: {selected.later_rejection.reason}. This did not produce a signal value.</p>}
    </>}
    {error && <p role="alert">Watch unavailable: {error}</p>}
  </section>;
}
