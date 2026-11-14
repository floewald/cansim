// Real panel with controlled replies; native/application composition is tested in Rust.
const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
const assert = require('node:assert/strict'), ts = require('typescript'), React = require('react');
const { renderToStaticMarkup } = require('react-dom/server');
const compiled = ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src/VirtualMotorWorkspace.tsx'), 'utf8'), {
  compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText;
function harness(preview = false) {
  let cursor = 0; const hooks = [], effects = [], calls = [], pending = [], exports = {};
  let initialRead = true, revision = 0;
  vm.runInNewContext(compiled, { exports, window:{setInterval() {return 1;}, clearInterval() {}}, require(name) {
    if (name === './dockLayout' || name === './VirtualGraphics') {
      const result = {};
      vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src', name === './dockLayout' ? 'dockLayout.ts' : 'VirtualGraphics.tsx'), 'utf8'), {
        compilerOptions: {jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},
      }).outputText, {exports:result, require(child) {
        if (child === './EngineeringChart') return {EngineeringChart: props => React.createElement('div', {'data-chart-series': JSON.stringify(props.series), 'data-overlay-shared-scale': props.overlaySharedScale, 'aria-label': 'Cyclic received-status chart', onClick: () => props.onSelect(props.series[0].samples[0].rawSequence)})};
        return require(child);
      }}); return result;
    }
    if (name === './EngineeringChart') return { EngineeringChart: props => React.createElement('div', {
      'data-chart-series': JSON.stringify(props.series), 'aria-label': 'Cyclic received-status chart',
    }) };
    // Stateful recording ownership is exercised with real React in its
    // companion test; this older manual-hook harness checks motor projections.
    if (name === './VirtualWorkspaceRecordings') return {VirtualWorkspaceRecordings:()=>null};
    if (name === './VirtualArxmlWatch') return {VirtualArxmlWatch:()=>null};
    if (name === './VirtualCanLinDemo') return {VirtualCanLinDemo:()=>null};
    if (name === './CaptureWorkspace') return {CaptureWorkspace:()=>null};
    if (name === './AscInspector') return {AscInspector:()=>null};
    if (name === './JiraTicket') return {JiraTicket:()=>null};
    if (name === './LocalTicket') return {LocalTicket:()=>null};
      if (name === './VirtualFdArxmlDemo') return {VirtualFdArxmlDemo:()=>null};
    if (name === './VirtualMotorProject') return {VirtualMotorProject:()=>null};
    if (name === './MatrixExplorer') return {MatrixExplorer:()=>null}; // Exercised in its own real-React component test.
    if (name === './WorkspacePanel') {
      const shared = {};
      vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src/WorkspacePanel.tsx'), 'utf8'), {
        compilerOptions: {jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},
      }).outputText, {exports:shared, require});
      return shared;
    }
    if (name === 'react') return { ...React,
      useState(initial) { const i = cursor++; if (!(i in hooks)) hooks[i] = typeof initial === 'function' ? initial() : initial;
        return [hooks[i], v => { hooks[i] = typeof v === 'function' ? v(hooks[i]) : v; }]; },
      useRef(initial) { const i = cursor++; return hooks[i] ??= { current: initial }; },
      useEffect(callback, deps) { const i = cursor++; const old = hooks[i];
        if (!old || deps.some((d, j) => d !== old.deps[j])) {
          old?.cleanup?.(); const entry = { deps, callback }; hooks[i] = entry;
          effects.push(() => { entry.cleanup = callback(); });
        } },
    };
    if (name === './desktopBridge') return { browserPreview: preview, invoke(command, args) {
      if (command === 'get_virtual_arxml_selection') return Promise.resolve({revision:'0', digest:null, channelPath:null});
      if (command === 'virtual_graphics_detached') return Promise.resolve(null);
      // Startup/poll races use the real-reconciler companion regression. This
      // manual-lifecycle harness starts with no owner and never advances timers.
      if (command === 'get_virtual_ai_access') return Promise.resolve({enabled:false, mode:'readOnly', endpoint:null,token:null,config:null});
      if (initialRead && command === 'get_virtual_motor_workspace' && args.token === null) {
        initialRead = false; return Promise.reject('no virtual workspace is open');
      }
      calls.push({ command, args }); return new Promise((resolve, reject) => pending.push({ resolve(next) {
        // Synthetic intermediate replies get fresh owner metadata; original
        // fixture payloads/projections remain unchanged. Real metadata and
        // stale revision forwarding are checked by native + shared-UI tests.
        if (typeof next === 'string') return resolve(next);
        const instanceId = next.instanceId ?? 'test-owner';
        resolve({...next, instanceId, sessionRef:`${instanceId}:${next.token}`, revision:String(++revision)});
      }, reject }));
    } };
    return require(name);
  } });
  const render = () => { cursor = 0; const tree = exports.VirtualMotorWorkspace();
    while (effects.length) effects.shift()(); return tree; };
  const all = tree => !tree || typeof tree !== 'object' ? [] : [tree, ...React.Children.toArray(typeof tree.type === 'function' ? tree.type(tree.props) : tree.props?.children).flatMap(all)];
  return { calls, pending, render, guide: exports.nextVirtualStep, html: () => renderToStaticMarkup(render()),
    node: (type, label) => all(render()).find(n => n.type === type && (n.props['aria-label'] === label || n.props.children === label)),
    unmount: () => hooks.forEach(h => h?.cleanup?.()),
    replay: () => { hooks.forEach(h => h?.cleanup?.()); hooks.forEach(h => { if (h?.callback) h.cleanup = h.callback(); }); },
    state: () => JSON.stringify(hooks),
  };
}
// Produced by the real native session/serializer. The Rust panel_contract test
// checks this exact fixture on every run, not an independently matching fake.
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/virtual-motor-workspace.json'), 'utf8'));
const ready = fixture.ready;
const running = { ...ready, phase: 'running' };
const click = (h, label) => h.node('button', label).props.onClick();
async function reply(h, action, report) { const request = click(h, action); h.pending.shift().resolve(report); await request; }
(async () => {
  const h = harness(); h.render(); h.render(); assert.equal(h.calls.length, 0);
  assert.equal(!!h.node('div', 'Virtual workspace setup'), true, 'setup is discoverable before opening');
  assert.match(h.html(), /Open a virtual workspace to see its network setup/);
  assert.ok(!h.node('section', 'Configured virtual network'), 'no topology is invented before a workspace is loaded');
  assert.ok(h.node('button', 'Open virtual servo demo'), 'servo demo is available without a generated file');
  assert.match(h.html(), /Next step:.*Open example/);
  const settled = {uncertain:false, busy:false, jobRunning:false, readerSubmitting:false, jobError:null};
  assert.match(h.guide({...ready, phase:'running', requestedTargetTicks:600, latestStatus:null, statusPeriodMs:1000}, settled), /1000 ms/);
  assert.match(h.guide({...ready, phase:'faulted', fault:'model fault'}, settled), /fault/);
  assert.match(h.guide({...ready, phase:'stopped', recording:{state:'failed'}}, settled), /failed.*not finalized/);
  assert.match(h.guide({...ready, phase:'stopped', recording:{state:'saved'}}, settled), /Saved virtual recordings/);
  assert.match(h.guide({...ready, phase:'stopped', recording:{state:'stopped'}}, settled), /Save virtual recording/);
  assert.match(h.guide({...ready, phase:'stopped'}, settled), /memory-only/i);
  assert.match(h.guide(running, {...settled, jobRunning:true}), /Wait.*storage/);
  assert.match(h.guide(running, {...settled, uncertain:true, jobRunning:true}), /Refresh.*uncertain/);
  assert.match(h.guide(running, {...settled, jobError:'job reply lost'}), /Inspect.*job/);
  assert.match(h.guide({...running, admittedCommands:256}, settled), /limit.*Stop virtual run/);
  assert.match(h.guide({...running, virtualTimeNs:'59900000001'}, settled), /limit.*Stop virtual run/);
  assert.match(h.guide(running, {...settled, readerSubmitting:true}), /Wait.*current request/);
  const demo = harness(); demo.render();
  const firstDemo = click(demo, 'Run two-network virtual demo');
  const duplicateDemo = click(demo, 'Run two-network virtual demo');
  assert.equal(demo.calls.length, 1, 'only one isolated demo request');
  assert.equal(demo.calls[0].command, 'run_virtual_two_motor_demo');
  assert.equal(demo.calls[0].args.targetA, 600); assert.equal(demo.calls[0].args.targetB, 0);
  // Generated by the actual native command; Rust checks equality with the producer.
  const twoMotorReport = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/two-motor-project-report.json'), 'utf8'));
  demo.pending.shift().resolve(twoMotorReport);
  await firstDemo; await duplicateDemo;
  assert.match(demo.html(), /standard · classic_data · 0x101/);
  assert.match(demo.html(), /motor-target-v1/); assert.match(demo.html(), /status period 100 ms/);
  assert.match(demo.html(), /can_a/); assert.match(demo.html(), /motor_a/); assert.match(demo.html(), /0x101/); assert.match(demo.html(), /0a 00 58 02 03 00 64 00/);
  assert.match(demo.html(), /100000000 ns/); assert.match(demo.html(), /#11/); assert.match(demo.html(), /can_b/); assert.match(demo.html(), /motor_b/);
  assert.equal(demo.calls.length, 1, 'report does not control the workspace');
  demo.node('input', 'CAN A target').props.onChange({target:{value:'1001'}});
  assert.equal(demo.node('button', 'Run two-network virtual demo').props.disabled, true);
  await click(demo, 'Run two-network virtual demo');
  assert.equal(demo.calls.length, 1, 'invalid target never reaches native');
  demo.node('input', 'CAN A target').props.onChange({target:{value:'400'}});
  const failedDemo = click(demo, 'Run two-network virtual demo');
  assert.equal(demo.calls[1].args.targetA, 400);
  demo.pending.shift().reject('demo failed'); await failedDemo;
  assert.match(demo.html(), /demo failed/);
  assert.doesNotMatch(demo.html(), /Original virtual observations/, 'failed run clears old result');

  const lin = harness(); lin.render();
  const linFirst = click(lin, 'Run virtual LIN demo');
  const linDuplicate = click(lin, 'Run virtual LIN demo');
  assert.equal(lin.calls.length, 1, 'LIN demo submits once');
  assert.equal(lin.calls[0].command, 'run_virtual_lin_demo');
  assert.equal(JSON.stringify(lin.calls[0].args), '{}');
  const linReport = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/virtual-lin-demo-report.json'), 'utf8'));
  lin.pending.shift().resolve(linReport); await linFirst; await linDuplicate;
  assert.match(lin.html(), /lin_demo · lin-unconditional-enhanced-v1/);
  assert.match(lin.html(), /Header/); assert.match(lin.html(), /Response/);
  assert.match(lin.html(), /lin_controller/); assert.match(lin.html(), /lin_responder/);
  assert.match(lin.html(), /10000000 ns/); assert.match(lin.html(), /0x50/);
  assert.match(lin.html(), /4a 55 93 e5/); assert.match(lin.html(), /0x96/);
  assert.equal(lin.calls.length, 1, 'isolated report never controls the workspace');
  const linFailure = click(lin, 'Run virtual LIN demo');
  lin.pending.shift().reject('LIN demo failed'); await linFailure;
  assert.match(lin.html(), /LIN demo failed/);
  assert.doesNotMatch(lin.html(), /lin-unconditional-enhanced-v1/, 'failure clears old report');
  const draft = harness(); draft.render();
  const previewDraft = click(draft, 'Preview servo panel');
  const duplicatePreview = click(draft, 'Preview servo panel');
  assert.equal(draft.calls.length, 1);
  assert.equal(draft.calls[0].command, 'preview_servo_panel_draft');
  assert.equal(draft.calls[0].args.draft.lowTargetTicks, 400);
  const authored = fs.readFileSync(path.join(__dirname, 'fixtures/servo-panel-draft.json'), 'utf8');
  draft.pending.shift().resolve(authored); await previewDraft; await duplicatePreview;
  assert.match(draft.html(), /Draft preview/); assert.match(draft.html(), /Servo controls/);
  assert.equal(draft.node('button', 'Low preset').props.disabled, true);
  draft.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/servo-panel.json'}});
  const saveDraft = click(draft, 'Save new servo workspace');
  const duplicateSave = click(draft, 'Save new servo workspace');
  assert.equal(draft.calls.length, 2); assert.equal(draft.calls[1].command, 'save_new_servo_panel_draft');
  assert.equal(draft.calls[1].args.path, '/tmp/servo-panel.json');
  draft.pending.shift().reject('file exists'); await saveDraft; await duplicateSave;
  assert.match(draft.html(), /file exists/); assert.equal(draft.node('input', 'New workspace file path').props.value, '/tmp/servo-panel.json');
  const retrySave = click(draft, 'Save new servo workspace');
  draft.pending.shift().resolve('/tmp/servo-panel.json'); await retrySave;
  assert.match(draft.html(), /Saved new workspace: \/tmp\/servo-panel.json/);
  draft.node('input', 'Panel title').props.onChange({target:{value:''}});
  const invalidTitle = click(draft, 'Preview servo panel');
  draft.pending.shift().reject('invalid panel title'); await invalidTitle;
  assert.match(draft.html(), /invalid panel title/);
  assert.equal(draft.node('input', 'Panel title').props.value, '');

  draft.node('input', 'Low target ticks').props.onChange({target:{value:'1001'}});
  assert.equal(draft.node('button', 'Preview servo panel').props.disabled, true);
  await click(draft, 'Preview servo panel'); assert.equal(draft.calls.length, 4);
  const draftRace = harness(); draftRace.render();
  const stalePreview = click(draftRace, 'Preview servo panel');
  draftRace.node('input', 'Panel title').props.onChange({target:{value:'Changed title'}});
  draftRace.pending.shift().resolve(authored); await stalePreview;
  assert.equal(draftRace.node('div', 'Servo panel draft preview'), undefined, 'late preview must not validate changed fields');
  const freshPreview = click(draftRace, 'Preview servo panel');
  const revised = JSON.parse(authored); revised.panel.title = 'Changed title';
  draftRace.pending.shift().resolve(JSON.stringify(revised)); await freshPreview;
  draftRace.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/earlier.json'}});
  const staleSave = click(draftRace, 'Save new servo workspace');
  draftRace.node('input', 'Panel title').props.onChange({target:{value:'Newer draft'}});
  draftRace.pending.shift().resolve('/tmp/earlier.json'); await staleSave;
  assert.match(draftRace.html(), /Saved earlier draft: \/tmp\/earlier.json/);
  assert.match(draftRace.html(), /current draft or destination has changed/);
  const pathRace = harness(); pathRace.render();
  const pathPreview = click(pathRace, 'Preview servo panel');
  pathRace.pending.shift().resolve(authored); await pathPreview;
  pathRace.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/first.json'}});
  const firstSave = click(pathRace, 'Save new servo workspace');
  pathRace.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/second.json'}});
  pathRace.pending.shift().resolve('/tmp/first.json'); await firstSave;
  assert.match(pathRace.html(), /Saved earlier draft: \/tmp\/first.json/);
  assert.match(pathRace.html(), /current draft or destination has changed/);
  const queued = harness(); queued.render();
  const queuedPreview = click(queued, 'Preview servo panel');
  queued.pending.shift().resolve(authored); await queuedPreview;
  queued.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/queued.json'}});
  const oldSaveHandler = queued.node('button', 'Save new servo workspace').props.onClick;
  const oldEditHandler = queued.node('input', 'Panel title').props.onChange;
  oldEditHandler({target:{value:'Changed before rerender'}});
  const queuedSave = oldSaveHandler();
  assert.equal(queued.calls.length, 1, 'queued Save refuses a preview invalidated before rerender');
  await queuedSave;
  const queuedPath = harness(); queuedPath.render();
  const queuedPathPreview = click(queuedPath, 'Preview servo panel');
  queuedPath.pending.shift().resolve(authored); await queuedPathPreview;
  queuedPath.node('input', 'New workspace file path').props.onChange({target:{value:'/tmp/first-queued.json'}});
  const oldPathSave = queuedPath.node('button', 'Save new servo workspace').props.onClick;
  const oldPathEdit = queuedPath.node('input', 'New workspace file path').props.onChange;
  oldPathEdit({target:{value:'/tmp/second-queued.json'}});
  const queuedPathSave = oldPathSave();
  assert.equal(queuedPath.calls.length, 1, 'queued Save refuses old destination before rerender');
  await queuedPathSave;
  const queuedPreviewEdit = harness(); queuedPreviewEdit.render();
  const oldPreviewHandler = queuedPreviewEdit.node('button', 'Preview servo panel').props.onClick;
  const queuedTitleEdit = queuedPreviewEdit.node('input', 'Panel title').props.onChange;
  queuedTitleEdit({target:{value:'Queued new title'}});
  const oldPreview = oldPreviewHandler();
  assert.equal(queuedPreviewEdit.calls.length, 0, 'queued Preview refuses old draft before rerender');
  await oldPreview;
  const servo = harness(); servo.render();
  const servoOpen = click(servo, 'Open virtual servo demo');
  const servoDuplicate = click(servo, 'Open virtual servo demo');
  assert.equal(servo.calls.length, 1);
  assert.equal(servo.calls[0].command, 'load_virtual_servo_example');
  assert.equal(servo.calls[0].args.expectedRevision, '0');
  servo.pending.shift().resolve(ready); await servoOpen; await servoDuplicate;
  await reply(servo, 'Start virtual run', running);
  assert.equal(servo.node('button', 'Open virtual servo demo').props.disabled, true);
  await click(servo, 'Open virtual servo demo');
  assert.equal(servo.calls.length, 2, 'a running servo demo cannot be replaced');
  const open = click(h, 'Open example'); const duplicate = click(h, 'Open example');
  assert.equal(h.calls.length, 1); assert.equal(h.calls[0].command, 'load_virtual_motor_workspace');
  assert.equal(h.calls[0].args.path, null); assert.equal(h.node('button', 'Open example').props.disabled, true);
  h.pending.shift().resolve(ready); await open; await duplicate;
  assert.equal(!!h.node('div', 'Virtual workspace setup'), true, 'loaded workspace keeps setup in its browser');
  assert.ok(h.node('details', 'Virtual workspace details'), 'source and successful-job detail have one disclosure');
  assert.match(h.html(), /Next step:.*Start virtual run/);
  assert.match(h.html(), /manual stepping/); assert.match(h.html(), /No status received yet/);
  assert.equal(h.node('button', 'Target direction_1').props.disabled, true);
  await click(h, 'Target direction_1'); assert.equal(h.calls.length, 1, 'handler refuses target before Start');
  await reply(h, 'Start virtual run', running);
  assert.match(h.html(), /Next step:.*Choose.*Panel/);
  assert.equal(h.node('button', 'Open example').props.disabled, true);
  await click(h, 'Open example'); assert.equal(h.calls.length, 2, 'cannot replace a running run');
  const target = click(h, 'Target direction_1');
  assert.equal(h.calls.at(-1).args.token, '1'); assert.equal(h.calls.at(-1).args.action.kind, 'target');
  assert.equal(h.calls.at(-1).args.action.actionId, 'direction_1');
  h.pending.shift().resolve({ ...running, requestedTargetTicks: 750, admittedCommands: 1 }); await target;
  assert.match(h.html(), /Next step:.*Advance 100 ms/);
  assert.match(h.html(), /Requested target<\/dt><dd>750 ticks/); assert.match(h.html(), /No status received yet/);
  const observed = { ...running, virtualTimeNs: '100000000', requestedTargetTicks: 750, admittedCommands: 1,
    latestStatus: { rawSequence: '8', atNs: '100000000', targetTicks: 750, actualTicks: 10, moving: true },
    statusSamples: [{ rawSequence: '8', atNs: '100000000', targetTicks: 750, actualTicks: 10, moving: true }],
    observations: [{ sequence: '8', atNs: '100000000', identifier: 257, data: [10, 0, 238, 2, 3, 0, 100, 0] }], totalObservations: '65', omittedObservations: '64' };
  await reply(h, 'Advance 100 ms', observed);
  assert.match(h.html(), /Next step:.*Inspect Graphics and Raw trace/);
  const pointOnly = JSON.parse(h.node('div', 'Cyclic received-status chart').props['data-chart-series']);
  assert.deepEqual(pointOnly.map(signal => signal.colour), ['var(--wb-signal-actual)', 'var(--wb-signal-target)'], 'virtual signals use theme-aware palette');
  assert.deepEqual(pointOnly.map(series => series.samples.map(sample => sample.rawSequence)), [['8'], ['8']], 'one-shot status renders only its received point');
  assert.match(h.html(), /Received status in the loaded raw window/);
  assert.equal(h.calls.at(-1).args.action.deltaMs, 100);
  assert.match(h.html(), /Reported actual<\/dt><dd>10 ticks/); assert.match(h.html(), /raw #8/);
  assert.match(h.html(), /64 earlier observations omitted from this display/); assert.match(h.html(), /not CAN loss/);
  assert.match(h.html(), /0x101/); assert.match(h.html(), /0a 00 ee 02 03 00 64 00/);
  assert.match(h.html(), /Select a chart marker or raw frame to inspect it/);
  const selectionCalls = h.calls.length;
  click(h, 'Inspect virtual raw frame 8');
  assert.match(h.html(), /Selected frame #8/);
  assert.match(h.html(), /Reported position<\/dt><dd>10 ticks/);
  assert.match(h.html(), /Reported target<\/dt><dd>750 ticks/);
  assert.match(h.html(), /Original frame/);
  assert.equal(h.calls.length, selectionCalls, 'inspection never calls the native owner');
  click(h, 'Graphics view');
  assert.equal(h.node('button', 'Graphics view').props['aria-pressed'], true);
  assert.equal(h.node('section', 'Panel pane').props.hidden, true);
  assert.equal(h.node('section', 'Graphics pane').props.hidden, false);
  assert.match(h.html(), /Selected frame #8/);
  click(h, 'All views');
  assert.equal(h.node('section', 'Panel pane').props.hidden, false);
  assert.equal(h.node('section', 'Raw trace pane').props.hidden, false);
  click(h, 'Raw trace view');
  assert.equal(h.node('button', 'Raw trace view').props['aria-pressed'], true);
  assert.equal(h.node('section', 'Raw trace pane').props.hidden, false);
  assert.equal(h.node('section', 'Graphics pane').props.hidden, true);
  click(h, 'All views');
  assert.equal(h.calls.length, selectionCalls, 'changing views must not affect the run');
  const composed = harness(); composed.render(); await reply(composed, 'Open example', ready);
  await reply(composed, 'Start virtual run', running);
  await reply(composed, 'Advance 100 ms', fixture.observed);
  assert.match(composed.html(), /Reported actual<\/dt><dd>10 ticks/);
  assert.match(composed.html(), /raw #7/); assert.match(composed.html(), /0a 00 ee 02 03 00 64 00/);
  // An uncertain command completion must not authorize more input using the previous snapshot.
  const failed = click(h, 'Target direction_2'); h.pending.shift().reject('reply lost'); await failed;
  assert.match(h.html(), /Next step:.*Refresh virtual snapshot.*uncertain/);
  assert.match(h.html(), /reply lost/); assert.equal(h.node('button', 'Advance 100 ms').props.disabled, true);
  await click(h, 'Advance 100 ms'); assert.equal(h.calls.length, 5);
  assert.equal(h.node('button', 'Stop virtual run').props.disabled, false, 'Stop remains available for recovery');
  await reply(h, 'Refresh virtual snapshot', observed);
  assert.equal(h.calls.at(-1).command, 'get_virtual_motor_workspace');
  assert.equal(h.node('button', 'Advance 100 ms').props.disabled, false);
  const wrong = click(h, 'Advance 100 ms'); h.pending.shift().resolve({ ...observed, token: '2' }); await wrong;
  assert.match(h.html(), /different virtual run/); assert.match(h.html(), /100 ms/);
  await reply(h, 'Stop virtual run', { ...observed, phase: 'stopped' });
  assert.equal(h.node('button', 'Target direction_1').props.disabled, true);
  await reply(h, 'New virtual run', { ...ready, token: '2' });
  assert.match(h.html(), /No status received yet/); assert.ok(!h.html().includes('raw #8'));
  h.node('input', 'Generated workspace path').props.onChange({ target: { value: '/tmp/my-workspace.json' } });
  await reply(h, 'Open generated workspace', { ...ready, token: '3' });
  assert.equal(h.calls.at(-1).args.path, '/tmp/my-workspace.json');
  await reply(h, 'Start virtual run', { ...running, token: '3', admittedCommands: 256 });
  assert.equal(h.node('button', 'Target direction_1').props.disabled, true);
  await reply(h, 'Refresh virtual snapshot', { ...ready, token: '3', phase: 'completed', virtualTimeNs: '60000000000' });
  assert.equal(h.node('button', 'Advance 100 ms').props.disabled, true);
  assert.equal(h.node('button', 'New virtual run').props.disabled, false);
  const gone = harness(); gone.render(); const late = click(gone, 'Open example'), pending = gone.pending.shift();
  gone.unmount(); const before = gone.state(); pending.resolve(ready); await late; assert.equal(gone.state(), before);
  const replayed = harness(); replayed.render(); const stale = click(replayed, 'Open example'), old = replayed.pending.shift();
  replayed.replay(); old.resolve(ready); await stale;
  assert.ok(!replayed.html().includes('Start virtual run')); assert.equal(replayed.node('button', 'Open example').props.disabled, false);
  const preview = harness(true); assert.match(preview.html(), /unavailable in browser preview/); assert.equal(preview.calls.length, 0);
  const retry = harness(); retry.render(); const failedLoad = click(retry, 'Open example');
  retry.pending.shift().reject('invalid file'); await failedLoad;
  assert.equal(retry.node('button', 'Open example').props.disabled, false, 'initial load failure must not strand a tokenless panel');
  await reply(retry, 'Open example', ready);
  // Native replacement can succeed even when the reply is lost. Recover the
  // current owner explicitly, without issuing another replacement or Start.
  await reply(retry, 'Start virtual run', running);
  await reply(retry, 'Stop virtual run', { ...running, phase: 'stopped' });
  const lostNew = click(retry, 'New virtual run'); retry.pending.shift().reject('new run reply lost'); await lostNew;
  await reply(retry, 'Recover current virtual workspace', { ...ready, token: '2' });
  assert.equal(retry.calls.at(-1).command, 'get_virtual_motor_workspace');
  assert.equal(retry.calls.at(-1).args.token, null);
  await reply(retry, 'Start virtual run', { ...running, token: '2' });
  assert.equal(retry.calls.at(-1).args.token, '2');
  const reloaded = harness(); reloaded.render();
  await reply(reloaded, 'Recover current virtual workspace', running);
  assert.equal(reloaded.calls.length, 1, 'explicit recovery is passive; startup current-owner inspection never Starts');
  assert.equal(reloaded.node('button', 'Stop virtual run').props.disabled, false);
  // Actual Python -> native DTO producer fixture, checked by the Rust test.
  // Layout consumes native values, while host lifecycle/uncertainty gates stay fixed.
  const defined = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/defined-virtual-motor-workspace.json'), 'utf8'));
  const panel = harness(); panel.render(); assert.equal(panel.calls.length, 0);
  await reply(panel, 'Open example', defined.ready);
  assert.match(panel.html(), /Servo controls/);
  assert.match(panel.html(), /ECU-reported model position<\/dt><dd>No status received/);
  assert.match(panel.html(), /Status received<\/dt><dd>No status received/);
  assert.equal(panel.node('button', 'High preset').props.disabled, true);
  await click(panel, 'High preset'); assert.equal(panel.calls.length, 1);
  const panelRunning = { ...defined.ready, phase: 'running' };
  await reply(panel, 'Start virtual run', panelRunning);
  const intent = { ...panelRunning, requestedTargetTicks: 600, admittedCommands: 1,
    panel: { ...panelRunning.panel, widgets: panelRunning.panel.widgets.map(w =>
      w.source === 'motor.requested_target_ticks' ? { ...w, value: 600 } : w) } };
  await reply(panel, 'High preset', intent);
  assert.equal(panel.calls.at(-1).args.action.actionId, 'high');
  assert.match(panel.html(), /Requested target<\/dt><dd>600 ticks/);
  assert.match(panel.html(), /ECU-reported model position<\/dt><dd>No status received/);
  await reply(panel, 'Advance 100 ms', defined.observed);
  assert.match(panel.html(), /ECU-reported model position<\/dt><dd>10 ticks/);
  assert.match(panel.html(), /Status received<\/dt><dd>Received \(historical status\)/);
  assert.match(panel.html(), /raw #7/);
  click(panel, 'Inspect virtual raw frame 7');
  assert.match(panel.html(), /Selected frame #7/);
  // Exact two-status DTO produced and checked by the native shared-owner test.
  const history = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/servo-history-native.json'), 'utf8'));
  await reply(panel, 'Advance 100 ms', history);
  const servoChart = JSON.parse(panel.node('div', 'Cyclic received-status chart').props['data-chart-series']);
  assert.deepEqual(servoChart[0].samples.map(sample => [sample.rawSequence, sample.timeMs, sample.value]),
    [['7', 100, 10], ['11', 200, 20]], 'one-shot chart shows only actual received history');
  click(panel, 'Inspect virtual raw frame 11');
  assert.match(renderToStaticMarkup(panel.node('aside', 'Virtual selected frame')), /Reported position<\/dt><dd>20 ticks/);
  panel.node('div', 'Cyclic received-status chart').props.onClick();
  assert.match(renderToStaticMarkup(panel.node('aside', 'Virtual selected frame')), /Selected frame #7/);
  assert.match(renderToStaticMarkup(panel.node('aside', 'Virtual selected frame')), /Reported position<\/dt><dd>10 ticks/, 'an older point selects its own status');
  const beforePassive = panel.calls.length;
  panel.render(); panel.render(); assert.equal(panel.calls.length, beforePassive);
  const lateWrong = click(panel, 'Low preset');
  panel.pending.shift().resolve({ ...defined.observed, token: '2' }); await lateWrong;
  assert.match(panel.html(), /different virtual run/);
  assert.equal(panel.node('button', 'High preset').props.disabled, true);
  assert.equal(panel.node('button', 'Stop virtual run').props.disabled, false);
  const evicted = { ...defined.observed, statusSamples: [], observations: [], omittedObservations: '72', totalObservations: '72' };
  await reply(panel, 'Refresh virtual snapshot', evicted);
  assert.match(panel.html(), /ECU-reported model position<\/dt><dd>10 ticks/);
  assert.match(panel.html(), /raw #7/);
  assert.equal(JSON.parse(panel.node('div', 'Cyclic received-status chart').props['data-chart-series'])[0].samples.length, 0,
    'the chart does not reintroduce a status outside the loaded raw window');
  assert.match(panel.html(), /Selected frame #7 is outside the loaded raw window/);
  const legacyEvicted = {...evicted}; delete legacyEvicted.statusSamples;
  await reply(panel, 'Refresh virtual snapshot', legacyEvicted);
  assert.equal(JSON.parse(panel.node('div', 'Cyclic received-status chart').props['data-chart-series'])[0].samples.length, 0,
    'a legacy snapshot cannot reintroduce an evicted latest status');
  await reply(panel, 'Stop virtual run', { ...evicted, phase: 'stopped' });
  assert.equal(panel.node('button', 'High preset').props.disabled, true);
  await reply(panel, 'New virtual run', { ...defined.ready, token: '2' });
  assert.match(panel.html(), /ECU-reported model position<\/dt><dd>No status received/);
  assert.ok(!panel.html().includes('raw #7'));
  // This exact DTO comes from the real Python -> native owner test. Only chart
  // rendering is stubbed here; chart geometry/gestures have their own suite.
  const cyclic = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/cyclic-virtual-motor-workspace.json'), 'utf8'));
  const cycle = harness(); cycle.render();
  await reply(cycle, 'Open example', cyclic.ready);
  assert.match(cycle.html(), /20 ms deadline/);
  assert.match(cycle.html(), /no transmission until an input is staged/);
  assert.match(cycle.html(), /Model position<\/dt><dd>No status received/);
  assert.equal(cycle.node('button', 'Stage high target').props.disabled, true);
  await reply(cycle, 'Start virtual run', {...cyclic.ready, phase:'running'});
  await reply(cycle, 'Stage high target', {...cyclic.ready, phase:'running', requestedTargetTicks:600, admittedCommands:1});
  assert.equal(cycle.calls.at(-1).args.action.actionId, 'high');
  await reply(cycle, 'Advance 100 ms', cyclic.observed);
  assert.match(cycle.html(), /Model position<\/dt><dd>8 ticks/);
  assert.match(cycle.html(), /5 cyclic command frames/);
  assert.match(cycle.html(), /1 admitted input actions/);
  const chart = JSON.parse(cycle.node('div', 'Cyclic received-status chart').props['data-chart-series']);
  assert.equal(cycle.node('div', 'Cyclic received-status chart').props['data-overlay-shared-scale'], true, 'the native-produced virtual fixture opts into the compatible shared scale');
  assert.equal(chart[0].samples[0].rawSequence, '23');
  assert.equal(chart[0].samples[0].timeMs, 100);
  assert.equal(chart[0].samples[0].value, 8);
  assert.equal(chart[1].samples[0].value, 600);
  click(cycle, 'Inspect virtual raw frame 19');
  const commandInspector = renderToStaticMarkup(cycle.node('aside', 'Virtual selected frame'));
  assert.match(commandInspector, /Selected frame #19/);
  assert.match(commandInspector, /0x100/);
  assert.doesNotMatch(commandInspector, /Reported position|Reported target/, 'a command must not inherit the later status projection');
  assert.match(commandInspector, /58 02 01/);
  const requests = cycle.calls.length;
  cycle.render(); cycle.render(); assert.equal(cycle.calls.length, requests);
  await reply(cycle, 'Stop virtual run', {...cyclic.observed, phase:'stopped'});
  assert.equal(cycle.node('button', 'Stage high target').props.disabled, true);
  await reply(cycle, 'New virtual run', {...cyclic.ready, token:'2'});
  assert.equal(JSON.parse(cycle.node('div', 'Cyclic received-status chart').props['data-chart-series'])[0].samples.length, 0);
  console.log('Virtual workspace panel passed: manual lifecycle, intent/status separation, uncertainty and lifetime isolation.');
})().catch(e => { console.error(e); process.exitCode = 1; });
