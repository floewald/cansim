const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
function load(file,deps={}){const exports={};vm.runInNewContext(ts.transpileModule(fs.readFileSync(file,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports,setTimeout,require:n=>deps[n]??require(n)});return exports;}
const model=load('src/VirtualWorkspaceRecordings.tsx',{'./desktopBridge':{},'./EngineeringChart':{}});
const {RecordingReview}=load('src/reset/recordingReader.ts',{'../VirtualWorkspaceRecordings':model});
const fixture=require('./fixtures/virtual-recording-workspace.json');
const opened=()=>structuredClone(fixture.opened);
(async()=>{
 for(const failure of ['none','timeout','pollError','invalidPage','foreignJob']){
  let ready=failure==='none'||failure==='invalidPage',calls=[],failPoll=failure==='pollError',foreign=failure==='foreignJob';
  const review=new RecordingReview(async(command,args)=>{calls.push([command,args]);
   if(command==='discover_virtual_recordings')return {...opened(),id:'fixture-instance:job:1',kind:'discoverRecordings',page:null,inspectionId:null,catalog:[{id:'catalog-1',label:'Saved run'}]};
   if(command==='open_virtual_catalog_recording'){const j=opened();if(failure==='invalidPage')j.page.profile='wrong';return ready?j:{...j,state:'running',page:null,inspectionId:null};}
   if(command==='get_virtual_workspace_job'){if(failPoll){failPoll=false;throw Error('lost poll');}if(foreign){foreign=false;return {...opened(),id:'foreign:job:5'};}return ready?opened():{...opened(),state:'running',page:null,inspectionId:null};}
   if(command==='close_virtual_recording_inspection')return;
   throw Error(`Unexpected command ${command}`);
  },async()=>{},2);
  await review.discover();await review.open('catalog-1');
  if(['timeout','pollError','foreignJob'].includes(failure)){
   assert.equal(review.state.pending,true,failure);assert.equal(await review.close(),false);
   await review.open('catalog-1');assert.equal(calls.filter(([c])=>c==='open_virtual_catalog_recording').length,1,'pending read cannot acquire another handle');
   ready=true;await review.checkStatus();
  }
  if(failure==='invalidPage'){assert.equal(review.state.page,null);assert.ok(review.state.error);}
  else assert.equal(review.state.page.recordingId,fixture.opened.page.recordingId);
  assert.equal(await review.close(),true,failure);assert.equal(calls.filter(([c])=>c==='close_virtual_recording_inspection').length,1,'every acquired inspection is released, including malformed page');
  assert.ok(calls.every(([c])=>!c.startsWith('control_')&&!c.startsWith('load_')),'review never calls a run operation');
 }
 console.log('Saved review: real native pages, pending/foreign/lost replies, invalid-page ownership and exact handle release passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
