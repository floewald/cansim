const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript'),React=require('react');
let context;const hooks={...React,createContext:()=>({}),useContext:()=>context};const exports_={};
const code=ts.transpileModule(fs.readFileSync('src/reset/RunViews.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
const configuredViews={};
vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/configuredViews.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports:configuredViews,require});
vm.runInNewContext(code,{exports:exports_,require:name=>name==='react'?hooks:name==='./configuredViews'?configuredViews:name.startsWith('.')?{}:require(name)});
const all=n=>!React.isValidElement(n)?[]:[n,...React.Children.toArray(n.props.children).flatMap(all)];
const sent=[];let selected;context={configuredMode:true,mode:'virtual',configured:{report:{running:true,network:'Body CAN',observations:[{sequence:3,time_ns:1000000,source:'lock_switch',can_id:769,data:[1]}],receivers:[],decisions:[{node_id:'door_ecu',input_sequence:3,verdict:'accepted',last_accepted_sequence:3}]},busy:false,uncertain:false},configuredSession:{operate:o=>sent.push(o)},project:{network:'Body CAN',nodes:[{id:'lock_switch',name:'Lock',message:{can_id:769,data:[1]},behavior:{kind:'on_demand'}},{id:'door_ecu',name:'Door ECU',message:null,behavior:{kind:'monitor'}}]},select:s=>selected=s,physical:{snapshot:null},virtual:{snapshot:null}};
const controls=all(exports_.runComponents.controls());controls.find(n=>n.props.children==='Lock').props.onClick();assert.equal(sent[0].nodeId,'lock_switch');
const trace=all(exports_.runComponents.signals());trace.find(n=>n.props.children?.[1]===3&&n.props.onClick)?.props.onClick();
assert.ok(trace.some(n=>n.props.children==='Door ECU · accepted'),'receiver decision is shown with its observed input');
assert.equal(selected,'3');
console.log('Configured views: named button and receiver result on actual trace passed.');

context.configured.report.project={panel:{title:'Customer panel',control_node:'lock_switch',control_label:'Lock now',value_label:'Door state'},signal_samples:[{signal:'LockState',source:'door_ecu',label:'Locked',sequence:7}]};
const panel=all(exports_.runComponents.controls());assert.ok(panel.some(n=>n.props.children==='Customer panel'));panel.find(n=>n.props.children==='Lock now').props.onClick();assert.equal(sent[1].nodeId,'lock_switch');panel.find(n=>n.props.children==='Locked').props.onClick();assert.equal(selected,'7');

context.configured.report.observations=[{sequence:4,time_ns:0,source:'lock_switch',can_id:769,data:Array(12).fill(0xAB),frame_form:'fd_data',dlc:9,fd_flags:{bit_rate_switch:true,error_state_indicator:false}}];
const fdTrace=all(exports_.runComponents.signals());
assert.ok(fdTrace.some(n=>typeof n.props.children==='string'&&n.props.children.includes('FD · DLC 9 · BRS on · ESI off')),'FD metadata is visible');
assert.ok(fdTrace.some(n=>n.props.children===Array(12).fill('AB').join(' ')),'complete FD payload is visible');
