import {useState} from 'react';
import {Button} from '@fluentui/react-components';
import type {TargetInputWidget} from '../WorkspacePanel';
export const validInput=(w:TargetInputWidget,value:number)=>Number.isInteger(value)&&value>=w.minimum&&value<=w.maximum&&(value-w.minimum)%w.step===0;
export function TargetInputControl({widget:w,enabled,onSend}:{widget:TargetInputWidget;enabled:boolean;onSend:(id:string,value:number)=>void}){
 const [draft,setDraft]=useState(String(w.initial));const value=draft.trim()===''?NaN:Number(draft),valid=validInput(w,value);
 return <div className="target-input-control"><label>{w.label}<span className="target-number"><input type="number" aria-label={`${w.label} value`} min={w.minimum} max={w.maximum} step={w.step} value={draft} onChange={e=>setDraft(e.target.value)}/><small>ticks</small></span></label>
 <input type="range" aria-label={`${w.label} slider`} min={w.minimum} max={w.maximum} step={w.step} value={valid?value:w.initial} onChange={e=>setDraft(e.target.value)}/>
 <div className="target-input-foot"><small>{w.minimum}–{w.maximum} · Last requested: {w.value??'—'}</small><Button appearance="primary" disabled={!enabled||!valid} onClick={()=>{if(enabled&&valid)onSend(w.inputId,value);}}>Send</Button></div>
 {!valid&&<small role="alert">Use {w.minimum}–{w.maximum} ticks in steps of {w.step}.</small>}</div>;
}
export function ValueGauge({label,value,minimum,maximum}:{label:string;value:number|null;minimum:number;maximum:number}){
 return <div className="value-gauge"><span>{label}</span><strong>{value??'—'} <small>ticks</small></strong>{value===null?<div className="gauge-empty">No sample</div>:<><meter aria-label={label} min={minimum} max={maximum} value={value}/><div className="gauge-limits"><small>{minimum}</small><small>{maximum}</small></div>{(value<minimum||value>maximum)&&<small>Outside gauge range</small>}</>}</div>;
}
