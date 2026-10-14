// Advance actual H1 component hooks/polling with fake application reports.
// No native window, serial I/O or hardware action is involved.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const load = (file, requireFn = require) => {
  const result = {};
  const code = ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src", file), "utf8"), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX },
  }).outputText;
  vm.runInNewContext(code, { exports: result, require: requireFn }); return result;
};
const model = load("chartModel.ts");
const viewport = load("chartViewport.ts");
const physicalModel = load("physicalChartModel.ts");
const gestures = load("chartGestures.ts");
const chart = load("EngineeringChart.tsx", name => name === "./chartModel" ? model : name === "./chartViewport" ? viewport : name === "./chartGestures" ? gestures : require(name));
const { PhysicalMotorChart } = load("PhysicalMotorChart.tsx", name => name === "./physicalChartModel" ? physicalModel
  : name === "./EngineeringChart" ? chart : require(name));
const { PhysicalLatestMessages } = load("PhysicalLatestMessages.tsx");
const source = fs.readFileSync(path.join(__dirname, "../src/main.tsx"), "utf8");
const code = ts.transpileModule(source.slice(source.indexOf("function LiveEsp32Gateway()"), source.indexOf("function h2StateLabel(")), {
  compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2022 },
}).outputText;
const values = ["/dev/fake", "1", "0", null, null, false, null, false, false];
const refs = []; let refCursor = 0;
let cursor = 0; let effects = []; let poll; let fail = false;
const calls = [];
let report = { sourceLabel: "Fake H1 polling test — not hardware", adapter: "1", channel: "0", historyExhausted: false, facts: [], samples: [], latestMessages: { feedId: "1", sourceLabel: "Fake H1 test", retainedFacts: "0", retainedObservations: "0", excludedObservations: "0", evictedFacts: "0", rows: [] } };
const component = vm.runInNewContext(code + "\nLiveEsp32Gateway", {
  React, PhysicalMotorChart, PhysicalLatestMessages, payload: () => "",
  useRef: initial => refs[refCursor++] ??= { current: initial },
  useState: () => { const index = cursor++; return [values[index], value => { values[index] = value; }]; },
  useEffect: callback => effects.push(callback),
  window: { setInterval: callback => { poll = callback; return 1; }, clearInterval() {} },
  invoke: command => { calls.push(command); return fail ? Promise.reject(new Error("USB interrupted")) : Promise.resolve(report); },
});
const render = () => { cursor = 0; refCursor = 0; effects = []; const tree = component(); assert.equal(cursor, values.length); return tree; };
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const flush = async () => { for (let n = 0; n < 6; n++) await Promise.resolve(); };
(async () => {
  let tree = render();
  all(tree).find(node => node.type === "button" && node.props.children === "Connect receive-only").props.onClick();
  await flush(); tree = render(); effects.forEach(effect => effect());
  assert.doesNotMatch(renderToStaticMarkup(tree), /data-raw-sequence=/, "serial open cannot invent position samples");
  const sample = { rawSequence: "1", segment: "0", deviceTimeUs: "1000000", actualPositionTicks: 10, targetPositionTicks: 500 };
  const fact = { appendSequence: "1", deviceTimeUs: "1000000", kind: "CAN observation", detail: "raw", frame: null };
  report = { ...report, samples: [sample], facts: [fact] };
  poll(); await flush(); tree = render();
  let html = renderToStaticMarkup(tree);
  assert.match(html, /Observed fixture position, 10 ticks/);
  const later = { ...sample, rawSequence: "2", deviceTimeUs: "1100000" };
  report = { ...report, samples: [sample, later], facts: [fact, { ...fact, appendSequence: "2", deviceTimeUs: "1100000" }] };
  poll(); await flush(); tree = render(); html = renderToStaticMarkup(tree);
  assert.equal((html.match(/data-raw-sequence=/g) || []).length, 4, "actual/target include both unchanged received observations");
  assert.match(html, /Device time 1100000 µs/);
  all(tree).find(node => node.type === PhysicalMotorChart).props.onSelect("2");
  assert.equal(all(render()).find(node => node.props?.["data-raw-row"] === "2").props.className, "selected-row");
  all(render()).find(node => node.props?.["data-raw-row"] === "1").props.onClick();
  assert.match(renderToStaticMarkup(render()), /data-raw-sequence="1"[^>]*r="5"/);
  fail = true; poll(); await flush(); tree = render(); html = renderToStaticMarkup(tree);
  assert.match(html, /USB interrupted/);
  assert.match(html, /historical evidence/);
  assert.equal((html.match(/data-raw-sequence=/g) || []).length, 4, "interruption retains evidence");
  assert.ok(calls.every(command => ["start_live_h1_gateway_receive", "poll_live_h1_gateway_receive"].includes(command)), "poll/selection never transmit");
  console.log("H1 observation regression passed: empty connection, poll-driven shared chart, unchanged markers, raw selection and historical interruption.");
})().catch(error => { console.error(error); process.exitCode = 1; });
