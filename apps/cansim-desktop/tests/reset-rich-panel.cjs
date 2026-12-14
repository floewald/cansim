const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript'),React=require('react'),fluent=require('@fluentui/react-components');
const localValues=new Map(),localStorage={getItem:k=>localValues.get(k)??null,setItem:(k,v)=>localValues.set(k,v)};
function load(file,deps={}){const exports={};vm.runInNewContext(ts.transpileModule(fs.readFileSync(file,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports,structuredClone,localStorage,require:n=>deps[n]??require(n)});return exports;}
let staged,called=[];const {TargetInputControl,ValueGauge}=load('src/reset/PanelControls.tsx',{'react':{...React,useState:initial=>[staged??initial,v=>staged=v]}});
const all=t=>!t||typeof t!=='object'?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
const w={kind:'targetInput',label:'Target',inputId:'target',minimum:400,maximum:600,step:5,initial:500,value:null};
const render=(enabled=true)=>all(TargetInputControl({widget:w,enabled,onSend:(...args)=>called.push(args)}));
let tree=render();tree.find(n=>n.type==='input'&&n.props.type==='range').props.onChange({target:{value:'550'}});assert.equal(called.length,0,'dragging stages only');
render(false).find(n=>n.type===fluent.Button).props.onClick();assert.equal(called.length,0,'staged value cannot bypass host eligibility');
tree=render();tree.find(n=>n.type===fluent.Button).props.onClick();assert.deepEqual(called,[['target',550]]);
tree.find(n=>n.type==='input'&&n.props.type==='number').props.onChange({target:{value:'552'}});render().find(n=>n.type===fluent.Button).props.onClick();assert.equal(called.length,1,'off-step values never send');
tree.find(n=>n.type==='input'&&n.props.type==='number').props.onChange({target:{value:''}});assert.equal(render().find(n=>n.type===fluent.Button).props.disabled,true);
assert.equal(all(ValueGauge({label:'Position',value:null,minimum:0,maximum:1000})).some(n=>n.type==='meter'),false,'no sample is not a zero gauge');
assert.equal(all(ValueGauge({label:'Position',value:10,minimum:0,maximum:1000})).find(n=>n.type==='meter').props.value,10);
// Real Python source export/generation roundtrip with the richer vocabulary.
const path=require('node:path'),os=require('node:os'),{spawnSync}=require('node:child_process');const root=fs.mkdtempSync(path.join(os.tmpdir(),'cansim-rich-'));
try{const project=structuredClone(require('../../../examples/servo-workbench/servo.bench.json'));project.workspace=require('../../../examples/motor-workspace/rich-servo.workspace.json');const {projectPython}=load('src/reset/pythonSource.ts');const source=projectPython(project);fs.mkdirSync(path.join(root,'config'));fs.mkdirSync(path.join(root,'panels'));fs.writeFileSync(path.join(root,'config/workspace.py'),source.config);fs.writeFileSync(path.join(root,'panels/main.py'),source.panel);const output=path.join(root,'rich.json');const run=spawnSync(process.platform === 'win32' ? 'python' : 'python3',['../../examples/motor-workspace/generate.py','--workspace',root,'--output',output],{encoding:'utf8'});assert.equal(run.status,0,run.stderr);assert.deepEqual(JSON.parse(fs.readFileSync(output)).panel,project.workspace.panel);}finally{fs.rmSync(root,{recursive:true,force:true});}
console.log('Rich panel: stage versus Send, host/step gates, no-sample gauge and real Python roundtrip passed.');

(async()=>{
 const {ProjectStore}=load('src/reset/project.ts');
 const initial=require('../../../examples/servo-workbench/servo.bench.json');
 const saved=new Map();let sequence=0;
 const store=new ProjectStore(async(command,args)=>{
  if(command==='save_servo_workbench'){const id=`version-${++sequence}`;saved.set(id,args.document);return {id,document:args.document};}
  if(command==='open_servo_workbench')return {id:args.id,document:saved.get(args.id)};
  throw Error(`Unexpected native operation ${command}`);
 },initial);
 store.linkSourceFolder('/workspace/original');await store.save();const first=store.state.savedId;
 store.edit(p=>{p.name='Second version';});await store.save();const second=store.state.savedId;
 store.linkSourceFolder('/workspace/second');const before=JSON.stringify(store.state.draft);
 assert.equal(store.dirty,false,'folder metadata does not alter the native draft');
 assert.equal(saved.get(second),before);store.reset(initial);assert.equal(store.state.sourceFolder,null);
 await store.open(first);assert.equal(store.state.sourceFolder,'/workspace/original','version link must not follow later version');
 await store.open(second);assert.equal(store.state.sourceFolder,'/workspace/second');
 assert.equal(JSON.stringify(store.state.draft),before,'source navigation never imports a different panel');
 console.log('Source folder: links follow exact saved versions without changing portable definitions.');
})().catch(error=>{console.error(error);process.exitCode=1;});
