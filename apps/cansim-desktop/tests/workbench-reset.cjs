const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const ts = require('typescript');
const fixture = require('./fixtures/defined-virtual-motor-workspace.json');
function load(name) {
  const code = ts.transpileModule(fs.readFileSync(`src/reset/${name}.ts`, 'utf8'), {compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
  const exports = {}; vm.runInNewContext(code,{exports,require}); return exports;
}
const {WorkbenchSession} = load('session');
const {projectNodes, projectSignals} = load('projection');
const {parseDockLayout} = load('layout');
const clone = x => JSON.parse(JSON.stringify(x));
const snap = (revision, fields={}) => ({...clone(fixture.observed),revision:String(revision),...fields});
(async () => {
  let current = snap(4); const calls=[]; let responder;
  const invoke = async (command,args) => {calls.push({command,args}); if(responder) return responder(command,args); return clone(current);};
  const session = new WorkbenchSession(invoke);
  await session.refresh();
  assert.equal(calls[0].command,'get_virtual_motor_workspace');
  // Passive snapshots update values in place; the controller never invents observations.
  const first = projectNodes(session.state.snapshot);
  current = snap(5,{latestStatus:{...fixture.observed.latestStatus,actualTicks:20},virtualTimeNs:'200000000'});
  await session.refresh();
  const next = projectNodes(session.state.snapshot);
  assert.deepEqual(Array.from(first,n=>n.id),Array.from(next,n=>n.id));
  assert.equal(next.length,2); assert.equal(next[1].position,20);
  assert.ok(calls.every(c=>c.command==='get_virtual_motor_workspace'));
  current = snap(3); await session.refresh(); assert.equal(session.state.snapshot.revision,'5','old passive reply cannot rewind');
  responder = () => {throw Error('reply lost');};
  await session.control({kind:'advance',deltaMs:100});
  assert.equal(session.state.uncertain,true);
  responder = null; current = snap(6); await session.refresh();
  assert.equal(session.state.uncertain,true,'healthy background reads never clear uncertainty');
  const count=calls.length; await session.control({kind:'advance',deltaMs:100}); assert.equal(calls.length,count);
  await session.refresh(true); assert.equal(session.state.uncertain,false);
  // An in-flight mutation excludes duplicate clicks and passive snapshots.
  let release; responder = () => new Promise(resolve=>release=resolve);
  const pending=session.control({kind:'advance',deltaMs:100});
  const inFlight=calls.length; await session.refresh(); await session.control({kind:'advance',deltaMs:100}); assert.equal(calls.length,inFlight);
  release(snap(7)); await pending;
  assert.equal(session.state.snapshot.revision,'7');
  // Foreign mutation replies must not silently redirect controls to another run.
  responder = () => snap(8,{token:'2',sessionRef:'fixture-instance:2'});
  await session.control({kind:'target',actionId:'high'}); assert.equal(session.state.uncertain,true); assert.equal(session.state.snapshot.token,'1');
  responder=null; current=snap(8); await session.refresh(true);
  responder=()=>snap(9,{job:{id:'fixture-instance:job:1',kind:'advance',state:'running',stage:'writing',error:null}});
  await session.control({kind:'advance',deltaMs:100});
  const busyCount=calls.length; await session.control({kind:'stop'}); assert.equal(calls.length,busyCount,'no Stop admission during an active writer job');
  responder=(command)=>command==='get_virtual_workspace_job'
    ? {id:'fixture-instance:job:1',kind:'advance',state:'failed',stage:'writing',error:'disk full'}
    : snap(10,{job:null});
  await session.refresh(); assert.match(session.state.error,/disk full/); assert.equal(session.state.uncertain,true);
  responder=null; current=snap(11,{job:null}); await session.refresh(true);
  assert.equal(session.state.uncertain,false,'explicit refresh can recover a healthy settled owner after a nonfatal job failure');
  // Missing raw rows never become chart dots from an older latest-status cache.
  assert.equal(projectSignals(snap(1,{observations:[]}))[0].samples.length,0);
  assert.equal(projectSignals(snap(1))[0].samples[0].rawSequence,'7');
  assert.equal(projectSignals(snap(1,{observations:[{...fixture.observed.observations[1],atNs:'200000000'}]}))[0].samples.length,0);
  // Empty startup is read-only. Start deliberately loads the known fixture once.
  const initialCalls=[]; let loaded=false;
  const initial=new WorkbenchSession(async(command,args)=>{
    initialCalls.push({command,args});
    if(command==='get_virtual_motor_workspace') throw 'no virtual workspace is open';
    if(command==='load_virtual_servo_example'){loaded=true; return clone(fixture.ready);}
    assert.equal(loaded,true); assert.equal(args.expectedRevision,'1'); return snap(2);
  });
  await initial.refresh(); assert.equal(initial.state.initialized,true); assert.equal(initial.state.error,null);
  await initial.control({kind:'start'});
  assert.deepEqual(initialCalls.map(c=>c.command),['get_virtual_motor_workspace','load_virtual_servo_example','control_virtual_motor_workspace']);
  assert.equal(initialCalls[1].args.expectedRevision,'0');
  const stopped=new WorkbenchSession(async()=>snap(3,{phase:'stopped',recording:{state:'stopped'}}));
  await stopped.refresh(); assert.equal(stopped.can('newRun'),false,'unsaved recording cannot be replaced');
  const failedJob={id:'fixture-instance:job:2',kind:'advance',state:'failed',stage:'worker',error:'owner quarantined'};
  const quarantined=new WorkbenchSession(async()=>snap(11,{job:failedJob}));
  await quarantined.refresh(true);
  assert.equal(quarantined.state.uncertain,true,'direct failed job cannot be acknowledged into readiness');
  assert.match(quarantined.state.error,/owner quarantined/); assert.equal(quarantined.can('advance'),false);
  const saved={version:1,layout:{grid:{width:1000,height:700,orientation:'HORIZONTAL',root:{type:'branch',data:[{type:'leaf',size:1000,data:{id:'group',views:['signals'],activeView:'signals'}}]}},panels:{signals:{id:'signals',contentComponent:'signals',title:'User title'}}}};
  assert.equal(parseDockLayout(JSON.stringify(saved)).panels.signals.title,'Signals');
  const pointerTab=clone(saved);pointerTab.layout.panels.signals.tabComponent='props.defaultTabComponent';assert.ok(parseDockLayout(JSON.stringify(pointerTab)),'the registered pointer tab survives layout reopening');
  pointerTab.layout.panels.signals.tabComponent='foreign';assert.equal(parseDockLayout(JSON.stringify(pointerTab)),null);
  const foreign=clone(saved); foreign.layout.panels.signals.contentComponent='hardware'; assert.equal(parseDockLayout(JSON.stringify(foreign)),null);
  const popout=clone(saved); popout.layout.popoutGroups=[{url:'https://example.com'}]; assert.equal(parseDockLayout(JSON.stringify(popout)),null);
  const duplicate=clone(saved); duplicate.layout.grid.root.data[0].data.views=['signals','signals']; assert.equal(parseDockLayout(JSON.stringify(duplicate)),null);
  assert.equal(parseDockLayout('{broken'),null);
  const {dockDropZone}=load('dockPointer');
  const rect={left:100,top:100,width:400,height:300};
  assert.equal(dockDropZone(rect,99,250),null,'outside a pane must cancel');
  assert.equal(dockDropZone(rect,300,250).position,'center');
  assert.equal(dockDropZone(rect,110,250).position,'left');
  assert.equal(dockDropZone(rect,490,250).position,'right');
  assert.equal(dockDropZone(rect,300,110).position,'top');
  assert.equal(dockDropZone(rect,300,390).position,'bottom');
  assert.equal(dockDropZone({...rect,width:0},100,150),null);
  const React=require('react'); const plotExports={};
  const plotCode=ts.transpileModule(fs.readFileSync('src/reset/SignalPlot.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
  const modelCode=ts.transpileModule(fs.readFileSync('src/chartModel.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
  const chartModel={}; vm.runInNewContext(modelCode,{exports:chartModel,require});
  const chartPreferences={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/chartPreferences.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:chartPreferences,require});
  vm.runInNewContext(plotCode,{exports:plotExports,require:name=>name==='react'?{...React,useId:()=> 'test-plot',useRef:()=>({current:null}),useState:initial=>[typeof initial==='function'?initial():initial,()=>{}],useEffect:()=>{}}:name==='../chartModel'?chartModel:name==='./chartPreferences'?chartPreferences:name==='./ChartOptions'?{ChartOptions:()=>null}:require(name)});
  const all=tree=>!tree||typeof tree!=='object'?[]:[tree,...React.Children.toArray(tree.props?.children).flatMap(all)];
  const series=projectSignals(snap(4)); const visibility={}; let selected=null;
  const render=()=>all(plotExports.SignalPlot({series,visible:visibility,selected,onSelect:id=>selected=id,onVisibility:(id,visible)=>visibility[id]=visible}));
  let tree=render(); assert.equal(tree.filter(n=>n.type==='circle').length,2);
  // Two distinct received samples are needed to exercise connector geometry.
  const moreSeries=series.map(s=>({...s,samples:[...s.samples,{...s.samples[0],timeMs:200,rawSequence:'9'}]}));
  const plotted=all(plotExports.SignalPlot({series:moreSeries,visible:{},selected:null,onSelect:()=>{},onVisibility:()=>{}}));
  const paths=plotted.filter(n=>n.type==='path');
  assert.equal(paths.length,2); assert.ok(paths.every(n=>n.props.strokeDasharray==='5 4'));
  assert.equal(plotted.filter(n=>n.type==='circle').length,4);
  assert.equal(plotted.find(n=>n.type==='svg').props.role,'group','sample buttons remain exposed to assistive technology');
  const checkbox=tree.find(n=>n.props?.['aria-label']==='Show Model position');
  assert.equal(checkbox.props.label.props.style.color,series[0].colour);
  checkbox.props.onChange(null,{checked:false}); tree=render(); assert.equal(tree.filter(n=>n.type==='circle').length,1);
  tree.find(n=>n.type==='circle').props.onClick(); assert.equal(selected,'7');
  assert.equal(series[0].samples.length,1,'legend changes never alter original observations');
  // Pointer cancellation/outside drops must not mutate the real layout API.
  const tabExports={},moves=[];let preview=null;
  const source={size:1,element:{getBoundingClientRect:()=>({left:0,top:0,width:200,height:400})}};
  const destination={size:1,element:{getBoundingClientRect:()=>({left:200,top:0,width:600,height:400})}};
  const tabCode=ts.transpileModule(fs.readFileSync('src/reset/DockTab.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
  vm.runInNewContext(tabCode,{exports:tabExports,require:name=>name==='react'?{...React,useRef:()=>({current:null}),useState:()=>[null,v=>preview=v]}:name==='./dockPointer'?{dockDropZone}:require(name)});
  const tab=tabExports.DockTab({api:{group:source,title:'Nodes',setActive:()=>{},moveTo:v=>moves.push(v),close:()=>{}},containerApi:{groups:[source,destination]}});
  const pointer=(x,y)=>({button:0,clientX:x,clientY:y,pointerId:1,currentTarget:{setPointerCapture:()=>{}},preventDefault:()=>{},stopPropagation:()=>{}});
  tab.props.onPointerDown(pointer(80,20));tab.props.onPointerUp(pointer(80,20));assert.equal(moves.length,0,'a click never splits');
  tab.props.onPointerDown(pointer(80,20));tab.props.onPointerMove(pointer(500,220));assert.equal(preview.position,'center');tab.props.onPointerCancel();tab.props.onPointerUp(pointer(500,220));assert.equal(moves.length,0,'cancelled drag never moves');
  tab.props.onPointerDown(pointer(80,20));tab.props.onPointerMove(pointer(900,220));tab.props.onPointerUp(pointer(900,220));assert.equal(moves.length,0,'release outside the work area never moves');
  tab.props.onPointerDown(pointer(80,20));tab.props.onPointerMove(pointer(500,220));tab.props.onPointerUp(pointer(500,220));assert.equal(moves.length,1);assert.equal(moves[0].group,destination);assert.equal(moves[0].position,'center');
  console.log('Reset workbench: live replacement, raw-linked samples, identity, uncertain replies, jobs and explicit startup passed.');
})().catch(error=>{console.error(error);process.exitCode=1;});
