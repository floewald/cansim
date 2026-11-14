// The real React reconciler + controlled native IPC. This proves presentation
// concurrency/permission handling, not a native window or an MCP client hookup.
const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
const assert = require('node:assert/strict'), ts = require('typescript'), React = require('react');
const host = require('./react-host.cjs').install();
const {createRoot} = require('react-dom/client');
const fixture = require('./fixtures/cyclic-virtual-motor-workspace.json');
const timers = new Set(), clipboard = [];
window.setInterval = f => {timers.add(f); return f;};
window.clearInterval = f => timers.delete(f);
const navigator = {clipboard: {async writeText(value) {clipboard.push(value);}}};
const compile = file => ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src', file), 'utf8'), {
  compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},
}).outputText;
const snapshot = (revision, additions = {}) => ({...fixture.ready, ...additions, instanceId:'desktop-instance',
  sessionRef:additions.token ? `desktop-instance:${additions.token}` : 'desktop-instance:1', revision:String(revision)});
const disabledAccess = {enabled:false, mode:'readOnly', endpoint:null, token:null, config:null};
const flush = async () => {await Promise.resolve(); await Promise.resolve();};
function harness({preview = false, toolbar = false, navigation = false, sourceSelection = false, signalWatch = false, benchTools = false} = {}) {
  const toolbarTarget = toolbar ? document.createElement("div") : null;
  if (toolbarTarget) document.appendChild(toolbarTarget);
  const nodes = () => [...host.all(), ...(toolbarTarget ? (function visit(node) {return [node, ...node.children.flatMap(visit)];})(toolbarTarget) : [])];
  let current = null, access = disabledAccess;
  const calls = [], deferred = new Map(), responders = new Map(), out = {};
  async function invoke(command, args) {
    if (command === 'get_virtual_arxml_selection') return responders.has(command) ? responders.get(command)(args) : {revision:'0', digest:null, channelPath:null};
    calls.push({command, args});
    const pause = deferred.get(command);
    if (pause) {deferred.delete(command); return pause.promise;}
    if (responders.has(command)) return responders.get(command)(args);
    if (command === 'get_virtual_motor_workspace') {
      if (!current) throw Error('no virtual workspace is open');
      return current;
    }
    if (command === 'get_virtual_ai_access') return access;
    if (command === 'virtual_graphics_detached') return null;
    if (command === 'enable_virtual_ai_access') {
      access = {enabled:true, mode:args.mode, endpoint:'127.0.0.1:12345', token:'PRIVATE', config:'SECRET CONFIG'};
      return access;
    }
    if (command === 'disable_virtual_ai_access') return access = disabledAccess;
    if (command === 'load_virtual_motor_workspace') return current = snapshot(1);
    if (command === 'control_virtual_motor_workspace') {
      assert.equal(args.expectedRevision, current.revision, 'native owner requires exact observed revision');
      const revision = String(BigInt(current.revision) + 1n);
      return current = {...current, revision, phase: args.action.kind === 'stop' ? 'stopped' : 'running'};
    }
    throw Error(`unexpected command ${command}`);
  }
  vm.runInNewContext(compile('VirtualMotorWorkspace.tsx'), {exports:out, window, navigator, require(name) {
    if (name === './desktopBridge') return {browserPreview:preview, invoke};
    if (name === './VirtualArxmlWatch') {
      if (!signalWatch) return {VirtualArxmlWatch:()=>null};
      const module = {};
      vm.runInNewContext(compile('VirtualArxmlWatch.tsx'), {exports:module, window, require(child) {
        if(child === './desktopBridge') return {invoke};
        return require(child);
      }}); return module;
    }
    if (name === './VirtualCanLinDemo') {
      if (!benchTools) return {VirtualCanLinDemo:()=>null};
      const module = {};
      vm.runInNewContext(compile('VirtualCanLinDemo.tsx'), {exports:module, window, TextDecoder, require(child) {
        if(child === './desktopBridge') return {invoke};
        return require(child);
      }}); return module;
    }
    if (name === './CaptureWorkspace') return {CaptureWorkspace:()=>null};
    if (name === './AscInspector') return {AscInspector:()=>null};
    if (name === './JiraTicket') return {JiraTicket:()=>null};
    if (name === './LocalTicket') {
      if (!benchTools) return {LocalTicket:()=>null};
      const module = {};
      vm.runInNewContext(compile('LocalTicket.tsx'), {exports:module, window, require(child) {
        if(child === './desktopBridge') return {invoke};
        if(child === './TicketComparison') {
          const comparison = {};
          vm.runInNewContext(compile('TicketComparison.tsx'), {exports:comparison, require(dependency) {
            if(dependency === './desktopBridge') return {invoke};
            return require(dependency);
          }});
          return comparison;
        }
        return require(child);
      }}); return module;
    }
    if (name === './VirtualFdArxmlDemo') {
      if (!benchTools) return {VirtualFdArxmlDemo:()=>null};
      const module = {};
      vm.runInNewContext(compile('VirtualFdArxmlDemo.tsx'), {exports:module, window, TextDecoder, require(child) {
        if(child === './desktopBridge') return {invoke};
        return require(child);
      }}); return module;
    }
    if (name === './VirtualMotorProject') {
      if (!benchTools) return {VirtualMotorProject:()=>null};
      const module = {};
      vm.runInNewContext(compile('VirtualMotorProject.tsx'), {exports:module, window, TextDecoder, require(child) {
        if(child === './desktopBridge') return {invoke};
        return require(child);
      }}); return module;
    }
    if (name === './MatrixExplorer') {
      if (!benchTools) return {MatrixExplorer:()=>null};
      const module = {};
      vm.runInNewContext(compile('MatrixExplorer.tsx'), {exports:module, window, TextDecoder, require(child) {
        if(child === './desktopBridge') return {invoke};
        return require(child);
      }}); return module;
    }
    if (name === './dockLayout' || name === './VirtualGraphics') {
      const module = {};
      vm.runInNewContext(compile(name === './dockLayout' ? 'dockLayout.ts' : 'VirtualGraphics.tsx'), {exports:module, require(child) {
        if (child === './EngineeringChart') return {EngineeringChart: props => React.createElement('button', {onClick:() => props.onSelect('23')}, 'Select raw chart point')};
        return require(child);
      }}); return module;
    }
    if (name === './EngineeringChart') return {EngineeringChart: props => React.createElement('button', {onClick:() => props.onSelect('23')}, 'Select raw chart point')};
    if (name === './WorkspacePanel' || name === './VirtualWorkspaceRecordings') {
      const panel = {};
      vm.runInNewContext(compile(name === './WorkspacePanel' ? 'WorkspacePanel.tsx' : 'VirtualWorkspaceRecordings.tsx'), {exports:panel, window, require(module) {
        if (module === './desktopBridge') return {browserPreview:preview,invoke};
        if (module === './EngineeringChart') return {EngineeringChart: props => React.createElement('div', null,
          React.createElement('span', null, props.legendLabel, ' · ', props.sampleTimeContext),
          props.series[0].samples.map(sample => React.createElement('span', {key:sample.rawSequence}, `raw #${sample.rawSequence} at ${sample.timeMs} ms; `)),
          React.createElement('button', {onClick:() => props.onSelect(props.series[0].samples[0].rawSequence)}, 'Select saved chart point'))};
        return require(module);
      }});
      return panel;
    }
    return require(name);
  }});
  function TestWorkspace() {
    const [area, setArea] = React.useState('operate');
    const [showAnalysisRecordings, setShowAnalysisRecordings] = React.useState(true);
    const active = area === 'operate';
    return React.createElement(React.Fragment, null,
      navigation && React.createElement('button', {onClick: () => setArea(current => current === 'operate' ? 'bench' : current === 'bench' ? 'analysis' : 'operate')}, 'Switch simulated workspace'),
      sourceSelection && React.createElement('button', {onClick: () => setShowAnalysisRecordings(value => !value)}, 'Switch analysis source'),
      React.createElement(out.VirtualMotorWorkspace, {toolbarTarget, active, area, showAnalysisRecordings, onOpenRecordings:() => {setShowAnalysisRecordings(true); setArea('analysis');}}));
  }
  const root = createRoot(host.root);
  const props = node => node[Object.keys(node).find(k => k.startsWith('__reactProps'))];
  function element(tag, label) {
    const result = nodes().find(n => n.tagName === tag && (n.textContent === label || n.attributes['aria-label'] === label));
    assert.ok(result, `missing ${tag} ${label}`); return result;
  }
  return {calls, setCurrent(value) {current = value;}, text:() => host.root.textContent + (toolbarTarget?.textContent ?? ""),
    toolbarText:() => toolbarTarget?.textContent ?? "",
    on(command, handler) {responders.set(command,handler);},
    props: (tag, label) => props(element(tag, label)),
    node: (tag, label) => element(tag, label),
    async mount() {await React.act(async () => {root.render(React.createElement(TestWorkspace)); await flush();});},
    async click(label) {await React.act(async () => {await props(element('BUTTON', label)).onClick(); await flush();});},
    async change(tag, label, value) {await React.act(async () => props(element(tag, label)).onChange({target:{value}}));},
    async drag(from, to) {await React.act(async () => {props(element('HEADER', from)).onDragStart({dataTransfer:{setData(){}}}); props(element('HEADER', to)).onDrop({preventDefault(){}});});},
    async cancelDragAndDrop(from, to) {await React.act(async () => {const source=props(element('HEADER', from)); source.onDragStart({dataTransfer:{setData(){}}}); source.onDragEnd(); props(element('HEADER', to)).onDrop({preventDefault(){}});});},
    paneOrder: label => element('HEADER', label).parentNode.style.order,
    async tick() {await React.act(async () => {await Promise.all([...timers].map(f => f())); await flush();});},
    async startClick(label) {await React.act(async () => {props(element('BUTTON', label)).onClick(); await flush();});},
    async startTick() {await React.act(async () => {for (const f of [...timers]) f(); await flush();});},
    defer(command) {let resolve, reject; const promise = new Promise((yes, no) => {resolve=yes; reject=no;}); const entry = {promise, resolve, reject}; deferred.set(command, entry); return entry;},
    async settle(entry, value, failure = false) {await React.act(async () => {entry[failure ? 'reject' : 'resolve'](value); await flush();});},
    async unmount() {await React.act(async () => root.unmount()); if (toolbarTarget) document.removeChild(toolbarTarget);},
  };
}
module.exports = {harness,snapshot,fixture};
if (require.main === module) (async () => {
  const h = harness(); await h.mount();
  assert.deepEqual(h.calls.map(c => c.command).sort(), ['get_virtual_ai_access', 'get_virtual_motor_workspace', 'virtual_graphics_detached']);
  assert.ok(!h.text().includes('no virtual workspace is open'), 'empty startup is quiet');
  await h.click('Open example'); assert.equal(h.calls.at(-1).args.expectedRevision, '0');
  assert.match(h.text(), /desktop-instance:1/, 'UI exposes the same session reference as MCP');
  await h.click('Start virtual run'); assert.equal(h.calls.at(-1).args.expectedRevision, '1');
  h.setCurrent(snapshot(4, {...fixture.observed, phase:'running'})); await h.tick();
  assert.match(h.text(), /100 ms virtual time/); assert.match(h.text(), /8 ticks/);
  assert.equal(h.calls.at(-1).command, 'get_virtual_motor_workspace', 'poll is passive, never Advance');
  await h.click('Select raw chart point'); assert.match(h.text(), /Selected raw #23/);
  const beforeTraceSelect = h.calls.length;
  await h.click('Inspect virtual raw frame 19'); assert.match(h.text(), /Selected raw #19/);
  assert.equal(h.calls.length, beforeTraceSelect, 'selecting raw evidence is a local presentation action');
  await h.click('Select raw chart point'); assert.match(h.text(), /Selected raw #23/);

  let open = null;
  h.on('open_virtual_graphics', args => { assert.deepEqual(JSON.parse(JSON.stringify(args)), {instanceId:'desktop-instance',sessionRef:'desktop-instance:1',token:'1'}); open=args; });
  h.on('virtual_graphics_detached', () => open);
  const beforeDetach=h.calls.length;
  await h.click('Detach graphics'); assert.match(h.text(), /Graphics is detached/);
  open=null; await h.tick(); assert.ok(!h.text().includes('Graphics is detached'));
  assert.ok(h.calls.slice(beforeDetach).every(c=>['open_virtual_graphics','virtual_graphics_detached','get_virtual_motor_workspace'].includes(c.command)),'view lifecycle never controls the owner');
  h.setCurrent(snapshot(5, {token:'2', sessionRef:'desktop-instance:2'})); await h.tick();
  assert.ok(!h.text().includes('Selected raw #23'), 'external replacement clears old selection');
  await h.click('Start virtual run'); assert.equal(h.calls.at(-1).args.token, '2');
  // An old passive reply must not overwrite a newer completed mutation.
  const old = h.defer('get_virtual_motor_workspace'); await h.startTick();
  await h.click('Stage high target');
  await h.settle(old, snapshot(5, {token:'2', sessionRef:'desktop-instance:2'}));
  assert.equal(h.props('BUTTON','Stage high target').disabled, false, 'stale poll did not restore Ready');
  h.setCurrent(snapshot(6, {token:'2', phase:'ready'})); await h.tick();
  assert.equal(h.props('BUTTON','Stage high target').disabled, false, 'a lower owner revision cannot rewind even without an in-flight mutation');
  // Polls may display fresh external state, but must not erase uncertain writes.
  const lost = h.defer('control_virtual_motor_workspace'); await h.startClick('Advance 100 ms');
  const beforeDuplicate = h.calls.length; await h.startClick('Advance 100 ms');
  assert.equal(h.calls.length,beforeDuplicate,'pending duplicate handler cannot submit another mutation');
  await h.settle(lost, 'reply lost', true);
  h.setCurrent(snapshot(9, {token:'2', sessionRef:'desktop-instance:2', phase:'running', virtualTimeNs:'200000000'}));
  await h.tick(); assert.match(h.text(), /200 ms virtual time/);
  assert.match(h.text(), /reply lost/); assert.equal(h.props('BUTTON','Advance 100 ms').disabled,true);
  await h.click('Refresh virtual snapshot'); assert.equal(h.props('BUTTON','Advance 100 ms').disabled,false);
  const failStop = h.defer('control_virtual_motor_workspace'); await h.startClick('Advance 100 ms');
  await h.settle(failStop, 'another lost reply', true);
  h.setCurrent(snapshot(10, {token:'2', sessionRef:'desktop-instance:2', phase:'running'}));
  const stopCalls = h.calls.length; await h.click('Stop virtual run');
  assert.deepEqual(h.calls.slice(stopCalls).map(c => c.command), ['get_virtual_motor_workspace', 'control_virtual_motor_workspace']);
  assert.equal(h.calls.at(-1).args.expectedRevision, '10', 'Stop deliberately revalidates once, never retries a stale revision');
  assert.equal(h.props('BUTTON','Start virtual run').disabled, true);
  assert.ok(!h.calls.some(c => c.command === 'enable_virtual_ai_access'), 'AI access is never enabled by mount/poll');
  assert.equal(h.props('SELECT','AI access permission').value, 'readOnly');
  await h.change('SELECT','AI access permission','virtualControl'); await h.click('Enable AI access');
  assert.equal(h.calls.at(-1).args.mode,'virtualControl');
  assert.ok(!h.text().includes('PRIVATE')); assert.ok(!h.text().includes('SECRET CONFIG'));
  await h.click('Show AI connection details'); assert.match(h.text(), /SECRET CONFIG/);
  await h.click('Copy AI client config'); assert.deepEqual(clipboard,['SECRET CONFIG']);
  const lostDisable = h.defer('disable_virtual_ai_access'); await h.startClick('Disable AI access');
  await h.settle(lostDisable,'disable reply lost',true);
  assert.match(h.text(),/AI access: unknown/); assert.ok(!h.text().includes('SECRET CONFIG'));
  assert.equal(h.props('BUTTON','Enable AI access').disabled,true,'unknown permission cannot be silently widened');
  assert.equal(h.props('BUTTON','Disable AI access').disabled,false,'revocation stays available after an uncertain result');
  await h.click('Disable AI access'); assert.ok(!h.text().includes('SECRET CONFIG'));
  assert.equal(h.calls.at(-1).command, 'disable_virtual_ai_access', 'disable does not Stop simulation');
  await h.unmount(); assert.equal(timers.size,0);
  const pinned = harness(); let child={instanceId:'desktop-instance',sessionRef:'desktop-instance:1',token:'1'};
  pinned.setCurrent(snapshot(9)); pinned.on('virtual_graphics_detached',()=>child); await pinned.mount();
  assert.match(pinned.text(),/Graphics is detached/);
  assert.equal(pinned.props('DIV','Inline virtual graphics').hidden,true);
  pinned.setCurrent(snapshot(10,{token:'2'})); await pinned.tick();
  assert.match(pinned.text(),/remains pinned to desktop-instance:1/, 'replacement shows the new run and retains the old child source');
  assert.equal(pinned.props('DIV','Inline virtual graphics').hidden,false);
  assert.equal(pinned.props('BUTTON','Detach graphics').disabled,true);
  await pinned.unmount();
  const reloaded=harness(); reloaded.setCurrent(snapshot(10,{token:'2'})); reloaded.on('virtual_graphics_detached',()=>child); await reloaded.mount();
  assert.match(reloaded.text(),/remains pinned to desktop-instance:1/, 'reload preserves old child source');
  assert.equal(reloaded.props('DIV','Inline virtual graphics').hidden,false);
  child=null; await reloaded.tick(); assert.ok(!reloaded.text().includes('remains pinned'));
  assert.equal(reloaded.props('BUTTON','Detach graphics').disabled,false);
  reloaded.on('open_virtual_graphics', args=>{child=args;}); await reloaded.click('Detach graphics');
  assert.equal(child.sessionRef,'desktop-instance:2','reopening explicitly selects the current run');
  assert.match(reloaded.text(),/Graphics is detached/);
  await reloaded.unmount();
  const stopped = harness(); stopped.setCurrent(snapshot(20,{phase:'running'})); await stopped.mount();
  const lostAction = stopped.defer('control_virtual_motor_workspace'); await stopped.startClick('Advance 100 ms');
  await stopped.settle(lostAction,'lost',true);
  stopped.setCurrent(snapshot(21,{token:'2',sessionRef:'desktop-instance:2',phase:'running'}));
  const beforeStop = stopped.calls.length; await stopped.click('Stop virtual run');
  assert.deepEqual(stopped.calls.slice(beforeStop).map(c=>c.command),['get_virtual_motor_workspace'], 'uncertain Stop never retargets a replacement run');
  await stopped.unmount();
  const stale = harness(); stale.setCurrent(snapshot(30,{phase:'running'})); await stale.mount();
  stale.setCurrent(snapshot(31,{phase:'running',virtualTimeNs:'100000000'}));
  const staleCall = stale.calls.length; await stale.click('Advance 100 ms');
  assert.equal(stale.calls.length,staleCall+1,'stale revision rejection never refreshes/retries a mutation');
  assert.equal(stale.calls.at(-1).args.expectedRevision,'30');
  await stale.tick(); assert.match(stale.text(),/100 ms virtual time/);
  assert.equal(stale.props('BUTTON','Advance 100 ms').disabled,true,'external refresh does not acknowledge the rejected command');
  await stale.click('Recover current virtual workspace');
  assert.equal(stale.props('BUTTON','Advance 100 ms').disabled,false);
  await stale.click('Enable AI access'); assert.equal(stale.calls.at(-1).args.mode,'readOnly');
  const beforeUnmount = stale.calls.length; await stale.unmount();
  assert.equal(stale.calls.length,beforeUnmount,'view cleanup never Stops the shared session or revokes bridge access');
  const failure = harness(); const unavailable = failure.defer('get_virtual_motor_workspace'); await failure.mount();
  await failure.settle(unavailable,'unexpected error containing no virtual workspace is open but not the known absence',true);
  assert.match(failure.text(),/unexpected error containing/,'only exact no-session startup is quiet');
  assert.equal(failure.props('BUTTON','Open example').disabled,true,'unknown initial owner is not permission to replace it');
  await failure.unmount();
  const preview = harness({preview:true}); await preview.mount(); assert.equal(preview.calls.length,0); await preview.unmount();
  console.log('Shared virtual UI: external snapshots/replacement, revision races, uncertainty, deliberate Stop and explicit hidden-credential AI access passed.');
})().catch(error => {console.error(error); process.exitCode=1;});
