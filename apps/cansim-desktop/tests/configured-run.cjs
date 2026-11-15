const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exports_={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/configuredSession.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exports_,require});
const {ConfiguredSession}=exports_;
(async()=>{
 let release, calls=[];const report={scope:{instance:'owner',revision:'1'},document_sha256:'a'.repeat(64),network:'Body CAN',running:true,time_ms:0,observations:[],receivers:[]};
 const session=new ConfiguredSession(async (command,args)=>{calls.push({command,args});if(command==='inspect_configured_workspace')return {scope:report.scope};if(command==='start_configured_measurement')return {sessionId:'opaque',state:report};if(command==='operate_configured_measurement')return new Promise(resolve=>{release=resolve;});if(command==='stop_configured_measurement')return {...report,running:false};throw Error(command);});
 assert.equal(await session.start('{"version":3}'),true);
 const send=session.operate({kind:'send',nodeId:'lock_switch'});
 await session.operate({kind:'advance',deltaMs:100});await session.stop();
 assert.equal(calls.length,3,'in-flight mutation excludes concurrent operations');
 release({...report,observations:[{sequence:3,time_ns:1000000,source:'lock_switch',can_id:769,data:[1]}]});await send;
 assert.equal(session.state.report.observations[0].source,'lock_switch');await session.stop();
 assert.equal(session.state.report.running,false);assert.equal(calls[3].args.sessionId,'opaque');
 let current={sessionId:'first',state:report};
 const recovered=new ConfiguredSession(async command=>command==='inspect_configured_workspace'?{scope:report.scope}:command==='start_configured_measurement'?{sessionId:'first',state:report}:current);
 assert.equal(await recovered.start('document A'),true);
 assert.equal(recovered.state.ownsDocument,true);
 current={sessionId:'replaced',state:{...report,document_sha256:'b'.repeat(64)}};
 await recovered.refresh();
 assert.equal(recovered.state.ownsDocument,false,'a replacement session cannot reuse the old controls');
 assert.deepEqual(JSON.parse(JSON.stringify(calls[2].args.scope)),report.scope);
 const before=current; await recovered.operate({kind:'send',nodeId:'sender'});
 assert.equal(recovered.state.report,before.state);
 // Lost mutation uncertainty must survive passive updates. Remote Stop keeps evidence.
 let fail=false, terminal=false;
 const external=new ConfiguredSession(async(command,args)=>{
   if(command==='inspect_configured_workspace')return {scope:report.scope};
   if(command==='start_configured_measurement')return {sessionId:'shared',state:report};
   if(command==='operate_configured_measurement'){fail=true;throw Error('reply lost');}
   if(command==='current_configured_measurement')return {sessionId:'shared',state:{...report,scope:{...report.scope,revision:'9'},running:!terminal,time_ms:100}};
   throw Error(command);
 });
 await external.start('doc');await external.operate({kind:'advance',deltaMs:100});
 assert.equal(fail,true);await external.refresh(false);
 assert.equal(external.state.uncertain,true,'passive polling must not clear lost-command uncertainty');
 await external.refresh();assert.equal(external.state.uncertain,false);
 assert.equal(external.state.report.scope.revision,'9');
 terminal=true;await external.refresh(false);
 assert.equal(external.state.sessionId,null,'external Stop must release the active UI handle');
 assert.equal(external.state.report.time_ms,100,'external Stop retains original final evidence');
 assert.equal(await external.start('doc'),true,'terminal snapshot must not block a new Start');
 let resolvePoll;
 const racing=new ConfiguredSession(async(command,args)=>{
   if(command==='inspect_configured_workspace')return {scope:report.scope};
   if(command==='start_configured_measurement')return {sessionId:'race',state:report};
   if(command==='current_configured_measurement')return new Promise(resolve=>{resolvePoll=resolve;});
   if(command==='operate_configured_measurement')return {...report,time_ms:100,scope:{...report.scope,revision:'2'}};
   throw Error(command);
 });
 await racing.start('doc');const pendingPoll=racing.refresh(false);
 assert.equal(racing.state.busy,false,'passive refresh must not flash disabled controls');
 await racing.operate({kind:'advance',deltaMs:100});
 resolvePoll({sessionId:'race',state:report});await pendingPoll;
 assert.equal(racing.state.report.time_ms,100,'late passive reply cannot overwrite local mutation');
 let stopped=false;
 const boundedRun=new ConfiguredSession(async command=>{
   if(command==='inspect_configured_workspace')return {scope:report.scope};
   if(command==='start_configured_measurement')return {sessionId:'bounded',active:true,state:report};
   if(command==='current_configured_measurement')return {sessionId:'bounded',active:!stopped,state:{...report,running:false}};
   if(command==='stop_configured_measurement'){stopped=true;return {...report,running:false};}
   throw Error(command);
 });
 await boundedRun.start('doc');await boundedRun.refresh();
 assert.equal(boundedRun.state.sessionId,'bounded','frame-limit stop must retain owner handle for explicit release/save');
 await boundedRun.stop();assert.equal(stopped,true);assert.equal(boundedRun.state.sessionId,null);
 console.log('Configured run: frozen document, serialized send/step/stop and observed frame passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
