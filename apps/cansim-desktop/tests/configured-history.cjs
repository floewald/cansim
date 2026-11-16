const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exports_={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/configuredArchives.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exports_,require});
const {ConfiguredArchives}=exports_;
(async()=>{
 let resolve, calls=[];
 const a=new ConfiguredArchives(async(command,args)=>{
  calls.push([command,args]);
  if(command==='open_configured_recording')return {id:'open:'+args.recordingId,kind:'open',phase:'complete',result:{recording_id:args.recordingId},error:null};
  if(command==='list_configured_recordings')return {id:'list',kind:'list',phase:'complete',result:{recordings:[]},error:null};
  if(command==='query_configured_recording')return new Promise(r=>resolve=r);
  throw Error(command);
 });
 const reply=(query,recording_id='A')=>({query,job_id:query.job_id,recording_id,rows:[{sequence:'9007199254740993',time_ns:'9007199254740993',source:'door',can_id:256,data:[1]}],retained:200,matched:129,next_offset:128,has_more:true});
 await a.open('A');await a.list();
 a.editHistory({source:'door',canId:'0x100',fromNs:'9007199254740993',toNs:''});
 let pending=a.queryHistory();let query=calls.at(-1)[1].query;
 assert.equal(query.job_id,'open:A','latest list job must never replace open identity');
 assert.equal(query.filter.from_ns,'9007199254740993');assert.equal(query.filter.can_id,256);
 resolve(reply(query));await pending;assert.equal(a.state.history.rows[0].time_ns,'9007199254740993');
 pending=a.queryHistory(128);query=calls.at(-1)[1].query;
 a.editHistory({source:'changed',canId:'',fromNs:'',toNs:''});assert.equal(a.state.history,null);
 resolve(reply(query));await pending;assert.equal(a.state.history,null,'late reply must not restore old filter');
 pending=a.queryHistory();query=calls.at(-1)[1].query;
 await a.open('B');resolve(reply(query));await pending;assert.equal(a.state.history,null,'late reply must not restore another recording');
 pending=a.queryHistory();query=calls.at(-1)[1].query;
 resolve(reply(query));await pending;assert.match(a.state.historyError,/identity/);assert.equal(a.state.history,null);
 a.editHistory({source:'',canId:'0x800',fromNs:'',toNs:''});const before=calls.length;
 await a.queryHistory();assert.equal(calls.length,before);assert.match(a.state.historyError,/CAN/);
 a.editHistory({source:'',canId:'',fromNs:'2',toNs:'1'});await a.queryHistory();assert.equal(calls.length,before);assert.match(a.state.historyError,/range/);
 console.log('Configured history: immutable open identity, exact time, invalid filters and late result rejection passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});

// Exercise the real browser component's binding to the shared query service.
(async()=>{
 const jsx=(type,props)=>({type,props:props??{}});let requests=[];
 const result={query:null,job_id:'open:A',recording_id:'A',rows:[],retained:7,matched:0,next_offset:0,has_more:false};
 const invoke=async(command,args)=>{
  requests.push([command,args]);
  if(command==='open_configured_recording')return {id:'open:A',kind:'open',phase:'complete',result:{recording_id:'A',state:{network:'Body',observations:[],document_sha256:'hash'}}};
  if(command==='query_configured_recording')return {...result,query:args.query};
  throw Error(command);
 };
 const exported={};const deps={react:{useSyncExternalStore:(_,get)=>get(),useEffect:()=>{}},'react/jsx-runtime':{jsx,jsxs:jsx,Fragment:'fragment'},'@fluentui/react-components':{Button:'button',Input:'input',Field:'field'},'../desktopBridge':{invoke},'./configuredArchives':exports_};
 vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/ConfiguredRecordingBrowser.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports:exported,require:n=>deps[n]??require(n)});
 const {configuredArchives:a,ConfiguredRecordingBrowser:View}=exported;
 await a.open('A');
 const all=n=>Array.isArray(n)?n.flatMap(all):n&&typeof n==='object'?[n,...all(n.props?.children)]:[];
 let tree=View();let elements=all(tree);
 const field=elements.find(n=>n.type==='field'&&n.props.label==='CAN ID · decimal or 0x');
 field.props.children.props.onChange(null,{value:'0x100'});
 const apply=elements.find(n=>n.type==='button'&&n.props.children==='Apply filters');
 apply.props.onClick();await new Promise(r=>setImmediate(r));
 assert.equal(requests.at(-1)[1].query.filter.can_id,256);
 tree=View();elements=all(tree);
 assert.ok(JSON.stringify(tree).includes('No matching observations in this saved snapshot'));
 assert.equal(elements.find(n=>n.type==='button'&&n.props.children==='Next').props.disabled,true);
 assert.equal(elements.find(n=>n.type==='button'&&n.props.children==='Previous').props.disabled,true);
 result.rows=[{sequence:'1',time_ns:'0',source:'fd-node',can_id:768,data:Array(12).fill(171),frame_form:'fd_data',dlc:9,fd_flags:{bit_rate_switch:true,error_state_indicator:false}}];result.matched=1;result.next_offset=1;
 await a.queryHistory();tree=View();assert.ok(JSON.stringify(tree).includes('FD · DLC 9 · BRS on · ESI off'));assert.ok(JSON.stringify(tree).includes(Array(12).fill('ab').join(' ')));
 console.log('Configured browser: actual filter controls, empty-result scope and bounded navigation passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
