// Real writer/reader DTO -> actual inspector and chart. Only IPC is faked.
const fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const assert=require("node:assert/strict"),ts=require("typescript"),React=require("react");
const {renderToStaticMarkup}=require("react-dom/server");
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/guarded-v2-saved-pages.json"),"utf8"));
function harness(preview=false){
  let cursor=0,props={attemptId:"saved-fixture",eligible:true};const hooks=[],effects=[],calls=[],pending=[],cache=new Map();
  const fakeReact={...React,
    useState(initial){const i=cursor++;if(!(i in hooks))hooks[i]=initial;return[hooks[i],v=>hooks[i]=typeof v==="function"?v(hooks[i]):v];},
    useRef(initial){const i=cursor++;return hooks[i]??={current:initial};},
    useEffect(callback,deps){const i=cursor++,old=hooks[i];if(!old||deps.some((v,j)=>v!==old.deps[j])){old?.cleanup?.();const e={deps};hooks[i]=e;effects.push(()=>e.cleanup=callback());}},
  };
  function load(file){if(cache.has(file))return cache.get(file);const exports={};cache.set(file,exports);
    const code=ts.transpileModule(fs.readFileSync(path.join(__dirname,"../src",file),"utf8"),{compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
    vm.runInNewContext(code,{exports,require(name){
      if(name==="react")return file==="GuardedSavedRecording.tsx"?fakeReact:React;
      if(name==="./desktopBridge")return{browserPreview:preview,invoke(command,args){calls.push({command,args});return new Promise((resolve,reject)=>pending.push({resolve,reject}));}};
      if(name.startsWith("./")){const base=name.slice(2);return load(fs.existsSync(path.join(__dirname,"../src",base+".tsx"))?base+".tsx":base+".ts");}
      return require(name);
    }});return exports;
  }
  const component=load("GuardedSavedRecording.tsx");
  const all=t=>!t||typeof t!=="object"?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
  const render=()=>{cursor=0;const t=component.GuardedSavedRecording(props);while(effects.length)effects.shift()();return t;};
  return{calls,pending,render,html:()=>renderToStaticMarkup(render()),node:(type,label)=>all(render()).find(n=>n.type===type&&(n.props["aria-label"]===label||n.props.children===label)),
    chart:()=>all(render()).find(n=>n.type?.name==="PhysicalMotorChart"),
    change(next){props={...props,...next};render();},unmount:()=>hooks.forEach(h=>h?.cleanup?.())};
}
const click=(h,label)=>h.node("button",label).props.onClick();
const open=async(h,page=fixture.small)=>{const run=click(h,"Open saved recording");h.pending.shift().resolve(page);await run;};
(async()=>{
  const h=harness();h.render();assert.equal(h.calls.length,0,"mount is passive");
  const first=click(h,"Open saved recording"),duplicate=click(h,"Open saved recording");assert.equal(h.calls.length,1);
  assert.equal(h.calls[0].command,"inspect_guarded_v2_recording");
  assert.equal(h.calls[0].args.startRecord,"0");assert.equal(h.calls[0].args.attemptId,"saved-fixture");
  h.pending.shift().resolve(fixture.small);await first;await duplicate;
  assert.match(h.html(),/Finalized/);assert.match(h.html(),/synthetic terminal source fault/);
  assert.match(h.html(),/Stop: not confirmed/);assert.match(h.html(),/omitted records\/bytes: 3\/7/);
  assert.match(h.html(),/9007199254740993/);assert.match(h.html(),/Historical/);
  assert.match(h.html(),/Segment-relative device time/);assert.match(h.html(),/data-raw-sequence="2"/);
  assert.equal(h.chart().props.samples.length,2,"extended same-numeric-ID remains raw, not motor data");
  h.chart().props.onSelect("2");assert.match(h.html(),/Selected saved record 2/);
  h.node("tr","Saved record 1").props.onClick();assert.match(h.html(),/Selected saved record 1/);
  h.node("tr","Saved record 2").props.onKeyDown({key:"Enter",preventDefault(){}});assert.match(h.html(),/Selected saved record 2/);
  assert.equal(h.calls.length,1,"row and chart selection cannot fetch or transmit");
  await open(h,fixture.empty);assert.match(h.html(),/0 verified records/);assert.match(h.html(),/No motor status observations retained/);
  assert.equal(h.chart().props.samples.length,0,"empty is not a zero-valued motor sample");
  // Full first page reconstructed from the same producer row; final page is
  // the unmodified real 130-record writer/reader fixture.
  const firstPage={...fixture.lastPage,startRecord:"0",nextRecord:"128",records:Array.from({length:128},(_,i)=>({...fixture.lastPage.records[0],recordIndex:String(i),frame:{...fixture.lastPage.records[0].frame,recordIndex:String(i)}})),motorSamples:[]};
  await open(h,firstPage);
  const next=click(h,"Next saved page");assert.equal(h.calls.at(-1).args.startRecord,"128");
  assert.doesNotMatch(h.html(),/Selected saved record 1/);
  h.pending.shift().resolve(fixture.lastPage);await next;
  assert.equal(h.chart().props.samples.length,2,"replace page, never append");
  assert.equal(h.node("button","Next saved page").props.disabled,true);
  const previous=click(h,"Previous saved page");assert.equal(h.calls.at(-1).args.startRecord,"0");h.pending.shift().resolve(firstPage);await previous;
  assert.equal(h.chart().props.samples.length,0,"chart history is page-local");
  for(const recovery of ["Incomplete","Damaged"]){await open(h,{...fixture.small,recovery,summary:null});assert.match(h.html(),new RegExp(recovery));assert.match(h.html(),/Stop, faults and retention: unknown/);}
  const failed=click(h,"Open saved recording");h.pending.shift().reject("synthetic read failure");await failed;
  assert.match(h.html(),/synthetic read failure/);assert.doesNotMatch(h.html(),/9007199254740993/);assert.equal(h.chart(),undefined);
  for(const mutation of [p=>({...p,attemptId:"foreign"}),p=>({...p,startRecord:"128"}),p=>({...p,records:Array(129).fill(p.records[0])}),p=>({...p,nextRecord:"9007199254740993"})]){
    const run=click(h,"Open saved recording");h.pending.shift().resolve(mutation(fixture.small));await run;assert.match(h.html(),/Invalid saved recording page/);assert.equal(h.chart(),undefined);
  }
  const late=click(h,"Open saved recording"),reply=h.pending.shift(),oldHandler=h.node("button","Open saved recording").props.onClick;
  h.change({attemptId:"replacement"});reply.resolve(fixture.small);await late;
  assert.equal(h.chart(),undefined);const count=h.calls.length;await oldHandler();assert.equal(h.calls.length,count,"stale event cannot inspect replacement");
  h.change({attemptId:"saved-fixture"});await open(h);
  h.change({eligible:false});assert.equal(h.chart(),undefined);await click(h,"Open saved recording");assert.equal(h.calls.length,count+1,"live/busy writer cannot be inspected");
  h.change({eligible:true});const oldRead=click(h,"Open saved recording"),oldReply=h.pending.shift();
  h.change({eligible:false});h.change({eligible:true});await open(h,{...fixture.small,recovery:"Damaged",summary:null});
  oldReply.resolve(fixture.small);await oldRead;assert.match(h.html(),/Damaged/);assert.doesNotMatch(h.html(),/synthetic terminal source fault/);
  h.change({eligible:true});const gone=click(h,"Open saved recording"),goneReply=h.pending.shift();h.unmount();goneReply.resolve(fixture.small);await gone;
  assert.equal(h.chart(),undefined,"unmount invalidates presentation, not native file I/O");
  assert.ok(h.calls.every(c=>c.command==="inspect_guarded_v2_recording"));
  const browser=harness(true);browser.render();assert.equal(browser.node("button","Open saved recording").props.disabled,true);await click(browser,"Open saved recording");assert.equal(browser.calls.length,0);
  console.log("Saved recording inspector passed: real producer DTO/chart, exact clocks, pages, historical recovery, local selection, duplicate/stale/error/unmount and browser refusal.");
})().catch(e=>{console.error(e);process.exitCode=1;});
