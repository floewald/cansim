// Real native DTO -> actual component; only desktop I/O and timers are faked.
const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const source = fs.readFileSync(path.join(__dirname,"../src/GuardedV2Monitor.tsx"),"utf8");
const compiled = ts.transpileModule(source,{ compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
function harness(preview=false) {
  let cursor=0; const hooks=[], effects=[], calls=[], pending=[], exports={}, timers=new Set();
  vm.runInNewContext(compiled,{exports,window:{setInterval:f=>{timers.add(f);return f;},clearInterval:f=>timers.delete(f)}, require(name){
    if(name==="react") return {...React,
      useState(initial){const i=cursor++;if(!(i in hooks))hooks[i]=initial;return[hooks[i],v=>{hooks[i]=typeof v==="function"?v(hooks[i]):v;}];},
      useRef(initial){const i=cursor++;return hooks[i]??={current:initial};},
      useEffect(callback,deps){const i=cursor++,old=hooks[i];if(!old||deps.some((v,j)=>v!==old.deps[j])){old?.cleanup?.();const e={deps,callback};hooks[i]=e;effects.push(()=>e.cleanup=callback());}},
    };
    if(name==="./desktopBridge")return{browserPreview:preview,invoke(command,args){calls.push({command,args});return new Promise((resolve,reject)=>pending.push({resolve,reject}));}};
    if(name==="./GuardedV2Chart")return{GuardedV2Chart:()=>null};
    return require(name);
  }});
  const all=t=>!t||typeof t!=="object"?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
  const render=()=>{cursor=0;const t=exports.GuardedV2Monitor();while(effects.length)effects.shift()();return t;};
  return{calls,pending,render,html:()=>renderToStaticMarkup(render()),node:(type,label)=>all(render()).find(n=>n.type===type&&(n.props["aria-label"]===label||n.props.children===label)),tick:()=>[...timers].map(f=>f()),unmount:()=>hooks.forEach(h=>h?.cleanup?.())};
}
const click=(h,label)=>h.node("button",label).props.onClick();
(async()=>{
  const h=harness(); h.render(); assert.equal(h.calls.length,0,"mount cannot open or enumerate");
  const diagnostics=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/guarded-v2-diagnostics.json"),"utf8"));
  assert.equal(h.node("input","Capture serial I/O diagnostics").props.checked,false);
  await click(h,"Connect capture"); assert.equal(h.calls.length,0,"handler enforces fresh explicit preflight");
  h.node("input","Gateway endpoint").props.onChange({target:{value:"fake-endpoint"}});
  for(const label of ["Isolated Classic CAN bench confirmed","Servo disconnected and unpowered confirmed"])h.node("input",label).props.onChange({target:{checked:true}});
  h.node("input","Capture serial I/O diagnostics").props.onChange({target:{checked:true}});
  const start=click(h,"Connect capture"), duplicate=click(h,"Connect capture");assert.equal(h.calls.length,1);
  assert.equal(h.calls[0].args.request.profile,"session-v2-guarded");
  assert.equal(h.calls[0].args.request.serialDiagnostics,true,"diagnostics selection belongs to this explicit Connect");
  const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/guarded-v2-native.json"),"utf8"));
  h.pending.shift().resolve({...fixture,serialDiagnostics:diagnostics.collecting});await start;await duplicate;
  assert.match(h.html(),/serial.diag/);assert.match(h.html(),/not exported yet/);
  assert.match(h.html(),/connection.diag/);assert.match(h.html(),/separate monotonic clock/);
  assert.match(h.html(),/Capturing/); assert.equal(h.node("button","Arm").props.disabled,false);
  assert.equal(h.node("button","Finish command audit").props.disabled,true);
  h.node("tr","CAN record 7").props.onClick();assert.match(h.html(),/Record 7.*0x101/);assert.equal(h.calls.length,1,"raw selection is presentation-only");
  const evicted=h.tick()[0];h.pending.shift().resolve({...fixture,observations:[],motorSamples:[],displayOmitted:"8"});await evicted;
  assert.match(h.html(),/Selected record 7 is outside this retained display page/);
  assert.equal(h.calls.length,2,"evicted selection cannot fetch a substitute");
  const oldPoll=h.tick()[0], oldReply=h.pending.shift();
  const close=click(h,"Close resources");assert.equal(h.calls.at(-1).args.attemptId,fixture.attemptId);
  const closed={...fixture,connected:false,joined:true,canArm:false,serialDiagnostics:diagnostics.exported};h.pending.shift().resolve(closed);await close;
  assert.match(h.html(),/Status: exported/);assert.match(h.html(),/Retained events: 3/);
  assert.match(h.html(),/Connection lifecycle: exported/);
  oldReply.resolve(fixture);await oldPoll;
  assert.match(h.html(),/Resource closed/);assert.equal(h.node("button","Finish command audit").props.disabled,false);
  await click(h,"Stop capture");assert.equal(h.calls.at(-1).command,"close_guarded_v2_monitor","stale handler cannot Stop after join");
  const finish=click(h,"Finish command audit");h.pending.shift().resolve({...closed,auditFinished:true});await finish;
  assert.match(h.html(),/Audit finalized/);
  const restore=click(h,"Refresh owned attempts");h.pending.shift().resolve([fixture]);await restore;
  h.render();const failedPoll=h.tick()[0];h.pending.shift().reject("connection query failed");await failedPoll;
  assert.match(h.html(),/Status unavailable/);assert.equal(h.node("button","Close resources").props.disabled,false,"poll failure must not hide resource release");
  const healthyAgain=h.tick()[0];h.pending.shift().resolve({...fixture,canArm:true});await healthyAgain;
  assert.equal(h.node("button","Arm").props.disabled,true,"healthy status cannot clear a prior observation-query fault in the same attempt");
  const wrong=click(h,"Close resources");h.pending.shift().resolve({...closed,attemptId:"foreign"});await wrong;
  assert.match(h.html(),/different guarded attempt/);
  const gone=h.tick()[0], late=h.pending.shift(); h.unmount();const before=h.html();late.resolve(fixture);await gone;assert.equal(h.html(),before);
  assert.ok(h.calls.every(c=>!/(arm|target|disarm)/i.test(c.command)),"no hidden command controls");
  const c=harness();c.render();const load=click(c,"Refresh owned attempts");c.pending.shift().resolve([fixture]);await load;
  const arm=click(c,"Arm"), twice=click(c,"Arm");assert.equal(c.calls.length,2,"duplicate event cannot stage twice");
  assert.equal(c.calls.at(-1).command,"command_guarded_v2");assert.equal(c.calls.at(-1).args.selectionToken,fixture.selectionToken);
  assert.equal(c.calls.at(-1).args.action.kind,"arm");
  c.pending.shift().resolve({...fixture,canArm:false,canCancel:true,lastStaging:{outcome:"intentStaged",requestId:"10"}});await arm;await twice;
  assert.match(c.html(),/Intent staged/);assert.ok(!c.html().includes("ControllerSuccess"),"staged cannot be presented as controller success");
  const sync=click(c,"Refresh owned attempts");c.pending.shift().resolve([{...fixture,canArm:false,canTarget:true,canDisarm:true,armed:true,selectionToken:"new-selection"}]);await sync;
  c.node("input","Motor target ticks").props.onChange({target:{value:"1001"}});
  await click(c,"Apply target");assert.equal(c.calls.length,3,"invalid target cannot reach native");
  c.node("input","Motor target ticks").props.onChange({target:{value:"725"}});
  const apply=click(c,"Apply target");assert.equal(c.calls.at(-1).args.selectionToken,"new-selection");assert.equal(c.calls.at(-1).args.action.targetTicks,725);
  c.pending.shift().reject("staging completion unavailable; outcome uncertain, do not retry");await apply;
  assert.equal(c.node("button","Apply target").props.disabled,true,"unknown command call cannot immediately retry from old snapshot");
  assert.equal(c.node("button","Disarm").props.disabled,false,"deliberate Disarm remains reachable from a known grant");
  const disarm=click(c,"Disarm");c.pending.shift().resolve({...fixture,canArm:false,canDisarm:false,disarmConfirmed:true});await disarm;
  const r=harness();r.render();const restoreTrace=click(r,"Refresh owned attempts");r.pending.shift().resolve([{...fixture,recording:{submitted:"8",acknowledged:"4",accepting:true,finished:false,closed:false,failure:null,admissionClosed:false,finishAttempted:false}}]);await restoreTrace;
  assert.match(r.html(),/Acknowledged.*4/);const stopTrace=click(r,"Stop traffic recording");assert.equal(r.calls.at(-1).command,"close_guarded_v2_trace_admission");
  r.pending.shift().resolve({...fixture,recording:{submitted:"8",acknowledged:"8",accepting:false,finished:false,closed:false,failure:null,admissionClosed:true,finishAttempted:false}});await stopTrace;
  assert.match(r.html(),/Unfinalized prefix/);assert.equal(r.node("button","Arm").props.disabled,false,"optional recording stop cannot disable command authority");
  const commandFixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/guarded-v2-commands.json"),"utf8"));
  const commandSync=click(c,"Refresh owned attempts");c.pending.shift().resolve([{...fixture,commands:commandFixture}]);await commandSync;
  assert.match(c.html(),/terminalObserved/);assert.match(c.html(),/ControllerSuccess/);assert.match(c.html(),/not ECU acknowledgement/);
  c.unmount();r.unmount();
  const d=harness();d.render();const showDiagnostics=click(d,"Refresh owned attempts");
  d.pending.shift().resolve([{...fixture,serialDiagnostics:diagnostics.collecting}]);await showDiagnostics;d.render();
  const unavailable=d.tick()[0];d.pending.shift().resolve({...fixture,serialDiagnostics:{...diagnostics.collecting,status:"unavailable",error:"observer receipt unavailable"}});await unavailable;
  assert.match(d.html(),/Diagnostics only: observer receipt unavailable/);
  assert.equal(d.node("button","Arm").props.disabled,false,"diagnostic-only observer failure cannot replace native control state");
  const exportFailed=d.tick()[0];d.pending.shift().resolve({...closed,serialDiagnostics:{...diagnostics.exported,status:"exportFailed",error:"synthetic disk full",truncation:"ByteLimit at 100 host µs"}});await exportFailed;
  assert.match(d.html(),/Diagnostic prefix truncated: ByteLimit/);assert.match(d.html(),/Diagnostics only: synthetic disk full/);
  assert.ok(d.calls.every(call=>["list_guarded_v2_monitors","get_guarded_v2_monitor"].includes(call.command)),"display cannot export diagnostics or change the source");d.unmount();
  const p=harness(true);assert.match(p.html(),/unavailable in browser preview/);await click(p,"Connect capture");assert.equal(p.calls.length,0);
  console.log("Guarded-v2 monitor: explicit connection, native DTO, passive bounded polls, stale replies and separate closure/audit.");
})().catch(e=>{console.error(e);process.exitCode=1;});
