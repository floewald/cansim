const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exports_={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/configuredArchives.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exports_,require});
const {ConfiguredArchives}=exports_;
(async()=>{
 let calls=[],done=false,lose=false,wrong=false;
 const initial={id:'owner:archive:1',kind:'save',phase:'running',result:null,error:null};
 const archive=new ConfiguredArchives(async(command,args)=>{
  calls.push([command,args]);
  if(command==='save_configured_recording'){if(lose)throw Error('lost reply');return initial;}
  if(command==='configured_recording_job')return {...initial,id:wrong?'foreign':initial.id,phase:done?'complete':'running',result:done?{recording_id:'a'.repeat(64)}:null};
  if(command==='inspect_configured_workspace')return {recording_job:initial};
  throw Error(command);
 });
 const report={session_id:'run',scope:{instance:'owner',revision:'2'},running:false};
 await archive.save(report);assert.equal(archive.state.job.phase,'running');await archive.save(report);assert.equal(calls.length,1,'pending save must not be admitted twice');
 wrong=true;await archive.poll();assert.match(archive.state.error,/identity/);assert.equal(archive.state.job.id,initial.id);
 wrong=false;done=true;await archive.poll();assert.equal(archive.state.job.phase,'complete');
 lose=true;await archive.save(report);assert.equal(archive.state.uncertain,true);const before=calls.length;await archive.save(report);assert.equal(calls.length,before,'lost admission never retries');
 await archive.recover();assert.equal(archive.state.job.phase,'running');
 assert.equal(calls.filter(([c])=>c==='save_configured_recording').length,2,'recovery only inspects');
 const browser=new ConfiguredArchives(async(command,args)=>({id:args.recordingId,kind:'open',phase:args.recordingId==='A'?'complete':'failed',result:args.recordingId==='A'?{recording_id:'A'}:null,error:args.recordingId==='A'?null:'corrupt'}));
 await browser.open('A');assert.equal(browser.state.opened.recording_id,'A');
 await browser.open('B');assert.equal(browser.state.opened,null,'failed selection must not display previous recording');
 console.log('Configured archives: pending jobs, foreign status, explicit lost-admission recovery and no replay passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
