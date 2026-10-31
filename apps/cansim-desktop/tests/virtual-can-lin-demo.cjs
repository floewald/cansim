// The real React view consumes the native producer's exact protocol facts.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const ts=require('typescript'),React=require('react'),host=require('./react-host.cjs').install(),{createRoot}=require('react-dom/client');
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/virtual-can-lin-demo.json'),'utf8'));
const source=fs.readFileSync(path.join(__dirname,'../src/VirtualCanLinDemo.tsx'),'utf8');
const compiled=ts.transpileModule(source,{compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
let resolveRun,rejectRun,calls=0;const out={};
vm.runInNewContext(compiled,{exports:out,require(name){if(name==='./desktopBridge')return {invoke(command){assert.equal(command,'run_virtual_can_lin_demo');calls++;return new Promise((resolve,reject)=>{resolveRun=resolve;rejectRun=reject;});}};return require(name);}});
const root=createRoot(host.root),props=n=>n[Object.keys(n).find(k=>k.startsWith('__reactProps'))],flush=async()=>{await Promise.resolve();await Promise.resolve();};
const button=()=>host.all().find(n=>n.tagName==='BUTTON' && n.textContent==='Run virtual CAN and LIN example');
(async()=>{
 await React.act(async()=>{root.render(React.createElement(out.VirtualCanLinDemo));await flush();});
 assert.match(host.root.textContent,/isolated.*virtual/i);assert.match(host.root.textContent,/no automatic forwarding/i);
 await React.act(async()=>{const click=props(button()).onClick;click();click();await flush();});
 assert.equal(calls,1,'queued duplicate command must not start another run');
 await React.act(async()=>{resolveRun(fixture);await flush();});
 assert.match(host.root.textContent,/50000000 ns/);
 const rows=host.all().filter(n=>n.tagName==='LI' && /^Mixed event /.test(n.attributes['aria-label']??''));
 assert.equal(rows.length,fixture.events.length);
 for (let i=0;i<rows.length;i++) {
   const e=fixture.events[i], text=rows[i].textContent;
   assert.equal(rows[i].attributes['aria-label'],`Mixed event ${e.event_order}`,'report order preserved');
   assert.ok(text.includes(`${e.at_ns} ns`)); assert.ok(text.includes(e.network_id)); assert.ok(text.includes(e.source_participant));
   assert.ok(text.includes(`${e.protocol.toUpperCase()} local #${e.sequence}`),'protocol-local sequence is explicit');
 }
 const can=fixture.events.find(e=>e.protocol==='can'), header=fixture.events.find(e=>e.protocol==='lin'&&e.kind==='header'), response=fixture.events.find(e=>e.protocol==='lin'&&e.kind==='response');
 assert.match(rows[fixture.events.indexOf(can)].textContent,/0x100.*58 02 01/i);
 assert.match(rows[fixture.events.indexOf(header)].textContent,/header.*protected ID.*sync/i);
 assert.match(rows[fixture.events.indexOf(response)].textContent,/response.*header #.*checksum/i);
 assert.ok(rows[fixture.events.indexOf(response)].textContent.includes(`header #${response.header_sequence}`));
 const sameTimeCan=fixture.events.find(e=>e.protocol==='can'&&e.at_ns===header.at_ns);
 assert.ok(sameTimeCan,'producer supplies actual equal-time CAN/LIN events');
 assert.ok(fixture.events.indexOf(sameTimeCan)<fixture.events.indexOf(header) && fixture.events.indexOf(header)<fixture.events.indexOf(response),'same-time status, header and response appear in report order');
 assert.equal(header.dispatch_order,response.dispatch_order,'LIN header/response share their slot dispatch');
 assert.notEqual(sameTimeCan.dispatch_order,header.dispatch_order,'CAN and LIN wake-ups remain distinct');
 await React.act(async()=>{props(button()).onClick();await flush();});
 await React.act(async()=>{rejectRun(Error('test failure'));await flush();});
 assert.match(host.root.textContent,/test failure/);
 assert.equal(props(button()).disabled,false,'error leaves an explicit retry available');
 assert.equal(calls,2,'the view does not retry failures automatically');
 await React.act(async()=>root.unmount());
 console.log('Mixed CAN/LIN timeline protocol identities and report order passed');
})().catch(error=>{console.error(error);process.exitCode=1;});
