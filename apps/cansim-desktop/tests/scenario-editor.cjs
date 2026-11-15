const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),ts=require('typescript');
const exp={};vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/reset/scenarioDraft.ts','utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{exports:exp,require,TextEncoder,crypto:require('node:crypto').webcrypto});
(async()=>{
 let calls=[],resolve,fail=false;const e=new exp.ScenarioEditor(async(c,a)=>{calls.push([c,a]);if(c==='run_configured_scenario'){if(fail)throw Error('lost reply');return new Promise(r=>resolve=r);}return null;});
 assert.equal(calls.length,0);e.edit('A');const pending=e.action('run');e.edit('B');await e.action('run');while(!resolve)await new Promise(r=>setTimeout(r,1));assert.equal(calls.length,1);assert.equal(e.state.document,'A');
 resolve({scenario_sha256:require('node:crypto').createHash('sha256').update('A').digest('hex'),verdict:'fail',checks:[],observations:[]});await pending;assert.equal(e.state.report.verdict,'fail');
 e.edit('B');assert.equal(e.state.report,null,'editing invalidates old results');fail=true;await e.action('run');assert.equal(e.state.report,null);assert.match(e.state.error,/lost/);assert.equal(calls.length,2,'no automatic retry');
 const wrong=new exp.ScenarioEditor(async()=>({scenario_sha256:'a'.repeat(64),verdict:'pass'}));wrong.edit('B');await wrong.action('run');assert.equal(wrong.state.report,null);assert.match(wrong.state.error,/Invalid/);
 await e.action('open');assert.equal(e.state.document,'B','cancel leaves authored text intact');console.log('Scenario editor: inert opening, frozen run, invalidation, cancel and no retry passed.');
})().catch(e=>{console.error(e);process.exitCode=1;});
