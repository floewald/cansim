const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {spawnSync} = require('node:child_process');
const vm = require('node:vm'), ts = require('typescript');
const example = require('../../../examples/servo-workbench/servo.bench.json');
function load(name, dependencies={}) {
 const exports={};
 const code=ts.transpileModule(fs.readFileSync(`src/reset/${name}`,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 function resolve(n) {
   if(dependencies[n])return dependencies[n];
   if(n.startsWith('./')){
     const base=n.slice(2);return load(base+(fs.existsSync('src/reset/'+base+'.ts')?'.ts':'.tsx'),dependencies);
   }
   return require(n);
 }
 vm.runInNewContext(code,{exports,require:resolve}); return exports;
}
const {projectPython}=load('pythonSource.ts');
const root=fs.mkdtempSync(path.join(os.tmpdir(),'cansim-source-roundtrip-'));
try {
 for (const cycle of [null,20]) {
  const draft=structuredClone(example);draft.name='Bench "quoted" · \\ path';draft.workspace.name='Old internal name';
  draft.workspace.actions[0].id='low-preset';draft.workspace.panel.widgets[0].action_id='low-preset';
  draft.workspace.panel.title='Panel "quoted" · Unicode';draft.virtual_cycle_ms=cycle;
  draft.workspace.panel.widgets[0].label='No code: "); __import__("os")';
  const before=JSON.stringify(draft), source=projectPython(draft),dir=path.join(root,String(cycle));
  fs.mkdirSync(path.join(dir,'config'),{recursive:true});fs.mkdirSync(path.join(dir,'panels'));
  fs.writeFileSync(path.join(dir,'config/workspace.py'),source.config);
  fs.writeFileSync(path.join(dir,'panels/main.py'),source.panel);
  const output=path.join(dir,'result.json');
  const run=spawnSync(process.platform === 'win32' ? 'python' : 'python3',['../../examples/motor-workspace/generate.py','--workspace',dir,'--output',output],{encoding:'utf8'});
  assert.equal(run.status,0,run.stderr);
  const actual=JSON.parse(fs.readFileSync(output));
  assert.equal(actual.name,draft.name);assert.deepEqual(actual.panel,draft.workspace.panel);
  assert.deepEqual(actual.actions,draft.workspace.actions);assert.equal(actual.status_period_ms,draft.workspace.status_period_ms);
  assert.equal(actual.version,cycle===null?2:3);assert.equal(actual.cyclic_command?.period_ms??null,cycle);
  assert.equal(JSON.stringify(draft),before,'viewing source cannot mutate the project');
 }
} finally {fs.rmSync(root,{recursive:true,force:true});}
// The schema remains the validator: unsupported sources cannot become Python code.
const invalid=structuredClone(example);invalid.workspace.panel.widgets[2].source='__import__("os").system("bad")';
assert.throws(()=>projectPython(invalid),/Unsupported signal/);
const React=require('react'),{renderToStaticMarkup}=require('react-dom/server');
const {NodeValues}=load('NodeValues.tsx');
const nodes=[{id:'controller',name:'Controller',role:'Host',target:550,position:null,raw:null},{id:'motor',name:'ECU',role:'Simulated',target:550,position:10,raw:'7'}];
const html=renderToStaticMarkup(React.createElement(NodeValues,{nodes,network:'Body CAN',onSelect:()=>{}}));
assert.match(html,/Body CAN/);assert.match(html,/0x100/);assert.match(html,/0x101/);
assert.match(html,/Command binding/);assert.match(html,/Requested target/);assert.match(html,/Latest received/);
assert.equal((html.match(/data-node-id=/g)||[]).length,2);
const later=renderToStaticMarkup(React.createElement(NodeValues,{nodes:nodes.map(n=>n.id==='motor'?{...n,position:20,raw:'9'}:n),network:'Body CAN',onSelect:()=>{}}));
assert.equal((later.match(/data-node-id=/g)||[]).length,2,'updates replace values, not node rows');
assert.match(later,/>20 </);assert.doesNotMatch(later,/>10 </);
let selected;const all=t=>!t||typeof t!=='object'?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
const tree=all(NodeValues({nodes,network:'Body CAN',onSelect:id=>selected=id}));
tree.find(n=>n.type==='button'&&n.props.children==='#7').props.onClick();assert.equal(selected,'7');
const {WorkbenchNavigation}=load('WorkbenchNavigation.tsx');
const fluent=require('@fluentui/react-components'),actions=[];
const navigation=all(WorkbenchNavigation({name:'Bench',dirty:false,workspace:'run',disabled:true,
 onWorkspace:id=>actions.push(id),onNew:()=>actions.push('new'),onOpen:()=>actions.push('open'),onSave:()=>actions.push('save'),onSource:()=>actions.push('source'),onSettings:()=>actions.push('settings')}));
assert.deepEqual(navigation.filter(n=>n.type===fluent.Tab).map(n=>n.props.value),['bench','tickets','run']);
assert.ok(navigation.filter(n=>n.type===fluent.MenuItem&&['New from motor example','Open project…','Save project version'].includes(n.props.children)).every(n=>n.props.disabled),'project mutation remains disabled during operations');
navigation.find(n=>n.type===fluent.TabList).props.onTabSelect(null,{value:'bench'});assert.deepEqual(actions,['bench'],'navigation has no execution side effect');
navigation.find(n=>n.props?.children==='Configuration source…').props.onClick();assert.deepEqual(actions,['bench','source']);
const {InterfaceCandidates}=load('BenchEditor.tsx',{'../desktopBridge':{invoke:()=>{throw Error('unexpected hardware access');}}});
const candidates=[{endpoint:'/dev/cu.very-long-unverified-endpoint',usb:{product:'USB bridge with a long product name'}},{endpoint:'/dev/other',usb:null}];
const candidateTree=all(InterfaceCandidates({candidates,endpoint:candidates[0].endpoint,onSelect:id=>actions.push(id)}));
assert.equal(candidateTree.filter(n=>n.type===fluent.Button).length,2);
candidateTree.find(n=>n.type===fluent.Button&&n.props['aria-pressed']===false).props.onClick();assert.equal(actions.at(-1),'/dev/other','selection changes intent only');
assert.match(renderToStaticMarkup(React.createElement(InterfaceCandidates,{candidates,endpoint:'',onSelect:()=>{}})),/USB bridge with a long product name/);
console.log('Workbench refinement: real Python generation, inert source, expandable message values and raw selection passed.');
