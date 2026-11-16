const assert = require('node:assert/strict');
const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
const ts = require('typescript'), React = require('react');
const example = require('../../../examples/servo-workbench/servo.bench.json');

// Drive real component handlers with a controlled native boundary. A separate
// application/native test owns frame delivery and document validation.
let active;
const hooks = {...React,
  useState(initial) {
    const host = active, index = host.cursor++;
    if (!(index in host.slots)) host.slots[index] = typeof initial === 'function' ? initial() : initial;
    return [host.slots[index], next => {host.slots[index] = typeof next === 'function' ? next(host.slots[index]) : next;}];
  },
  useRef(initial) {const host = active, index = host.cursor++; return host.slots[index] ??= {current: initial};}
};
const modules = {};
function load(file) {
  if (modules[file]) return modules[file];
  const exports = {};
  const source = fs.readFileSync(path.join('src/reset',file),'utf8');
  const code = ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
  function resolve(name) {
    if (name === 'react') return hooks;
    if (name === '../desktopBridge') return {invoke:()=>{throw Error('unexpected desktop call');}};
    if (name.startsWith('./')) {
      const base = name.slice(2);
      return load(fs.existsSync(path.join('src/reset',base+'.ts')) ? base+'.ts' : base+'.tsx');
    }
    return require(name);
  }
  vm.runInNewContext(code,{exports,require:resolve,structuredClone,crypto:globalThis.crypto});
  return modules[file] = exports;
}
const all = n => !React.isValidElement(n) ? [] : [n,...React.Children.toArray(n.props.children).flatMap(all)];
function mount(Component,props) {
  const host = {slots:[],cursor:0};
  return () => {active = host; host.cursor = 0; return all(Component(props()));};
}
const byText = (tree,text) => tree.find(n=>n.props.children === text);
const byLabel = (tree,text) => tree.find(n=>n.props['aria-label'] === text);
const input = (tree,label,value) => {
  const field = tree.find(n=>n.props.label === label);
  assert.ok(field,label); field.props.children.props.onChange(null,{value});
};
const tick = () => new Promise(resolve=>setImmediate(resolve));

