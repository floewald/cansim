const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exports_={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/project.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exports_,require,structuredClone});
const example=require('../../../examples/servo-workbench/servo.bench.json');
(async()=>{
 let reply;const store=new exports_.ProjectStore(async()=>{if(reply instanceof Error)throw reply;return reply;},example);
 const before=JSON.stringify(store.state.draft);
 reply=new Error('door.arxml changed');assert.equal(await store.previewPortable('/folder'),null);assert.equal(JSON.stringify(store.state.draft),before);
 const next=structuredClone(example);next.name='Imported';reply={document:JSON.stringify(next),arxmlSha256:'a',panelSha256:'b',bindingToken:'token',sources:{panelSource:'actual Python'}};
 const preview=await store.previewPortable('/folder');assert.equal(JSON.stringify(store.state.draft),before);
 store.edit(d=>d.name='Edited');assert.equal(store.applyImport(preview),false);assert.equal(store.state.draft.name,'Edited');
 const accepted=await store.previewPortable('/folder');assert.equal(store.applyImport(accepted),true);assert.equal(store.state.draft.name,'Imported');assert.equal(store.state.portableToken,'token');assert.equal(store.state.portableSources.panelSource,'actual Python');
 reply=new Error('missing folder');assert.equal(await store.previewPortable('/missing'),null);assert.equal(store.state.portableToken,'token');assert.equal(store.state.draft.name,'Imported');
 store.edit(d=>d.name='Changed');assert.equal(store.state.portableToken,null);assert.equal(store.state.portableSources,null);
 // A run starting during native preview invalidates and releases the returned token,
 // while the previously accepted draft binding remains owned.
 let resolveLater;const released=[];let count=0;
 const ownerStore=new exports_.ProjectStore((command,args)=>{
   if(command==='release_portable_project'){released.push(args.bindingToken);return Promise.resolve();}
   if(command==='preview_portable_project'){
     if(count++===0)return Promise.resolve({document:JSON.stringify(example),bindingToken:'retained'});
     return new Promise(resolve=>resolveLater=resolve);
   }
 },example);
 const owned=await ownerStore.previewPortable('/first');assert.equal(ownerStore.applyImport(owned),true);
 const late=ownerStore.previewPortable('/second');ownerStore.setRunLock(true);
 resolveLater({document:JSON.stringify(example),bindingToken:'obsolete'});
 assert.equal(await late,null);await new Promise(r=>setImmediate(r));
 assert.deepEqual(released,['obsolete']);assert.equal(ownerStore.state.portableToken,'retained');
 ownerStore.setRunLock(false);ownerStore.edit(d=>d.name='changed');await new Promise(r=>setImmediate(r));
 assert.deepEqual(released,['obsolete','retained']);
 // A late response after unmount must release its token and never install it.
 const React=require('react');let releasePreview,cleanup;const discarded=[];let cursor=0;const hooks=[];
 const react={...React,useState(initial){const i=cursor++;if(!(i in hooks))hooks[i]=initial;return [hooks[i],v=>{hooks[i]=v;}];},useRef(initial){const i=cursor++;return hooks[i]??={current:initial};},useEffect(fn){cursor++;cleanup=fn();}};
 const viewExports={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/PortableImport.tsx','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText,{exports:viewExports,require:n=>n==='react'?react:require(n)});
 const mock={previewPortable:()=>new Promise(resolve=>releasePreview=resolve),discardPortablePreview:token=>discarded.push(token),state:{error:null}};
 const all=t=>!t||typeof t!=='object'?[]:[t,...React.Children.toArray(t.props?.children).flatMap(all)];
 let tree=all(viewExports.PortableImport({store:mock,disabled:false,onApplied:()=>{}}));
 tree.find(x=>x.props.label==='Folder containing project.json').props.children.props.onChange(null,{value:'/folder'});
 cursor=0;tree=all(viewExports.PortableImport({store:mock,disabled:false,onApplied:()=>{}}));
 tree.find(x=>x.props.children==='Preview').props.onClick();
 cleanup();releasePreview({bindingToken:'late'});await new Promise(r=>setImmediate(r));
 assert.deepEqual(discarded,['late']);
 console.log('Portable project preview preserves draft, rejects stale apply, and releases late results.');
})().catch(e=>{console.error(e);process.exitCode=1;});
