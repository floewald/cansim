const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const load=(name)=>{const exports={};vm.runInNewContext(ts.transpileModule(fs.readFileSync(`src/reset/${name}.ts`,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports,require,structuredClone});return exports;};
const {ProjectStore,reorderWidget}=load('project');
const example=require('../../../examples/servo-workbench/servo.bench.json');
(async()=>{
 let release;const calls=[];const store=new ProjectStore(async(cmd,args)=>{calls.push({cmd,args});return new Promise(resolve=>release=resolve);},example);
 store.edit(d=>{d.name='My bench';reorderWidget(d,0,3);});assert.equal(store.state.draft.workspace.panel.widgets[3].action_id,'low');
 assert.equal(example.workspace.panel.widgets[0].action_id,'low','template unchanged');
 const frozen=JSON.stringify(store.state.draft);const saving=store.save();store.edit(d=>d.name='late');await store.save();assert.equal(calls.length,1);
 release({id:'one',document:frozen});await saving;assert.equal(store.dirty,false);assert.equal(store.state.draft.name,'My bench');
 const opening=store.open('two');release({id:'foreign',document:JSON.stringify(example)});await opening;assert.equal(store.state.savedId,'one');assert.match(store.state.error,/another selection/);
 assert.ok(calls.every(c=>['save_servo_workbench','open_servo_workbench'].includes(c.cmd)),'authoring cannot connect or run');
 const {WorkbenchSession}=load('session');const fixture=require('./fixtures/defined-virtual-motor-workspace.json');
 const runCalls=[];const session=new WorkbenchSession(async(cmd,args)=>{runCalls.push({cmd,args});if(cmd==='get_virtual_motor_workspace')throw 'no virtual workspace is open';if(cmd==='load_servo_workbench_virtual')return structuredClone(fixture.ready);return {...structuredClone(fixture.observed),revision:'2'};});
 await session.refresh();await session.loadProject(frozen);assert.equal(runCalls.at(-1).cmd,'load_servo_workbench_virtual');assert.equal(runCalls.at(-1).args.document,frozen);assert.equal(session.state.snapshot.phase,'ready');
 await session.control({kind:'start'});assert.equal(runCalls.at(-1).cmd,'control_virtual_motor_workspace');assert.equal(session.canLoad(),false);
 const count=runCalls.length;await session.loadProject(frozen);assert.equal(runCalls.length,count,'active run cannot be replaced by edited setup');
 console.log('Servo bench: inert saved definitions, immutable edits, wrong replies and project-to-owner admission passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
