const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const host = require("./react-host.cjs").install();
const {createRoot} = require("react-dom/client");
const fixture = require("./fixtures/guarded-v2-native.json");
const timers = new Set(), calls = [], warnings = [], exportsObject = {};
const realError = console.error;
console.error = (...args) => warnings.push(args.join(" "));
window.setInterval = f => {timers.add(f); return f;}; window.clearInterval = f => timers.delete(f);
let snapshot = fixture;
function pane(label) { return () => React.createElement("section", {"aria-label":label}, label); }
vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname,"../src/GuardedV2Monitor.tsx"),"utf8"), {
  compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},
}).outputText, {exports:exportsObject, window, require(name) {
  if (name === "./desktopBridge") return {browserPreview:false, async invoke(command) {
    calls.push(command); return command === "list_guarded_v2_monitors" ? [snapshot] : snapshot;
  }};
  if (name === "./GuardedV2Chart") return {GuardedV2Chart:pane("received-chart")};
  if (name === "./GuardedSavedRecording") return {GuardedSavedRecording:pane("saved-inspector")};
  if (name === "./CanHardwareSetup") return {ConfiguredCanConnection:pane("configured"),SerialEndpointPicker:pane("endpoint-picker")};
  if (name === "./WorkspacePanel") return {WorkspacePanel:pane("workspace-panel")};
  return require(name);
}});
// Native event wrappers are intentionally not simulated. Invoke the actual
// React-installed handler; all updates/reconciliation still use real React.
function button(text) {
  const node = host.all().find(n => n.tagName === "BUTTON" && n.textContent === text);
  assert.ok(node, `missing button ${text}`);
  return node[Object.keys(node).find(k => k.startsWith("__reactProps"))];
}
(async () => {
  const root = createRoot(host.root);
  await React.act(async () => root.render(React.createElement(exportsObject.GuardedV2Monitor)));
  await React.act(async () => button("Refresh owned attempts").onClick());
  const byLabel = label => host.all().find(n => n.attributes["aria-label"] === label);
  const initialChart = byLabel("received-chart"), initialReader = byLabel("saved-inspector");
  const beforeLayout = calls.length;
  for (const value of ["left", "right", "left"]) {
    const select = byLabel("Control panel position");
    await React.act(async () => select[Object.keys(select).find(k => k.startsWith("__reactProps"))].onChange({target:{value}}));
    assert.equal(byLabel("received-chart"),initialChart,"layout preserves actual chart DOM identity");
    assert.equal(byLabel("saved-inspector"),initialReader,"layout preserves saved inspector DOM identity");
  }
  await React.act(async () => button("Restore measurement layout").onClick());
  for (const label of ["Recordings", "Diagnostics", "Charts and controls"]) await React.act(async () => button(label).onClick());
  assert.equal(byLabel("received-chart"),initialChart);
  assert.equal(byLabel("saved-inspector"),initialReader);
  assert.equal(calls.length,beforeLayout,"layout/Restore/view switching cannot invoke native operations");
  for (let i = 0; i < 300; i++) {
    snapshot = {...fixture, totalRecords:String(i + 8), recording:i % 2 ? null : fixture.recording};
    await React.act(async () => {for (const f of [...timers]) await f();});
  }
  const count = label => host.all().filter(n => n.attributes["aria-label"] === label).length;
  assert.equal(count("saved-inspector"), 1, "polling must replace one inspector, not accumulate DOM");
  assert.equal(count("received-chart"), 1);
  assert.equal(warnings.filter(w => /same key/.test(w)).length, 0, "sibling pane keys must be unique");
  snapshot = {...fixture, attemptId:"replacement"};
  await React.act(async () => button("Refresh owned attempts").onClick());
  assert.equal(count("saved-inspector"), 1, "attempt replacement removes the old pane");
  assert.equal(count("received-chart"), 1);
  assert.ok(calls.every(c => ["get_guarded_v2_monitor", "list_guarded_v2_monitors"].includes(c)));
  await React.act(async () => root.unmount());
  assert.equal(host.root.children.length, 0);
  console.error = realError;
  console.log("Real React reconciliation: 300 passive snapshots, unique panes, replacement and unmount passed.");
})().catch(e => { console.error = realError; console.error(e); process.exitCode = 1; });
