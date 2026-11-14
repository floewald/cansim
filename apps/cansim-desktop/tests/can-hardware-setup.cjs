// Real native configuration DTO -> actual editor and connection selector.
// Only desktop IPC is faked. Configuration does not operate physical hardware.
const fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const assert=require("node:assert/strict"),ts=require("typescript"),React=require("react");
const {renderToStaticMarkup}=require("react-dom/server");
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/can-hardware-setup.json"),"utf8"));
function harness(component="CanHardwareSetup",preview=false){
  let cursor=0,props={disabled:false,value:"",onChange:s=>connections.push(s),connectAllowed:true,onConnect:async s=>connections.push(s)};
  const hooks=[],effects=[],calls=[],pending=[],connections=[],exports={};
  const code=ts.transpileModule(fs.readFileSync(path.join(__dirname,"../src/CanHardwareSetup.tsx"),"utf8"),{compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
  vm.runInNewContext(code,{exports,require(name){
    if(name==="react")return{...React,
      useState(initial){const i=cursor++;if(!(i in hooks))hooks[i]=typeof initial==="function"?initial():initial;return[hooks[i],v=>hooks[i]=typeof v==="function"?v(hooks[i]):v];},
      useRef(initial){const i=cursor++;return hooks[i]??={current:initial};},
      useEffect(callback,deps){const i=cursor++,old=hooks[i];if(!old||deps.some((v,j)=>v!==old.deps[j])){old?.cleanup?.();const e={deps};hooks[i]=e;effects.push(()=>e.cleanup=callback());}},
    };
    if(name==="./desktopBridge")return{browserPreview:preview,invoke(command,args){calls.push({command,args});return new Promise((resolve,reject)=>pending.push({resolve,reject}));}};
    return require(name);
  }});
  const all=t=>!t||typeof t!=="object"?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
  const render=()=>{cursor=0;const t=exports[component](props);while(effects.length)effects.shift()();return t;};
  return{calls,pending,connections,render,html:()=>renderToStaticMarkup(render()),node:(type,label)=>all(render()).find(n=>n.type===type&&(n.props["aria-label"]===label||React.Children.toArray(n.props.children).join("")===label)),change(next){props={...props,...next};render();},unmount:()=>hooks.forEach(h=>h?.cleanup?.())};
}
const click=(h,label)=>h.node("button",label === "Connect configured capture" ? "Start configured measurement" : label).props.onClick();
const change=(h,type,label,value)=>h.node(type,label).props.onChange({target:{value}});
const refresh=async(h,value=fixture)=>{const run=click(h,"Refresh CAN bindings");h.pending.shift().resolve(value);await run;};
(async()=>{
  const h=harness();h.render();assert.equal(h.calls.length,0,"mount cannot list devices or connect");
  const picker=harness("SerialEndpointPicker");picker.render();assert.equal(picker.calls.length,0);
  const scan=click(picker,"Find serial endpoints");
  assert.equal(picker.calls.at(-1).command,"list_serial_device_candidates");
  const inventory={candidates:[{endpoint:"/dev/cu.fake-0001",usb:{product:"USB UART",serialNumber:"0001"}}]};
  picker.pending.shift().resolve(inventory);await scan;
  assert.equal(picker.connections.length,0,"discovery does not select or open a device");
  assert.match(picker.html(),/USB UART · 0001 · \/dev\/cu.fake-0001/);
  change(picker,"select","Detected endpoint","/dev/cu.fake-0001");assert.equal(picker.connections[0],"/dev/cu.fake-0001");
  const stalePick=picker.node("select","Detected endpoint").props.onChange;
  const rescan=click(picker,"Find serial endpoints");picker.pending.shift().reject("listing failed");await rescan;
  stalePick({target:{value:"/dev/cu.fake-0001"}});assert.equal(picker.connections.length,1,"old selection cannot reuse a failed inventory");
  assert.match(picker.html(),/listing failed/);picker.unmount();
  const query=click(h,"Refresh CAN bindings"),duplicate=click(h,"Refresh CAN bindings");assert.equal(h.calls.length,1);
  h.pending.shift().resolve(fixture);await query;await duplicate;
  assert.match(h.html(),/current app session/);
  assert.equal(h.node("option","Vector — not installed").props.disabled,true);
  change(h,"input","Logical CAN network","CAN B");change(h,"select","CAN provider","esp32-guarded-v2");change(h,"input","CAN endpoint","manual-endpoint");
  assert.match(h.html(),/Device\/firmware unverified/);
  const save=click(h,"Save CAN binding"),twice=click(h,"Save CAN binding");
  assert.equal(h.calls.at(-1).command,"save_can_hardware_binding");assert.equal(h.calls.at(-1).args.expectedRevision,"1");
  assert.equal(h.calls.at(-1).args.binding.endpoint,"manual-endpoint");
  const saved={...fixture,revision:"2",bindings:[...fixture.bindings,{...fixture.bindings[0],network:"CAN B",endpoint:"manual-endpoint"}]};
  h.pending.shift().resolve(saved);await save;await twice;assert.match(h.html(),/CAN B/);
  const staleRemove=h.node("button","Remove CAN B").props.onClick;
  await refresh(h,{...saved,revision:"3"});const before=h.calls.length;await staleRemove();assert.equal(h.calls.length,before,"old event cannot mutate newer revision");
  const remove=click(h,"Remove CAN B");assert.equal(h.calls.at(-1).command,"remove_can_hardware_binding");h.pending.shift().resolve({...fixture,revision:"4"});await remove;
  const uncertain=click(h,"Save CAN binding");h.pending.shift().reject("setup changed; refresh");await uncertain;
  assert.match(h.html(),/refresh/);assert.equal(h.node("button","Save CAN binding").props.disabled,true,"uncertain mutation requires a fresh snapshot");
  const late=click(h,"Refresh CAN bindings"),reply=h.pending.shift();h.unmount();reply.resolve(fixture);await late;assert.equal(h.node("button","Save CAN binding").props.disabled,true);
  assert.ok(h.calls.every(c=>["get_can_hardware_setup","save_can_hardware_binding","remove_can_hardware_binding"].includes(c.command)));
  const c=harness("ConfiguredCanConnection");c.render();assert.equal(c.calls.length,0);await refresh(c);
  assert.equal(c.node("button","Start configured measurement").props.disabled,true,"refresh must not auto-select a target");
  change(c,"select","Configured CAN channel","Bench CAN");
  c.change({locked:true});assert.equal(c.node("button","Start configured measurement").props.disabled,true);
  await click(c,"Connect configured capture");assert.equal(c.connections.length,0,"review locks must gate the handler too");
  c.change({locked:false});assert.equal(c.node("select","Configured CAN channel").props.value,"Bench CAN","cancelled review retains channel selection");
  const connect=click(c,"Connect configured capture"),again=click(c,"Connect configured capture");await connect;await again;
  assert.equal(c.connections.length,1);assert.equal(c.connections[0].network,"Bench CAN");assert.equal(c.connections[0].setupRevision,"1");
  assert.equal(Object.hasOwn(c.connections[0],"endpoint"),false,"native resolves the endpoint, not a caller override");
  c.change({connectAllowed:false});await click(c,"Connect configured capture");assert.equal(c.connections.length,1);
  c.change({connectAllowed:true});const pending=click(c,"Refresh CAN bindings"),old=c.pending.shift();c.change({disabled:true});old.resolve(fixture);await pending;
  await click(c,"Connect configured capture");assert.equal(c.connections.length,1,"disabled/old replies cannot connect");
  c.change({disabled:false});await refresh(c,{...fixture,providers:fixture.providers.map(p=>({...p,installed:false}))});change(c,"select","Configured CAN channel","Bench CAN");await click(c,"Connect configured capture");assert.equal(c.connections.length,1,"unavailable provider is not a working integration");
  const bad=harness();bad.render();const invalid=click(bad,"Refresh CAN bindings");bad.pending.shift().resolve({...fixture,revision:"01"});await invalid;assert.match(bad.html(),/Invalid CAN setup snapshot/);
  const callback=harness("ConfiguredCanConnection");await refresh(callback);change(callback,"select","Configured CAN channel","Bench CAN");
  let failedCalls=0;callback.change({onConnect:async()=>{failedCalls++;throw new Error("reply unavailable");}});
  await click(callback,"Connect configured capture");assert.equal(failedCalls,1);assert.match(callback.html(),/No completion assumed/);
  for(const name of ["CanHardwareSetup","ConfiguredCanConnection"]){const b=harness(name,true);b.render();await click(b,"Refresh CAN bindings");assert.equal(b.calls.length,0);}
  const disk=harness();await refresh(disk);
  const persist=click(disk,"Save setup to disk"),persistTwice=click(disk,"Save setup to disk");
  assert.equal(disk.calls.filter(c=>c.command==="store_can_hardware_setup").length,1);
  assert.deepEqual(JSON.parse(JSON.stringify(disk.calls.at(-1).args)),{expectedRevision:"1"});
  disk.pending.shift().resolve(fixture);await persist;await persistTwice;
  assert.match(disk.html(),/Saved setup snapshot/);
  const restore=click(disk,"Load saved setup (replace current)");
  assert.equal(disk.calls.at(-1).command,"load_can_hardware_setup");
  assert.deepEqual(JSON.parse(JSON.stringify(disk.calls.at(-1).args)),{expectedRevision:"1"});
  disk.pending.shift().resolve({...fixture,revision:"2"});await restore;
  assert.match(disk.html(),/Loaded saved setup/);
  assert.ok(disk.calls.every(c=>!c.command.includes("connect")&&!c.command.includes("start")),"disk operations never connect or start a capture");
  const badLoad=click(disk,"Load saved setup (replace current)");disk.pending.shift().reject("invalid saved file");await badLoad;
  assert.equal(disk.node("button","Save setup to disk").props.disabled,true,"failed load needs explicit refresh");
  const browserDisk=harness("CanHardwareSetup",true);await click(browserDisk,"Save setup to disk");await click(browserDisk,"Load saved setup (replace current)");assert.equal(browserDisk.calls.length,0);
  const wrongStore=harness();await refresh(wrongStore);const wrong=click(wrongStore,"Save setup to disk");wrongStore.pending.shift().resolve({...fixture,revision:"2"});await wrong;
  assert.match(wrongStore.html(),/Invalid CAN setup revision receipt/);
  const lateDisk=harness();await refresh(lateDisk);const later=click(lateDisk,"Load saved setup (replace current)"),lateReply=lateDisk.pending.shift();lateDisk.unmount();lateReply.resolve({...fixture,revision:"2"});await later;
  assert.doesNotMatch(lateDisk.html(),/Loaded saved setup/);
  const fdFixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fixtures/can-hardware-setup-fd.json"),"utf8"));
  const fdConnect=harness("ConfiguredCanConnection");await refresh(fdConnect,fdFixture);
  change(fdConnect,"select","Configured CAN channel","C5 FD");
  assert.equal(fdConnect.node("button","Start configured measurement").props.disabled,true,"FD must not enter guarded Classic route");
  await click(fdConnect,"Connect configured capture");assert.equal(fdConnect.connections.length,0);
  assert.match(fdConnect.html(),/C5 capture is not available in this Classic CAN view/);
  assert.match(fdConnect.html(),/2000000/);
  const fdEditor=harness();await refresh(fdEditor,fdFixture);await click(fdEditor,"Edit C5 FD");
  assert.equal(fdEditor.node("input","CAN data bitrate").props.value,"2000000");
  change(fdEditor,"input","CAN endpoint","updated-c5");
  const fdSave=click(fdEditor,"Save CAN binding");
  assert.equal(fdEditor.calls.at(-1).args.binding.dataBitrateBps,2000000);
  assert.equal(fdEditor.calls.at(-1).args.binding.nominalBitrateBps,500000);
  fdEditor.pending.shift().resolve({...fdFixture,revision:"2",bindings:[{...fdFixture.bindings[0],endpoint:"updated-c5"}]});await fdSave;
  const fdLoad=click(fdEditor,"Load saved setup (replace current)");fdEditor.pending.shift().resolve({...fdFixture,revision:"3"});await fdLoad;
  await click(fdEditor,"Edit C5 FD");assert.equal(fdEditor.node("input","CAN data bitrate").props.value,"2000000");
  change(fdEditor,"select","CAN provider","esp32-guarded-v2");
  const classicSave=click(fdEditor,"Save CAN binding");
  assert.equal(Object.hasOwn(fdEditor.calls.at(-1).args.binding,"dataBitrateBps"),false,"explicit provider change selects Classic without hidden FD rate");
  fdEditor.pending.shift().resolve({...fdFixture,revision:"4",bindings:[{...fixture.bindings[0],network:"C5 FD"}]});await classicSave;
  change(fdEditor,"select","CAN provider","esp32-c5-wire3-rx");
  assert.equal(fdEditor.node("input","CAN data bitrate").props.value,"2000000");
  for(const dataBitrateBps of [0,"2000000",-1]) {
    const badFd=harness();await refresh(badFd,{...fdFixture,bindings:[{...fdFixture.bindings[0],dataBitrateBps}]});
    assert.match(badFd.html(),/Invalid CAN setup snapshot/);
  }
  console.log("CAN setup UI passed: real DTO, explicit editor/selection, revision/duplicate/error/lifetime guards, unavailable providers and no implicit source operations.");
})().catch(e=>{console.error(e);process.exitCode=1;});
