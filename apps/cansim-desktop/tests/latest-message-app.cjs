// Actual App hooks with deferred application responses: test source ownership,
// not a second simulation or hardware connection.
const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const source = fs.readFileSync(path.join(__dirname, "../src/main.tsx"), "utf8");
const code = ts.transpileModule(source.slice(source.indexOf("export function App()"), source.indexOf("createRoot(document")), { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.React } }).outputText;
const slots = []; let cursor = 0, pendingEffects = [];
const calls = [];
const hooks = {
  useState(initial) { const i = cursor++; if (!(i in slots)) slots[i] = initial; return [slots[i], value => { slots[i] = typeof value === "function" ? value(slots[i]) : value; }]; },
  useRef(initial) { const i = cursor++; return slots[i] ??= { current: initial }; },
  useMemo(callback) { return callback(); },
  useEffect(callback, deps) { const i = cursor++; if (!slots[i] || deps.some((value, index) => value !== slots[i].deps[index])) {
    const previous = slots[i]; slots[i] = { deps }; pendingEffects.push(() => { previous?.cleanup?.(); slots[i].cleanup = callback(); });
  } },
};
const LatestMessages = () => null, EngineeringChart = () => null;
const result = {};
vm.runInNewContext(code, { exports: result, React, ...hooks, browserPreview: false,
  invoke(command, args) { return new Promise((resolve, reject) => calls.push({ command, args, resolve, reject })); },
  WorkbenchShell: () => null, HardwareWorkspace: () => null, CanHardwareSetup: () => null, VirtualMotorWorkspace: () => null,
  PhysicalMotorBench: () => null, LiveEsp32Gateway: () => null, LiveH2Gateway: () => null,
  FiniteRecordingControls: () => null,
  LatestMessages, EngineeringChart, signalKey: () => "", milliseconds: () => 0, time: () => "", payload: () => "", decodeText: () => "",
});
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
function render() { cursor = 0; pendingEffects = []; const tree = result.App(); pendingEffects.forEach(effect => effect()); return tree; }
const flush = async () => { for (let i = 0; i < 8; i++) await Promise.resolve(); };
const page = sequences => ({ rows: sequences.map(sequence => ({ sequence, atNanos: "0", identifier: "0x101", payload: [], hasPayload: true, definitionDecode: { kind: "noMatchingMessage" }, fixturePositionTicks: null })), hasMore: true, definitionRevision: "test", signalCatalog: [] });
const report = (sessionId, count) => ({ sessionId, tracePage: page(["3", "7", "11", "15"]), latestMessages: { rows: [{ latestSequence: "43", observedCount: count,
  identifier: "0x101", identifierFormat: "Standard", form: "FdData", observedAtNanos: "1000000", hasPayload: true, payload: [1, 2] }], totalObservations: count }, finalState: { positionTicks: 100 } });
const table = tree => all(tree).find(node => node.type === LatestMessages);
const button = (tree, label) => all(tree).find(node => node.type === "button" && node.props.children === label);
(async () => {
  let initial = render(); assert.equal(calls.length, 1);
  initial.props.onWorkspaceChange("analysis"); initial = render();
  const source = all(initial.props.toolbar).find(node => node.props["aria-label"] === "Analysis source");
  assert.equal(source.props.value, "virtual-recordings");
  source.props.onChange({ target: { value: "motor" } });
  calls[0].resolve(report("1", "11")); await flush(); let tree = render();
  assert.ok(all(tree).some(n => n.props["aria-label"] === "Virtual workbench panes"), "normal App must compose real report panes, not the isolated mock entry");
  assert.ok(all(tree).some(n => n.props["aria-label"] === "Virtual example summary"));
  const inspector = t => all(t).find(n => n.props["aria-label"] === "Selected frame");
  assert.equal(inspector(tree).props["data-selected-sequence"], "3");
  assert.equal(table(tree).props.snapshot.totalObservations, "11");
  assert.equal(table(tree).props.loadedSequences.size, 4, "partial trace does not change the full snapshot");
  table(tree).props.onSelect("43"); tree = render();
  assert.equal(table(tree).props.selectedSequence, "43"); assert.equal(calls.length, 1, "selection does not load a page");
  assert.equal(inspector(tree).props["data-selected-sequence"], "43");
  assert.ok(all(inspector(tree)).some(n => n.type === "p" && String(n.props.children).includes("not loaded")), "latest-only selection must not substitute a loaded frame");
  button(tree, "Load next virtual trace page").props.onClick();
  button(tree, "Load next virtual trace page").props.onClick();
  assert.equal(calls.length, 2, "duplicate clicks cannot consume two cursors");
  calls[1].resolve(page(["19", "23"])); await flush(); tree = render();
  assert.equal(table(tree).props.loadedSequences.size, 6); assert.equal(table(tree).props.snapshot.totalObservations, "11");
  button(tree, "Load next virtual trace page").props.onClick(); const oldPage = calls.at(-1);
  button(tree, "Run forward / stop / reverse").props.onClick(); render(); tree = render();
  assert.equal(table(tree), undefined, "source change clears the old snapshot while starting");
  calls.at(-1).resolve(report("2", "13")); await flush(); tree = render();
  oldPage.resolve(page(["OLD"])); await flush(); tree = render();
  assert.equal(table(tree).props.snapshot.totalObservations, "13");
  assert.equal(table(tree).props.loadedSequences.has("OLD"), false, "late old pages cannot contaminate the new source");
  button(tree, "Load next virtual trace page").props.onClick(); const oldFailure = calls.at(-1);
  button(tree, "Run forward").props.onClick(); render(); calls.at(-1).resolve(report("3", "11")); await flush();
  oldFailure.reject(new Error("OLD FAILURE")); await flush(); tree = render();
  assert.equal(table(tree).props.snapshot.totalObservations, "11");
  assert.ok(!all(tree).some(node => node.type === "p" && String(node.props.children).includes("OLD FAILURE")));
  assert.ok(calls.every(call => ["run_motor_preset", "load_next_trace_page"].includes(call.command)));
  console.log("Latest-message App passed: full counts, passive selection, isolated sources and late-page/failure guards.");
})().catch(error => { console.error(error); process.exitCode = 1; });
