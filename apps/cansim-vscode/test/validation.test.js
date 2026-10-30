'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { EventEmitter } = require('node:events');
const { PassThrough } = require('node:stream');
const { validate, runCli, activateWith } = require('../src/extension');

function doc(overrides = {}) { return { uri: { scheme:'file', fsPath:'/tmp/my workspace.json', toString:()=> 'file:///tmp/my%20workspace.json' }, languageId:'json', isDirty:false, isUntitled:false, version:1, getText:()=>'{"version":2}', ...overrides }; }
function host(document = doc()) {
  const messages = [], commands = [];
  const vscode = { workspace:{isTrusted:true, getConfiguration:()=>({inspect:()=>({globalValue:'/usr/local/bin/cansim-cli',workspaceValue:'/bad'})})}, window:{activeTextEditor:{document}, showInformationMessage:m=>messages.push(m), showErrorMessage:m=>messages.push(m), withProgress:(_o, f)=>f({}, {onCancellationRequested:()=>({dispose(){}})})}, commands:{registerCommand:(name, handler)=>{commands.push({name,handler});return {dispose(){}};}}, ProgressLocation:{Notification:1} };
  return {vscode,messages,commands,readBytes:async()=>Buffer.from('{"version":2}')};
}
test('registers only an explicit command and does not launch automatically',()=>{ const h=host(); let calls=0; activateWith(h.vscode, {subscriptions:[]},async()=>{calls++;}); assert.equal(h.commands.length,1); assert.equal(h.commands[0].name,'cansim.validateSavedWorkspace'); assert.equal(calls,0); });
test('validates saved local JSON using only user path and fixed argument vector',async()=>{const h=host();let captured;await validate(h.vscode,async (...args)=>{captured=args;return {kind:'success',text:'valid'};},h.readBytes);assert.equal(captured[0],'/usr/local/bin/cansim-cli');assert.deepEqual(captured[1],['workspace','validate','--input','/tmp/my workspace.json']);assert.match(h.messages[0],/valid/);});
test('refuses untrusted, dirty, nonlocal, non-JSON and workspace-only executable',async()=>{for(const kind of ['trust','dirty','remote','format','workspace']) {const h=host();if(kind==='trust') h.vscode.workspace.isTrusted=false;if(kind==='dirty') h.vscode.window.activeTextEditor.document.isDirty=true;if(kind==='remote') h.vscode.window.activeTextEditor.document.uri.scheme='vscode-remote';if(kind==='format') h.vscode.window.activeTextEditor.document.languageId='python';if(kind==='workspace') h.vscode.workspace.getConfiguration=()=>({inspect:()=>({workspaceValue:'/bad'})});let calls=0;await validate(h.vscode,async()=>{calls++;},h.readBytes);assert.equal(calls,0,kind);assert.equal(h.messages.length,1,kind);}});
test('does not show stale result after edit or editor switch',async()=>{for(const change of ['edit','switch']) {const h=host();let resolve;const promise=validate(h.vscode,()=>new Promise(r=>{resolve=r;}),h.readBytes);await new Promise(r=>setImmediate(r));if(change==='edit')h.vscode.window.activeTextEditor.document.version++;else h.vscode.window.activeTextEditor={document:doc()};resolve({kind:'success',text:'valid'});await promise;assert.equal(h.messages.length,0,change);}});
test('refuses externally changed disk before or during validation', async()=> {
 for (const timing of ['before','during']) { const h=host(); let reads=0, calls=0; const read=async()=>Buffer.from(++reads === (timing === 'before' ? 1 : 2) ? 'different' : '{"version":2}');
 await validate(h.vscode, async()=>{calls++;return {kind:'success',text:'valid'};}, read);
 assert.equal(calls,timing === 'before' ? 0 : 1); assert.doesNotMatch(h.messages.join(' '), /valid$/); assert.match(h.messages.join(' '), /changed|match/i);
 }
});
test('older concurrent validation cannot override the newer result',async()=>{const h=host();let resolve;const first=validate(h.vscode,()=>new Promise(r=>{resolve=r;}),h.readBytes);await new Promise(r=>setImmediate(r));await validate(h.vscode,async()=>({kind:'success',text:'newer'}),h.readBytes);resolve({kind:'failure',text:'older'});await first;assert.equal(h.messages.length,1);assert.match(h.messages[0],/newer/);});
test('process has bounded output and uses no shell', async()=>{let options,args,child;const spawn=(exe,a,o)=>{args=[exe,a];options=o;child=new EventEmitter();child.stdout=new PassThrough();child.stderr=new PassThrough();child.kill=()=>{process.nextTick(()=>child.emit('close',null,'SIGTERM'));return true;};return child;};const resultPromise=runCli('/a path/cli',['workspace','validate','--input','/tmp/a b.json'],{spawn,limit:8,timeoutMs:1000});child.stdout.write('0123456789');const result=await resultPromise;assert.equal(options.shell,false);assert.deepEqual(args[1],['workspace','validate','--input','/tmp/a b.json']);assert.equal(result.kind,'output_limit');});
test('missing executable, failure, timeout and cancellation remain distinct',async()=>{function fake(){let child; const spawn=()=>{child=new EventEmitter();child.stdout=new PassThrough();child.stderr=new PassThrough();child.kill=()=>{process.nextTick(()=>child.emit('close',null,'SIGTERM'));return true;};return child;};return {spawn,get child(){return child;}};}
 let f=fake(), p=runCli('/no',[],{spawn:f.spawn,timeoutMs:50});f.child.emit('error',Object.assign(new Error('not found'),{code:'ENOENT'}));assert.equal((await p).kind,'unavailable');
 f=fake();p=runCli('/x',[],{spawn:f.spawn,timeoutMs:50});f.child.stderr.write('invalid');f.child.emit('close',2,null);assert.equal((await p).kind,'failure');
 f=fake();p=runCli('/x',[],{spawn:f.spawn,timeoutMs:10});assert.equal((await p).kind,'timeout');
 f=fake();let cancel;const token={onCancellationRequested:fn=>{cancel=fn;return {dispose(){}};}};p=runCli('/x',[],{spawn:f.spawn,timeoutMs:50,token});cancel();assert.equal((await p).kind,'cancelled');
});
test('termination error is not mistaken for confirmed child exit',async()=> {
  let child, cancel;
  const spawn=()=>{child=new EventEmitter();child.stdout=new PassThrough();child.stderr=new PassThrough();child.kill=()=>true;return child;};
  const token={onCancellationRequested:fn=>{cancel=fn;return {dispose(){}};}};
  const running=runCli('/x',[],{spawn,timeoutMs:5000,token});
  cancel(); child.emit('error',new Error('kill failed'));
  const result=await running;
  assert.equal(result.kind,'cancelled'); assert.match(result.text,/termination could not be confirmed/i);
});
test('manifest registers a single explicit command with a machine-scoped executable',()=>{
  const manifest=require('../package.json');
  assert.deepEqual(manifest.activationEvents,['onCommand:cansim.validateSavedWorkspace']);
  assert.equal(manifest.contributes.commands.length,1);
  assert.equal(manifest.contributes.configuration.properties['cansim.cliPath'].scope,'machine');
  assert.equal(manifest.capabilities.untrustedWorkspaces.supported,false);
});
test('bounded file check rejects FIFO and symlink without blocking', {skip:process.platform === 'win32'},async()=>{
  const fs=require('node:fs'), os=require('node:os'), path=require('node:path'), cp=require('node:child_process');
  const {readBoundedFile}=require('../src/extension');
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'cansim-fifo-'));
  try {
    const fifo=path.join(dir,'input.json'); cp.execFileSync('mkfifo',[fifo]);
    await assert.rejects(readBoundedFile(fifo),/regular file/);
    const regular=path.join(dir,'regular.json'), link=path.join(dir,'link.json');
    fs.writeFileSync(regular,'{}'); fs.symlinkSync(regular,link);
    await assert.rejects(readBoundedFile(link),/regular file/);
  } finally {fs.rmSync(dir,{recursive:true,force:true});}
});
