const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exports_={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/project.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exports_,require,structuredClone});
const {ProjectStore}=exports_,example=require('../../../examples/servo-workbench/servo.bench.json');
const React=require('react');
function importView(store){
 let cursor=0,closed=false,afterClose=0;const hooks=[],cleanups=[];
 const exports={};const react={...React,
  useState(initial){const i=cursor++;if(!(i in hooks))hooks[i]=initial;return [hooks[i],v=>{if(closed)afterClose++;hooks[i]=v;}];},
  useRef(initial){const i=cursor++;return hooks[i]??={current:initial};},
  useEffect(fn){const i=cursor++;if(!(i in hooks)){hooks[i]=true;cleanups.push(fn());}}
 };
 vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/WorkspaceImport.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports,TextDecoder,require:n=>n==='react'?react:require(n)});
 const all=t=>!t||typeof t!=='object'?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
 return {render(disabled=false){cursor=0;return all(exports.WorkspaceImport({store,disabled,onApplied:()=>{}}));},close(){closed=true;cleanups.forEach(f=>f?.());},afterClose:()=>afterClose};
}
const tick=()=>new Promise(resolve=>setImmediate(resolve));
(async()=>{
 const imported=structuredClone(example);imported.name='Python import';imported.workspace.actions[1].target_ticks=550;
 let release;const calls=[];
 const store=new ProjectStore(async(cmd,args)=>{calls.push({cmd,args});return new Promise((resolve,reject)=>release={resolve,reject});},example);
 const saving=store.save();release.resolve({id:'saved',document:JSON.stringify(example)});await saving;
 const oldBaseline=store.state.baseline;
 const pending=store.previewImport('{"generated":"json"}');
 store.edit(d=>d.name='late');assert.equal(store.state.draft.name,example.name,'validation serializes authoring');
 assert.equal(calls.at(-1).cmd,'prepare_servo_workbench');assert.equal(calls.at(-1).args.workspaceDocument,'{"generated":"json"}');
 release.resolve({document:JSON.stringify(imported),physicalIssue:'Add gateway'});const preview=await pending;
 assert.equal(store.dirty,false,'preview has no draft or save side effects');
 assert.equal(store.applyImport(preview),true);assert.equal(store.state.draft.name,'Python import');assert.equal(store.dirty,true);
 assert.equal(store.state.baseline,oldBaseline);assert.equal(store.state.savedId,'saved');
 assert.equal(store.applyImport(preview),false,'a consumed preview cannot overwrite a later draft');
 const next=store.previewImport('{}');release.resolve({document:JSON.stringify(imported),physicalIssue:null});const stale=await next;
 store.edit(d=>d.network='Different network');assert.equal(store.applyImport(stale),false);assert.match(store.state.error,/changed/);
 const before=JSON.stringify(store.state.draft),bad=store.previewImport('bad');release.reject('Unknown widget');assert.equal(await bad,null);assert.equal(JSON.stringify(store.state.draft),before);assert.equal(store.state.busy,false);
 assert.ok(calls.every(c=>['save_servo_workbench','prepare_servo_workbench'].includes(c.cmd)),'import never loads, starts, connects or arms');
 let reads=0,validations=0;const view=importView({previewImport:async()=>{validations++;return preview;},state:{error:null}});
 let tree=view.render();const choose=file=>tree.find(n=>n.type==='input').props.onChange({currentTarget:{files:[file],value:'chosen'}});
 choose({name:'oversized.json',size:16385,arrayBuffer:async()=>{reads++;return Buffer.from('{}');}});await tick();tree=view.render();
 assert.equal(reads,0);assert.equal(validations,0);assert.ok(tree.some(n=>n.props.role==='alert'));
 choose({name:'invalid-utf8.json',size:1,arrayBuffer:async()=>Buffer.from([0xff])});await tick();tree=view.render();assert.equal(validations,0,'malformed bytes must not become replacement characters');
 choose({name:'valid.json',size:2,arrayBuffer:async()=>{reads++;return Buffer.from('{}');}});await tick();tree=view.render();assert.equal(validations,1);assert.ok(tree.some(n=>n.props.children==='Apply to draft'));
 tree=view.render(true);assert.equal(tree.find(n=>n.props.children==='Apply to draft').props.disabled,true,'active-run prop disables apply');
 tree=view.render();choose({name:'bad.json',size:16385,arrayBuffer:async()=>Buffer.from('')});await tick();tree=view.render();assert.ok(!tree.some(n=>n.props.children==='Apply to draft'),'a new invalid file removes the old valid preview');
 let finishRead;choose({name:'late.json',size:2,arrayBuffer:()=>new Promise(resolve=>finishRead=resolve)});view.close();finishRead(Buffer.from('{}'));await tick();assert.equal(validations,1,'closing during file read prevents native preview');assert.equal(view.afterClose(),0);
 let finishValidation;const late=importView({previewImport:()=>new Promise(resolve=>finishValidation=resolve),state:{error:null}});
 late.render().find(n=>n.type==='input').props.onChange({currentTarget:{files:[{name:'late.json',size:2,arrayBuffer:async()=>Buffer.from('{}')}],value:''}});await tick();late.close();finishValidation(preview);await tick();assert.equal(late.afterClose(),0,'closing during validation discards the late result');
 console.log('Python import: preview/apply, preserved baseline, invalid and stale drafts passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
