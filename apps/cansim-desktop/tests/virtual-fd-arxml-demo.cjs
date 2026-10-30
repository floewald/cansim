// Real component consumes the actual native producer's fixture.
const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm'), assert = require('node:assert/strict');
const ts = require('typescript'), React = require('react'), host = require('./react-host.cjs').install();
const {createRoot} = require('react-dom/client');
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/virtual-fd-arxml-demo.json'),'utf8'));
const source = fs.readFileSync(path.join(__dirname,'../src/VirtualFdArxmlDemo.tsx'),'utf8');
const compiled = ts.transpileModule(source,{compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
let resolveRun, calls=0; const out={};
vm.runInNewContext(compiled,{exports:out,require(name){if(name==='./desktopBridge')return {invoke(command){assert.equal(command,'run_virtual_fd_arxml_demo');calls++;return new Promise(resolve=>{resolveRun=resolve;});}};return require(name);}});
const root=createRoot(host.root), props=n=>n[Object.keys(n).find(k=>k.startsWith('__reactProps'))];
const button=()=>host.all().find(n=>n.tagName==='BUTTON' && n.textContent==='Run virtual CAN FD example');
const flush=async()=>{await Promise.resolve();await Promise.resolve();};
(async()=>{
 await React.act(async()=>{root.render(React.createElement(out.VirtualFdArxmlDemo));await flush();});
 assert.match(host.root.textContent,/isolated.*virtual/i);
 await React.act(async()=>{const click=props(button()).onClick;click();click();await flush();});
 assert.equal(calls,1,'a queued duplicate action does not launch another run');
 await React.act(async()=>{resolveRun(fixture);await flush();});
 assert.match(host.root.textContent,/0x321/);assert.match(host.root.textContent,/CAN FD/);
 assert.match(host.root.textContent,/a5 02/i,'16 original payload bytes remain visible');
 assert.match(host.root.textContent,/ProbeValue.*677.*67\.7 probe units/);
 assert.match(host.root.textContent,/bit rate switch.*error/i);
 assert.ok(host.root.textContent.includes(fixture.definition_digest));
 assert.ok(host.root.textContent.includes(fixture.network_id));
 assert.ok(host.root.textContent.includes(fixture.source_participant));
 assert.ok(host.root.textContent.includes(`#${fixture.sequence}`));
 await React.act(async()=>root.unmount());
 console.log('Virtual CAN FD ARXML original frame and decoded value passed');
})().catch(error=>{console.error(error);process.exitCode=1;});
