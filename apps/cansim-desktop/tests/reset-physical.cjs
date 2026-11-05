const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exportsModule={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/physicalSession.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exportsModule,require,structuredClone});
const {PhysicalSession}=exportsModule;
const base=require('./fixtures/guarded-v2-native.json'), panel=require('./fixtures/guarded-defined-panel.json'),servo=require('./fixtures/guarded-servo-demo.json');
const clone=x=>JSON.parse(JSON.stringify(x));
(async()=>{
 const calls=[];let current={...clone(base),connected:true,joined:false,operation:'idle',error:null,commandUncertain:null,commandWaiting:false,canArm:true,canTarget:false,canDisarm:false,commands:[],workspaceActions:clone(panel.ready),servoDemo:clone(servo)};let responder;
 const session=new PhysicalSession(async(command,args)=>{calls.push({command,args});if(responder)return responder(command,args);return command==='list_guarded_v2_monitors'?[clone(current)]:clone(current);});
 await session.refresh();assert.equal(session.state.snapshot,null,'inventory never auto-selects another attempt');assert.equal(session.canStart(),false);
 await session.select(current.attemptId);assert.equal(session.can('arm'),true);
 current={...current,armed:true,canArm:false,canTarget:true,canDisarm:true};await session.command({kind:'arm'});
 assert.equal(session.can('workspaceTarget'),false,'powered first action must remain neutral');assert.equal(session.can('neutral'),true);
 responder=()=>{throw Error('reply lost');};await session.command({kind:'neutral'});assert.equal(session.state.blocked,true);
 responder=null;await session.refresh();assert.equal(session.can('neutral'),false,'healthy passive reply never restores control after uncertainty');assert.equal(session.can('disarm'),true,'Disarm remains available');
 const n=calls.length;await session.command({kind:'neutral'});assert.equal(calls.length,n);
 let release;responder=()=>new Promise(resolve=>release=resolve);const disarming=session.command({kind:'disarm'});const before=calls.length;await session.command({kind:'disarm'});assert.equal(calls.length,before);release({...current,attemptId:'other'});await disarming;assert.equal(session.state.snapshot.attemptId,current.attemptId);assert.match(session.state.error,/another attempt/);
 responder=null;await session.refresh();assert.equal(session.state.blocked,true);
 assert.ok(!calls.some(c=>c.command.startsWith('start_')));
 // Uncertain Start requires deliberate reconciliation after native closure.
 responder=null;current={...current,joined:true,connected:false};session.state={...session.state,unknownStart:true};
 await session.refresh();assert.equal(session.state.unknownStart,true);
 await session.acknowledgeClosed();assert.equal(session.state.unknownStart,false);assert.equal(session.canStart(),true);assert.equal(session.state.blocked,true,'old command uncertainty is not acknowledged away');
 // A release removes only a confirmed eligible row and never acknowledges a lost Start.
 const releasedCalls=[];const closed={...clone(base),attemptId:'closed-1',joined:true,connected:false,operation:'idle',releasable:true};
 const releaseSession=new PhysicalSession(async(command,args)=>{releasedCalls.push({command,args});if(command==='list_guarded_v2_monitors')return [clone(closed)];if(command==='get_guarded_v2_monitor')return clone(closed);if(command==='release_guarded_v2_monitor')return null;throw Error(command);});
 await releaseSession.refresh();await releaseSession.select(closed.attemptId);releaseSession.state={...releaseSession.state,unknownStart:true};await releaseSession.release(closed.attemptId);assert.equal(releasedCalls.filter(c=>c.command==='release_guarded_v2_monitor').length,0);
 releaseSession.state={...releaseSession.state,unknownStart:false};await releaseSession.release(closed.attemptId);assert.equal(releaseSession.state.snapshot,null);assert.equal(releaseSession.state.inventory.length,0);
 // Exercise the actual start composition, including saved-binding CAS and a copied panel.
 const bench=JSON.parse(fs.readFileSync('../../examples/servo-workbench/servo.bench.json','utf8'));
 bench.gateway={provider:'esp32-guarded-v2',endpoint:'fake-endpoint',channel:0,nominal_bitrate_bps:500000};
 const startCalls=[],ready={...clone(base),configuredNetwork:bench.network};
 const started=new PhysicalSession(async(command,args)=>{
  startCalls.push({command,args});
  switch(command){
   case 'list_guarded_v2_monitors':return [];
   case 'prepare_servo_workbench':return {document:args.document,physicalIssue:null};
   case 'get_can_hardware_setup':return {revision:'3'};
   case 'save_can_hardware_binding':assert.equal(args.expectedRevision,'3');assert.equal(args.binding.endpoint,bench.gateway.endpoint);assert.equal(args.binding.network,bench.network);assert.equal(args.binding.channel,0);assert.equal(args.binding.nominalBitrateBps,500000);return {revision:'4'};
   case 'start_configured_guarded_v2_monitor':assert.equal(args.request.setupRevision,'4');assert.equal(args.request.servoDisconnected,true);assert.equal(args.request.recordTraffic,true);assert.equal(args.request.servoPreflight,undefined);return clone(ready);
   case 'bind_guarded_v2_servo_workbench':assert.equal(args.attemptId,ready.attemptId);assert.equal(args.selectionToken,ready.selectionToken);assert.equal(args.document,JSON.stringify(bench));return {...clone(ready),workspaceActions:clone(panel.ready)};
   default:throw Error('Unexpected command: '+command);
  }
 });
 await started.refresh();await started.start(JSON.stringify(bench),null,false);assert.equal(startCalls.length,1,'no isolation declaration means no start side effects');
 await started.start(JSON.stringify(bench),null,true);
 assert.deepEqual(startCalls.map(c=>c.command),['list_guarded_v2_monitors','prepare_servo_workbench','list_guarded_v2_monitors','get_can_hardware_setup','save_can_hardware_binding','start_configured_guarded_v2_monitor','bind_guarded_v2_servo_workbench']);
 assert.equal(started.state.error,null);assert.equal(started.can('arm'),true);assert.equal(started.can('workspaceTarget'),false,'Connect never arms the gateway');
 // A lost start response is never retried by polling or a second click.
 let opens=0;
 const lost=new PhysicalSession(async(command,args)=>{
  if(command==='list_guarded_v2_monitors')return [];
  if(command==='prepare_servo_workbench')return {document:args.document,physicalIssue:null};
  if(command==='get_can_hardware_setup'||command==='save_can_hardware_binding')return {revision:'1'};
  if(command==='start_configured_guarded_v2_monitor'){opens++;throw Error('lost Start reply');}
  throw Error('Unexpected command: '+command);
 });
 await lost.refresh();await lost.start(JSON.stringify(bench),null,true);await lost.refresh();await lost.start(JSON.stringify(bench),null,true);
 assert.equal(opens,1);assert.equal(lost.state.unknownStart,true);assert.equal(lost.canStart(),false);
 console.log('Physical UI controller: explicit selection, neutral-first, single admission, uncertainty latch and reachable Disarm passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