(async()=>{
  const {ProjectStore} = load('project.ts');
  const {BenchNodeDialog} = load('BenchNodeDialog.tsx');
  const {BenchTopology} = load('BenchTopology.tsx');
  const {BenchEditor,BenchCommands} = load('BenchEditor.tsx');
  const {NetworkCheckResult} = load('NetworkCheckResult.tsx');
  const calls = [];
  let rejectCommit = false, releaseCheck;
  const store = new ProjectStore(async (command,args)=>{
    calls.push(command);
    if(command === 'prepare_servo_workbench') {
      if(rejectCommit) throw Error('reserved CAN ID');
      return {document:args.document,physicalIssue:'No gateway'};
    }
    assert.equal(command,'check_servo_bench_network');
    return new Promise(resolve=>{releaseCheck=resolve;});
  },example);
  let selected = null;
  function dialog(node=null) {
    return mount(BenchNodeDialog,()=>({project:store.state.draft,node,store,disabled:false,onCancel:()=>{},onApplied:id=>{selected=id;}}));
  }
  async function add(name,role,id,data) {
    const render=dialog();
    input(render(),'Node name',name);
    input(render(),'Behavior',role);
    if(role==='on_demand') {
      input(render(),'CAN ID (hex)',id);
      input(render(),'Data bytes (hex)',data);
    }
    byText(render(),'Add to bench').props.onClick(); await tick();
    return store.state.draft.nodes.find(n=>n.id===selected);
  }
  assert.equal(store.state.draft.version,1);assert.equal(store.state.draft.nodes,undefined);
  const first = await add('Emitter A','on_demand','300','01 A0');
  const second = await add('Emitter B','on_demand','301','');
  const listener = await add('Monitor','monitor');
  assert.equal(store.state.draft.version,3);
  assert.deepEqual(JSON.parse(JSON.stringify(first.message)),{can_id:768,data:[1,160]});
  assert.equal(second.message.data.length,0,'empty input is an intentional zero-byte frame');
  assert.equal(listener.message,null);
  assert.equal(new Set(store.state.draft.nodes.map(n=>n.id)).size,3);
  const periodic=dialog(first); input(periodic(),'Behavior','periodic'); input(periodic(),'Period (ms)','250');
  byText(periodic(),'Apply changes').props.onClick(); await tick();
  assert.deepEqual(JSON.parse(JSON.stringify(store.state.draft.nodes[0].behavior)),{kind:'periodic',period_ms:250});
  const response=dialog(store.state.draft.nodes[0]); input(response(),'Behavior','receive'); input(response(),'Trigger CAN ID (hex)','302');
  byText(response(),'Apply changes').props.onClick(); await tick();
  assert.deepEqual(JSON.parse(JSON.stringify(store.state.draft.nodes[0].behavior)),{kind:'receive',trigger_can_id:770});

  const edit = dialog(first);
  input(edit(),'Node name','Renamed emitter');
  input(edit(),'Data bytes (hex)','0G');
  byText(edit(),'Apply changes').props.onClick();await tick();
  assert.ok(edit().some(n=>n.props.role==='alert'));assert.equal(store.state.draft.nodes[0].name,'Emitter A');
  input(edit(),'Data bytes (hex)','FF');
  input(edit(),'CAN ID (hex)','100');rejectCommit=true;
  byText(edit(),'Apply changes').props.onClick();await tick();
  assert.equal(store.state.draft.nodes[0].name,'Emitter A','canonical validator rejects the whole candidate');
  rejectCommit=false;input(edit(),'CAN ID (hex)','300');
  byText(edit(),'Apply changes').props.onClick();await tick();
  assert.equal(store.state.draft.nodes[0].name,'Renamed emitter');assert.equal(store.state.draft.nodes[0].id,first.id);
  // FD payloads retain all bytes, and illegal lengths cannot commit.
  const bench=mount(BenchEditor,()=>({project:store.state.draft,store,selected:null,onSelect:()=>{},onEditNode:()=>{},disabled:false,onGateway:()=>{}}));
  input(bench(),'Network mode','fd');await tick();
  assert.equal(store.state.draft.version,4);assert.equal(store.state.draft.can_mode,'fd');
  assert.equal(store.state.draft.gateway,null);assert.equal(store.state.draft.virtual_cycle_ms,null);
  const fd=dialog(store.state.draft.nodes[0]); input(fd(),'Frame format','fd');
  input(fd(),'Data bytes (hex)',Array(9).fill('AA').join(' '));
  byText(fd(),'Apply changes').props.onClick();await tick();
  assert.ok(fd().some(n=>n.props.role==='alert'),'nine FD bytes are rejected');
  input(fd(),'Data bytes (hex)',Array(12).fill('AA').join(' '));
  input(fd(),'Bit rate switch','true');input(fd(),'Error state indicator','true');
  byText(fd(),'Apply changes').props.onClick();await tick();
  assert.equal(store.state.draft.nodes[0].message.data.length,12);
  assert.equal(store.state.draft.nodes[0].message.fd.bit_rate_switch,true);
  const noTruncate=dialog(store.state.draft.nodes[0]);input(noTruncate(),'Frame format','classic');
  byText(noTruncate(),'Apply changes').props.onClick();await tick();
  assert.equal(store.state.draft.nodes[0].message.data.length,12,'switching format cannot truncate');
  store.edit(d=>{d.version=3;delete d.can_mode;d.nodes[0].message={can_id:768,data:[255]};});
  const topology = mount(BenchTopology,()=>({project:store.state.draft,store,selected,onSelect:id=>{selected=id;},disabled:false,onGateway:()=>{}}));
  const tile = tree=>byLabel(tree,'Select Renamed emitter; arrow keys move');
  assert.equal(tile(topology()).props.tabIndex,0);
  selected=null;tile(topology()).props.onKeyDown({key:'Enter',preventDefault(){}});assert.equal(selected,first.id);
  const before=store.state.draft.placement.find(p=>p.id===first.id);
  tile(topology()).props.onKeyDown({key:'ArrowRight',preventDefault(){}});await tick();
  assert.equal(store.state.draft.placement.find(p=>p.id===first.id).x,before.x+2);
  const pending = store.checkNetwork();
  store.edit(d=>{d.network='Wrong network';});
  assert.equal(store.state.draft.network,example.network);
  const raw = {sequence:'1',at_ns:'1000000',source_participant:first.id,source_port:'can',network_id:'bench-can',frame:{identifier:768,dlc:1,data:[255]}};
  const result = {network:example.network,observations:[raw],deliveries:[{participant_id:listener.id,port_id:'can',received_frames:1}]};
  releaseCheck(result);await pending;
  assert.ok(store.state.networkCheck);
  const rows = all(NetworkCheckResult({project:store.state.draft,report:store.state.networkCheck}));
  assert.ok(byText(rows,first.id),'show exact source alongside its label');assert.ok(byText(rows,listener.id));
  assert.ok(byText(rows,'0x300'));assert.ok(byText(rows,'FF'));
  const repeat=store.checkNetwork();assert.equal(store.state.networkCheck,null,'pending check clears earlier evidence');
  releaseCheck(result);await repeat;
  const inspect = disabled=>{
    const render=mount(BenchEditor,()=>({project:store.state.draft,store,selected:listener.id,onSelect:id=>{selected=id;},onEditNode:()=>{},disabled,onGateway:()=>{}}));
    const resultPanel=render().find(n=>n.type===NetworkCheckResult);assert.ok(resultPanel);
    resultPanel.props.onDismiss();return render();
  };
  assert.ok(byText(inspect(true),'Remove node').props.disabled);
  byText(inspect(false),'Remove node').props.onClick();await tick();
  assert.ok(!store.state.draft.placement.some(p=>p.id===listener.id));
  assert.equal(store.state.networkCheck,null);
  assert.equal(store.state.draft.nodes.length,2);
  const again=store.checkNetwork();releaseCheck(result);await again;
  store.edit(d=>{d.network='Body CAN';});
  assert.equal(store.state.networkCheck,null,'any draft edit invalidates check evidence');
  const toolbar=disabled=>all(BenchCommands({store,disabled,onAdd:()=>{},onGateway:()=>{},onRun:()=>{}}));
  assert.equal(toolbar(false).filter(n=>n.props.children==='Add node').length,1);
  assert.ok(byText(toolbar(true),'Add node').props.disabled);
  assert.ok(!toolbar(false).some(n=>n.props.children==='Check network · Virtual'),'v3 uses the real measurement');
  const lockedCheck=store.checkNetwork();store.setRunLock(true);
  const current=store.state.draft;store.reset(example);
  const count=calls.length;await store.checkNetwork();assert.equal(calls.length,count);assert.equal(store.state.draft,current);
  store.setRunLock(false);releaseCheck(result);await lockedCheck;assert.equal(store.state.networkCheck,null);
  let resolveOperation;
  const slow=new ProjectStore(()=>new Promise(resolve=>{resolveOperation=resolve;}),example);
  const alternate={...example,name:'Other project'};
  for(const action of ['open','save','preview','commit']){
    const pending=action==='open'?slow.open('other'):action==='save'?slow.save():action==='preview'?slow.previewImport('{}'):slow.commit(alternate);
    slow.setRunLock(true);slow.setRunLock(false);
    resolveOperation({id:'other',document:JSON.stringify(alternate)});
    const outcome=await pending;
    if(action==='preview')assert.equal(outcome,null);
    assert.equal(slow.state.savedId,null);assert.equal(slow.state.baseline,null);
    assert.equal(slow.state.draft.name,example.name,`discard a late ${action} reply after an externally started/stopped run`);
  }
  console.log('Bench nodes: validated add/edit/move/remove, two publishers, listener, zero-byte frame, isolated command and stale-result handling passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
