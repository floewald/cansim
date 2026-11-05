import {createContext,useContext} from 'react';
import {Button} from '@fluentui/react-components';
import {projectNodes,projectSignals} from './projection';
import {guardedV2Series} from '../guardedV2ChartModel';
import {SignalPlot} from './SignalPlot';
import type {ProjectedWorkspacePanel} from '../WorkspacePanel';
import type {WorkbenchSession,SessionState} from './session';
import type {PhysicalSession,PhysicalState} from './physicalSession';
import type {BenchProject} from './project';
import {TargetInputControl,ValueGauge} from './PanelControls';
import {NodeValues} from './NodeValues';
import {configuredControls,configuredTrace,configuredNodes} from './configuredViews';
import type {ConfiguredSession,ConfiguredState} from './configuredSession';
export interface RunContext {configured:ConfiguredState;configuredSession:ConfiguredSession;configuredMode:boolean;mode:'virtual'|'physical';virtual:SessionState;session:WorkbenchSession;physical:PhysicalState;hardware:PhysicalSession;project:BenchProject|null;selected:string|null;select:(sequence:string|null)=>void;visible:Record<string,boolean>;visibility:(id:string,visible:boolean)=>void;}
export const RunViews=createContext<RunContext>(null!);
const value=(n:number|null|undefined)=>n??'—';
export function DefinedPanel({panel,enabled,onAction,onInput}:{panel:ProjectedWorkspacePanel;enabled:boolean;onAction:(id:string)=>void;onInput?:(id:string,value:number)=>void}){
 return <div className="run-panel-grid">{panel.widgets.map((w,i)=><div className={`run-widget ${w.kind}`} key={i}>{w.kind==='targetInput'?<TargetInputControl widget={w} enabled={enabled&&!!onInput} onSend={(id,value)=>onInput?.(id,value)}/>:w.kind==='gauge'?<ValueGauge {...w}/>:w.kind==='button'?<Button appearance="secondary" disabled={!enabled} onClick={()=>onAction(w.actionId)}>{w.label}</Button>:<><span>{w.label}</span><strong>{w.kind==='value'?<>{value(w.value)} <small>ticks</small></>:<><i className={w.value?'status-dot received':'status-dot'}/>{w.value?'Received':'No sample'}</>}</strong></>}</div>)}</div>;
}
function Controls(){const c=useContext(RunViews),s=c.mode==='physical'?c.physical.snapshot:null,panel=c.mode==='virtual'?c.virtual.snapshot?.panel:s?.workspaceActions?.panel;
 if(c.configuredMode)return configuredControls(c);
 return <section className="run-panel"><div className="run-panel-heading"><h3>{panel?.title??'Servo controls'}</h3><span>{c.mode==='virtual'?'Virtual model':'ECU via gateway'}</span>{(c.virtual.snapshot&&c.mode==='virtual'||s?.workspaceActions)&&<small className="run-source-name">Run: {c.mode==='virtual'?c.virtual.snapshot?.name:c.project?.name??s?.configuredNetwork??'Selected physical session'}</small>}</div>

 {c.mode==='physical'&&<div className="run-authority"><span className={s?.armed?'authority-armed':'property-badge'}>{s?.armed?'Armed · one target':s?.disarmConfirmed?'Disarm confirmed':'Not armed'}</span><div><Button appearance="primary" disabled={!c.hardware.can('arm')} onClick={()=>void c.hardware.command({kind:'arm'})}>Arm</Button><Button disabled={!c.hardware.can('disarm')} onClick={()=>void c.hardware.command({kind:'disarm'})}>Disarm</Button></div>{s?.servoDemo?.neutralRequired&&<><Button disabled={!c.hardware.can('neutral')} onClick={()=>void c.hardware.command({kind:'neutral'})}>Neutral · 500</Button><small>First powered command must be neutral.</small></>}{s?.canCancel&&<Button disabled={!c.hardware.can('cancelPending')} onClick={()=>void c.hardware.command({kind:'cancelPending'})}>Cancel pending</Button>}</div>}
 {panel?<DefinedPanel key={c.mode==='virtual'?c.virtual.snapshot?.sessionRef:s?.attemptId} panel={panel} enabled={c.mode==='virtual'?c.session.can('target'):c.hardware.can('workspaceTarget')} onInput={(inputId,value)=>{if(c.mode==='virtual')void c.session.control({kind:'input',inputId,value});else void c.hardware.command({kind:'workspaceInput',inputId,value});}} onAction={id=>{if(c.mode==='virtual')void c.session.control({kind:'target',actionId:id});else void c.hardware.command({kind:'workspaceTarget',actionId:id});}}/>:<div className="run-empty">{c.mode==='virtual'?'Start to load this project’s panel.':'Connect to bind this project’s panel.'}</div>}
 {c.mode==='physical'&&s&&<div className="run-command-receipt"><span>Latest control</span><strong>{s.commands.at(-1)?.phase??'No command'}</strong>{s.commands.at(-1)?.controllerOutcome&&<span>{s.commands.at(-1)?.controllerOutcome}</span>}<small>Controller result is not servo motion proof.</small></div>}
 <p className="editor-hint">{c.mode==='virtual'?'Step advances the virtual clock by 100 ms.':'Disarm ends the grant. Stop closes capture. Neither confirms physical power-off.'}</p></section>;
}
function Signals(){const c=useContext(RunViews),s=c.physical.snapshot;if(c.configuredMode)return configuredTrace(c);const series=c.mode==='virtual'?projectSignals(c.virtual.snapshot):guardedV2Series((s?.motorSamples??[]).filter(sample=>s?.observations.some(o=>o.recordIndex===sample.rawSequence&&o.deviceTimeUs===sample.deviceTimeUs)),s?.captureOriginDeviceUs??null).map((series,i)=>({...series,label:i?'Target':'Model position',colour:i?'var(--signal-target)':'var(--signal-position)'}));return <SignalPlot series={series} visible={c.visible} selected={c.selected} onVisibility={c.visibility} onSelect={c.select} clockLabel={c.mode==='virtual'?'Virtual time (s)':'Device time from capture start (s)'} emptyLabel={c.mode==='virtual'?'Start, then step to receive samples.':'Waiting for received ECU status.'}/>;}
function Nodes(){const c=useContext(RunViews),s=c.physical.snapshot;if(c.configuredMode)return configuredNodes(c);const latest=s?.motorSamples.at(-1),intent=s?.workspaceActions?.panel?.widgets.find(w=>w.kind==='value'&&w.source==='motor.requested_target_ticks');
 const rows=c.mode==='virtual'?projectNodes(c.virtual.snapshot).map(n=>({...n,name:c.project?.[n.id==='controller'?'controller':'ecu']??n.name})):[
 {id:'controller',name:c.project?.controller??'Controller',role:'Host · requested',target:intent?.kind==='value'?intent.value:null,position:null,atMs:null,raw:null},
 {id:'gateway',name:'Gateway',role:s?.connected?'Connected':s?.joined?'Closed':'Disconnected',target:null,position:null,atMs:null,raw:null},
 {id:'motor',name:c.project?.ecu??'Motor ECU',role:'Physical · reported',target:latest?.targetPositionTicks??null,position:latest?.actualPositionTicks??null,atMs:null,raw:latest?.rawSequence??null}];
 return <NodeValues nodes={rows} network={c.project?.network??(c.mode==='physical'?s?.configuredNetwork:null)??'Run network'} onSelect={c.select}/>;
}
export const runComponents={controls:Controls,signals:Signals,nodes:Nodes};
