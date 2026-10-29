const assert = require('node:assert/strict');
const {harness,snapshot} = require('./virtual-workspace-shared.cjs');
const recording = (state='recording') => ({id:'recording-1',sessionToken:'1',profile:'motor-target-v1',state,
  completedFactWrites:'25',finalizedFactCount:state==='saved'?'25':null,failure:null});
const job = (id, additions={}) => ({id,kind:'advance',state:'running',stage:'writing managed facts',completedFactWrites:'8',
  error:null,recording:recording(),inspectionId:null,page:null,...additions});
const page = (start='1',more=true) => ({recordingId:'1',profile:'motor-target-v1',
  disposition:{kind:'finalized',final_sequence:'25',fact_count:'25'},facts:[{sequence:start,atNanos:'100000000',factType:'RawObservation',detail:'original virtual observation',health:false,
    frame:{identifier:'0x101',identifierFormat:'standard',form:'classic_data',payload:[8,0,88,2,3,0,100,0],hasPayload:true}}],hasMore:more,nextSequence:more?'10':null});
const detailsText = h => require('react-dom/server').renderToStaticMarkup(require('react').createElement('div',null,h.props('DETAILS','Virtual workspace details').children));
(async()=>{
  // Analysis must find a previous run even when this process has no workspace.
  const restart=harness({navigation:true}); await restart.mount();
  await restart.click('Switch simulated workspace'); await restart.click('Switch simulated workspace');
  assert.equal(restart.props('SECTION','Virtual recording analysis').hidden,false);
  const scan=job('scan-1',{kind:'discoverRecordings',recording:null});
  restart.on('discover_virtual_recordings',()=>scan);
  restart.on('get_virtual_workspace_job',({jobId})=>jobId==='scan-1'
    ? job('scan-1',{kind:'discoverRecordings',state:'succeeded',stage:'complete',recording:null,catalog:[{id:'catalog-1',label:'virtual-12-123456-0-1'}]})
    : job('catalog-open',{kind:'openRecording',state:'succeeded',stage:'complete',recording:null,inspectionId:'inspection-1',page:page() }));
  const pendingScan=restart.defer('get_virtual_workspace_job');
  await restart.click('Find saved virtual recordings');
  assert.equal(restart.props('BUTTON','Refresh virtual recordings').disabled,true,'refresh cannot race an admitted discovery');
  await restart.settle(pendingScan,job('scan-1',{kind:'discoverRecordings',state:'succeeded',stage:'complete',recording:null,catalog:[{id:'catalog-1',label:'virtual-12-123456-0-1'}]}));
  assert.match(restart.text(),/virtual-12-123456-0-1/);
  restart.on('open_virtual_catalog_recording',args=>{assert.equal(args.recordingId,'catalog-1');return job('catalog-open',{kind:'openRecording',recording:null});});
  await restart.click('Open virtual recording'); await restart.tick();
  assert.match(restart.text(),/Finalized saved evidence/);
  assert.ok(!restart.calls.some(c=>c.command==='load_virtual_motor_workspace' || c.command==='control_virtual_motor_workspace'));
  restart.on('discover_virtual_recordings',()=>job('scan-failed',{kind:'discoverRecordings',recording:null}));
  restart.on('get_virtual_workspace_job',()=>job('scan-failed',{kind:'discoverRecordings',state:'failed',stage:'failed',error:'too many candidates',recording:null}));
  await restart.click('Find saved virtual recordings'); await restart.tick();
  assert.match(restart.text(),/too many candidates/);
  assert.equal(restart.calls.filter(c=>c.command==='discover_virtual_recordings').length,2,'failed scans are not retried');
  await restart.unmount();
  // Actual reconciler: the toolbar lives outside the workspace DOM, but uses
  // the same owner and must retain uncertainty and admission guards.
  const top=harness({toolbar:true, navigation:true}); top.setCurrent(snapshot(1,{...require('./virtual-workspace-shared.cjs').fixture.observed, phase:'running', recordingAvailable:true, recording:recording()})); await top.mount();
  assert.match(top.toolbarText(), /Virtual workspace/); assert.match(top.toolbarText(), /Stop/);
  await top.click('Inspect virtual raw frame 23'); assert.match(top.text(), /Selected raw #23/);
  assert.equal(top.props('SECTION','Virtual bench setup').hidden, true);
  assert.equal(top.props('SECTION','Virtual operation').hidden, false);
  const beforeToggle=top.calls.length;
  await top.click('Switch simulated workspace');
  assert.equal(top.calls.length,beforeToggle, 'navigation cannot operate the native owner');
  assert.equal(top.props('SECTION','Virtual bench setup').hidden, false, 'Bench displays setup');
  assert.equal(top.props('SECTION','Virtual operation').hidden, true, 'Bench does not display Panel, Graphics or Raw trace');
  assert.match(top.text(), /Virtual CAN/); assert.match(top.text(), /Simulated motor ECU/);
  assert.match(top.text(), /Selected raw #23/, 'browser and workspace navigation retain the selected evidence');
  assert.match(top.toolbarText(), /Stop/, 'Stop remains in the independent command area outside Bench');
  await top.click('Switch simulated workspace');
  assert.equal(top.props('SECTION','Virtual recording analysis').hidden, false, 'saved evidence belongs in Analysis');
  assert.equal(top.props('SECTION','Virtual operation').hidden, true);
  assert.match(top.toolbarText(), /Stop/, 'Stop remains reachable while inspecting Analysis');
  await top.click('Switch simulated workspace');
  assert.equal(top.props('SECTION','Virtual operation').hidden, false);
  assert.equal(top.calls.length,beforeToggle, 'returning to Operate also leaves the run unchanged');
  const loss=top.defer('control_virtual_motor_workspace'); await top.startClick('Advance 100 ms'); await top.settle(loss,'reply lost',true);
  assert.match(top.toolbarText(), /uncertain/i, 'uncertainty is visible outside the Bench document');
  assert.equal(top.props('BUTTON','Advance 100 ms').disabled,true);
  assert.equal(top.props('BUTTON','Stop virtual run').disabled,false);
  top.setCurrent(snapshot(2,{phase:'faulted', fault:null, recordingAvailable:true, recording:recording('failed')})); await top.tick();
  assert.match(top.toolbarText(), /Virtual run fault: details unavailable/, 'fault phase remains visible without a detail string');
  assert.match(top.toolbarText(), /Virtual recording failed/, 'a failed recording is visible even without a failure detail');
  await top.unmount();
  const h=harness({navigation:true}); let current=snapshot(1,{recordingAvailable:true}); h.setCurrent(current);
  const jobs=new Map(); h.on('get_virtual_workspace_job',({jobId})=>jobs.get(jobId));
  await h.mount();
  assert.match(h.text(),/recorded by default/i);
  const start=job('start-1',{kind:'start',stage:'creating recording'});
  jobs.set(start.id,start);
  h.on('control_virtual_motor_workspace',args=>{
    assert.equal(args.expectedRevision,current.revision);
    current={...current,revision:String(BigInt(current.revision)+1n),job:start};h.setCurrent(current);return current;
  });
  await h.click('Start virtual run');
  assert.match(h.text(),/Next step: Wait for the storage job/);
  assert.match(h.text(),/creating recording/);
  assert.doesNotMatch(detailsText(h),/creating recording/,'active storage progress is outside collapsed routine details');
  assert.equal(h.props('BUTTON','Start virtual run').disabled,true);
  assert.equal(h.props('BUTTON','Stop virtual run').disabled,true);
  assert.match(h.text(),/Stop cannot interrupt the storage operation/);
  const pendingCount=h.calls.length;await h.click('Start virtual run');assert.equal(h.calls.length,pendingCount,'pending operation is not queued');
  current=snapshot(3,{phase:'running',recordingAvailable:true,recording:recording()}); h.setCurrent(current);
  jobs.set(start.id,job(start.id,{state:'succeeded',kind:'start',stage:'complete'})); await h.tick();
  assert.equal(h.props('BUTTON','Advance 100 ms').disabled,false);
  assert.match(h.text(),/25.*fact writes/);
  // Admission lost: progress/completion is visible but never acknowledges it.
  const lost=h.defer('control_virtual_motor_workspace');await h.startClick('Advance 100 ms');await h.settle(lost,'admission reply lost',true);
  const advancing=job('advance-2');jobs.set(advancing.id,advancing);
  current=snapshot(4,{phase:'running',job:advancing,recordingAvailable:true,recording:recording()});h.setCurrent(current);await h.tick();
  assert.equal(h.props('BUTTON','Stop virtual run').disabled,true);
  jobs.set(advancing.id,job(advancing.id,{state:'succeeded',stage:'complete'}));
  current=snapshot(5,{phase:'running',virtualTimeNs:'100000000',recordingAvailable:true,recording:recording()});h.setCurrent(current);await h.tick();
  assert.match(h.text(),/admission reply lost/);assert.equal(h.props('BUTTON','Advance 100 ms').disabled,true);
  assert.match(h.text(),/Next step: Refresh virtual snapshot.*uncertain/,'a completed job does not acknowledge a lost mutation reply');
  await h.click('Refresh virtual snapshot');assert.equal(h.props('BUTTON','Advance 100 ms').disabled,false);
  current=snapshot(6,{phase:'stopped',recordingAvailable:true,recording:recording('stopped')});h.setCurrent(current);await h.tick();
  assert.match(h.text(),/Next step: Choose Save virtual recording/);
  assert.equal(h.props('BUTTON','Save virtual recording').disabled,false);
  const saving=job('save-3',{kind:'save',stage:'finalizing recording',recording:recording('stopped')});jobs.set(saving.id,saving);
  h.on('control_virtual_motor_workspace',args=>{
    assert.equal(args.action.kind,'saveRecording');assert.equal(args.expectedRevision,'6');
    current={...current,revision:'7',job:saving};h.setCurrent(current);return current;
  });
  await h.click('Save virtual recording');assert.equal(h.props('BUTTON','New virtual run').disabled,true);
  current=snapshot(8,{phase:'stopped',recordingAvailable:true,recording:recording('saved')});h.setCurrent(current);
  jobs.set(saving.id,job(saving.id,{state:'succeeded',kind:'save',stage:'complete',recording:recording('saved')}));await h.tick();
  assert.match(detailsText(h),/Last successful job/,'successful job detail remains available without taking a working row');
  assert.match(h.text(),/Next step: Open Saved virtual recordings/);
  h.on('list_virtual_recordings',()=>[recording('saved')]);await h.click('Refresh virtual recordings');
  assert.ok(!h.calls.some(c=>Object.keys(c.args??{}).some(k=>/path|folder|directory/i.test(k))),'recording tools accept owned IDs, never client paths');
  const opened=job('open-4',{kind:'openRecording',stage:'verifying saved recording',recording:null});jobs.set(opened.id,opened);
  h.on('open_virtual_recording',args=>{assert.equal(args.recordingId,'recording-1');return opened;});
  await h.click('Open virtual recording');assert.equal(h.props('BUTTON','New virtual run').disabled,true);
  jobs.set(opened.id,job(opened.id,{state:'succeeded',kind:'openRecording',stage:'complete',inspectionId:'inspection-1',page:page(),recording:null}));await h.tick();
  assert.match(h.text(),/Finalized saved evidence/);assert.match(h.text(),/Original virtual fact/);
  const beforeNavigation=h.calls.length;
  await h.click('Switch simulated workspace'); await h.click('Switch simulated workspace');
  assert.equal(h.props('SECTION','Virtual recording analysis').hidden,false);
  assert.match(h.text(),/Finalized saved evidence/, 'the same reader remains available in Analysis');
  await h.click('Switch simulated workspace');
  assert.match(h.text(),/Finalized saved evidence/, 'navigating away keeps the reader mounted');
  assert.equal(h.calls.length,beforeNavigation, 'navigation does not reopen or replay the recording');
  const beforeMove=h.calls.length;
  await h.click('Move Raw trace earlier'); await h.drag('Panel dock handle', 'Raw trace dock handle'); await h.click('Restore layout');
  const restored=h.paneOrder('Panel dock handle'); await h.cancelDragAndDrop('Panel dock handle', 'Raw trace dock handle');
  assert.equal(h.paneOrder('Panel dock handle'),restored,'an unrelated later drop cannot reuse a cancelled drag');
  assert.match(h.text(),/Finalized saved evidence/, 'moving and restoring panes retain the historical reader');
  assert.equal(h.calls.length,beforeMove,'layout changes issue no native operations');
  const next=job('read-5',{kind:'readRecording',recording:null});jobs.set(next.id,next);
  h.on('read_virtual_recording',args=>{assert.deepEqual(JSON.parse(JSON.stringify(args)),{inspectionId:'inspection-1',firstSequence:'10',limit:256});return next;});
  await h.click('Next virtual recording page');
  jobs.set(next.id,job(next.id,{state:'succeeded',kind:'readRecording',stage:'complete',inspectionId:'inspection-1',page:page('10',false),recording:null}));await h.tick();
  assert.equal(h.props('BUTTON','Previous virtual recording page').disabled,false);
  assert.equal(h.props('BUTTON','Next virtual recording page').disabled,true);
  // A replaced selection cannot receive an old page or synthesize a retry.
  const requests=h.calls.length;h.setCurrent(snapshot(9,{phase:'ready',token:'2',recordingAvailable:true}));await h.tick();
  assert.match(h.text(),/Finalized saved evidence/,'saved historical view survives a new run without becoming live state');
  assert.ok(h.calls.slice(requests).every(c=>c.command==='get_virtual_motor_workspace'));
  await h.unmount();
  const reader=harness();reader.setCurrent(snapshot(20,{phase:'stopped',recordingAvailable:true,recording:recording('saved')}));await reader.mount();
  reader.on('list_virtual_recordings',()=>[recording('saved')]);await reader.click('Refresh virtual recordings');
  const missing=reader.defer('open_virtual_recording');await reader.startClick('Open virtual recording');
  assert.equal(reader.props('BUTTON','New virtual run').disabled,true,'read admission blocks competing controls immediately');
  await reader.settle(missing,'read admission reply lost',true);
  const noRetry=reader.calls.filter(c=>c.command==='open_virtual_recording').length;await reader.tick();
  assert.equal(reader.calls.filter(c=>c.command==='open_virtual_recording').length,noRetry);
  assert.equal(reader.props('BUTTON','New virtual run').disabled,false,'read admission failure is not an engine mutation latch');
  assert.equal(reader.props('BUTTON','Open virtual recording').disabled,true);
  await reader.click('Acknowledge recording read uncertainty');
  assert.equal(reader.calls.filter(c=>c.command==='open_virtual_recording').length,noRetry,'acknowledgement never resubmits');
  const malformed=job('bad-page',{kind:'openRecording',recording:null});
  reader.on('open_virtual_recording',()=>malformed);
  reader.on('get_virtual_workspace_job',()=>job(malformed.id,{state:'succeeded',kind:'openRecording',inspectionId:'bad-inspection',recording:null,
    page:{...page(),facts:Array.from({length:257},()=>page().facts[0])}}));
  await reader.click('Open virtual recording');
  assert.match(reader.text(),/Invalid or foreign virtual recording page/);assert.ok(!reader.text().includes('Finalized saved evidence'));
  assert.equal(reader.props('BUTTON','New virtual run').disabled,false,'bad historical page cannot change engine controls');
  const stalePage=job('late-page',{kind:'openRecording',recording:null});
  reader.on('open_virtual_recording',()=>stalePage);
  const late=reader.defer('get_virtual_workspace_job');await reader.click('Open virtual recording');
  reader.setCurrent({...snapshot(1,{token:'2',phase:'ready'}),instanceId:'replacement-instance',sessionRef:'replacement-instance:2'});
  await reader.tick();
  await reader.settle(late,job(stalePage.id,{state:'succeeded',kind:'openRecording',inspectionId:'old-inspection',recording:null,page:page()}));
  assert.ok(!reader.text().includes('Finalized saved evidence'),'late old-instance job cannot publish a page into a replacement instance');
  await reader.unmount();
  const expired=harness();expired.setCurrent(snapshot(30,{phase:'stopped',recordingAvailable:true,recording:recording('saved')}));await expired.mount();
  expired.on('open_virtual_recording',()=>job('expired-result',{kind:'openRecording',recording:null}));
  expired.on('get_virtual_workspace_job',()=>{throw Error('job result not retained');});
  await expired.click('Open virtual recording');await expired.tick();
  assert.equal(expired.props('BUTTON','New virtual run').disabled,true,'passive absence is not acknowledgement of an unknown job result');
  assert.match(expired.text(),/job result not retained/);
  assert.doesNotMatch(detailsText(expired),/job result not retained/,'job errors remain outside collapsed details');
  await expired.click('Recover current virtual workspace');
  assert.equal(expired.props('BUTTON','New virtual run').disabled,false,'explicit settled-owner recovery can release the pending presentation guard');
  assert.match(expired.text(),/Previous job result was not recovered/);
  assert.equal(expired.calls.filter(c=>c.command==='open_virtual_recording').length,1);
  await expired.unmount();
  // This exact file is produced/checked by the real native recording owner:
  // managed Start/action/100ms/Stop/Save -> immutable nine-fact reader page.
  // Only native IPC/time delivery is controlled here; projection fields and
  // original IDs/timestamps/payloads are not independently recreated.
  const produced=require('./fixtures/virtual-recording-workspace.json');
  const actual=harness({toolbar:true});actual.setCurrent(produced.ready);await actual.mount();
  assert.match(actual.toolbarText(), /Virtual workspace/, 'the real producer fixture is consumed through the relocated command area');
  actual.on('control_virtual_motor_workspace',args=>{
    assert.equal(args.expectedRevision,produced.ready.revision);assert.equal(args.action.kind,'start');
    actual.setCurrent(produced.admitted);return produced.admitted;
  });
  actual.on('get_virtual_workspace_job',({jobId})=>jobId===produced.admitted.job.id?produced.admitted.job:produced.opened);
  await actual.click('Start virtual run');
  assert.match(actual.text(),/ready.*0 ms virtual time/,'Start admission is not completed engine evidence');
  assert.equal(actual.props('BUTTON','Stop virtual run').disabled,true);
  actual.setCurrent(produced.started);await actual.tick();await actual.click('Recover current virtual workspace');
  actual.setCurrent(produced.observed);await actual.tick();
  assert.match(actual.text(),/10 ticks/);assert.match(actual.text(),/750 ticks/);assert.match(actual.text(),/raw #8/);
  actual.setCurrent(produced.saved);await actual.tick();
  actual.on('list_virtual_recordings',()=>produced.recordings);await actual.click('Refresh virtual recordings');
  actual.on('open_virtual_recording',args=>{assert.equal(args.recordingId,produced.recordings[0].id);return produced.opening;});
  const beforeActualOpen=actual.calls.length;await actual.click('Open virtual recording');
  assert.match(actual.text(),/Finalized saved evidence/);assert.match(actual.text(),/9 verified facts/);
  assert.match(actual.text(),/Recording started/);assert.match(actual.text(),/CAN frame observed/);
  assert.match(actual.text(),/0a 00 ee 02 03 00 64 00/);
  assert.equal(actual.props('BUTTON','Next virtual recording page').disabled,true);
  assert.ok(actual.calls.slice(beforeActualOpen).every(c=>['open_virtual_recording','get_virtual_workspace_job'].includes(c.command)),'historical Open never starts, advances or reruns the engine');
  await actual.unmount();
  console.log('Virtual recording UI: bounded jobs/progress, pending Stop refusal, uncertain admission, Save and owned immutable paging passed.');
})().catch(error=>{console.error(error);process.exitCode=1;});
