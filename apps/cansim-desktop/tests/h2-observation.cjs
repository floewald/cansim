// Focused presentation regression using the existing TypeScript/React tooling.
// Run the actual H2 component with controlled hooks and a fake desktop invoke;
// no serial port, timers, hardware commands, or native window are opened.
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
const chartModel = load("chartModel.ts");
const viewport = load("chartViewport.ts");
const physicalModel = load("physicalChartModel.ts");
const gestures = load("chartGestures.ts");
const chart = load("EngineeringChart.tsx", name => name === "./chartModel" ? chartModel : name === "./chartViewport" ? viewport : name === "./chartGestures" ? gestures : require(name));
const { PhysicalMotorChart } = load("PhysicalMotorChart.tsx", name => name === "./physicalChartModel" ? physicalModel
  : name === "./EngineeringChart" ? chart : require(name));

const source = fs.readFileSync(path.join(__dirname, "../src/main.tsx"), "utf8");
const start = source.indexOf("function h2StateLabel(");
const end = source.indexOf("function App()");
assert.ok(start >= 0 && end > start, "the fixed H2 presentation slice exists");
const compiled = ts.transpileModule(source.slice(start, end), {
  compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2022 },
}).outputText;

const report = {
  sourceLabel: "Fake H2 presentation test — not hardware",
  adapter: "1", channel: "0", audit: [], historyExhausted: false,
  controlState: { kind: "armed", expiresAtUs: "99" },
  facts: [{ appendSequence: "1", kind: "Gateway capabilities", detail: "capability", frame: null }],
  samples: [{ rawSequence: "2", segment: "0", deviceTimeUs: "20", actualPositionTicks: 10, targetPositionTicks: 725 }],
  diagnostic: {
    currentStatus: { rawHistorySequence: "2", actualPositionTicks: 10, targetPositionTicks: 725 },
    capability: { nominalBitrate: 500000, supportsClassicCan: true, supportsCanFd: false },
    ecuEffect: "No controller terminal evidence", detail: "No controller terminal result", concerns: [],
  },
};

// Hook order mirrors this one fixed component. Setters update the next render;
// effect callbacks and interval wake-ups are advanced explicitly by the test.
const values = ["/dev/test", "1", "0", "725", report, null, true, false, null];
let cursor = 0;
let effects = [];
let poll;
let failNext = false;
let nextReport = report;
const calls = [];
const context = {
  React,
  PhysicalMotorChart,
  useState: () => {
    const index = cursor++;
    return [values[index], value => { values[index] = value; }];
  },
  useEffect: callback => effects.push(callback),
  window: {
    setInterval: callback => { poll = callback; return 1; },
    clearInterval: () => {},
  },
  payload: () => "",
  invoke: command => {
    calls.push(command);
    return failNext ? Promise.reject(new Error("USB interrupted")) : Promise.resolve(nextReport);
  },
};
const LiveH2Gateway = vm.runInNewContext(compiled + "\nLiveH2Gateway", context);
const render = () => {
  cursor = 0;
  effects = [];
  const tree = LiveH2Gateway();
  assert.equal(cursor, values.length, "update this focused harness if H2 hooks change");
  return tree;
};
const all = tree => {
  if (!tree || typeof tree !== "object") return [];
  return [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
};
const button = (tree, label) => {
  const found = all(tree).find(node => node.type === "button" && node.props.children === label);
  assert.ok(found, `button ${label} exists`);
  return found;
};
const target = tree => all(tree).find(node => node.type === "input" && node.props.value === "725");
const flush = async () => { for (let n = 0; n < 6; n++) await Promise.resolve(); };

(async () => {
  // Reproduce the operator's "connected, no capability/status" screen. A
  // successful poll is not CAN evidence; unrelated CAN traffic is not a motor.
  const waiting = { ...report, controlState: { kind: "disarmed" }, facts: [], samples: [],
    diagnostic: { ...report.diagnostic, capability: null, currentStatus: null } };
  values[4] = waiting;
  let tree = render();
  effects.forEach(effect => effect());
  assert.equal(button(tree, "Serial open").props.disabled, true);
  assert.equal(button(tree, "Enable control").props.disabled, true);
  assert.match(renderToStaticMarkup(tree), /No CAN frames retained/);
  assert.match(renderToStaticMarkup(tree), /Unavailable — waiting for report/);
  nextReport = { ...waiting, facts: report.facts, diagnostic: { ...waiting.diagnostic, capability: report.diagnostic.capability } };
  poll(); await flush(); tree = render();
  assert.equal(button(tree, "Enable control").props.disabled, false);
  assert.match(renderToStaticMarkup(tree), /does not stop the motor/);
  assert.match(renderToStaticMarkup(tree), /No CAN frames retained/, "capability is not a CAN frame");

  const rawFrame = { identifier: "0x333", identifierFormat: "Standard", form: "ClassicData", payload: [42], hasPayload: true };
  const observation = { appendSequence: "2", deviceTimeUs: "20", kind: "CAN observation", detail: "raw", frame: rawFrame };
  nextReport = { ...nextReport, facts: [...report.facts, observation] };
  poll(); await flush(); tree = render();
  let html = renderToStaticMarkup(tree);
  assert.match(html, /aria-label="Retained CAN frame count">1<\/output>/);
  assert.match(html, /Last retained frame #2/);
  assert.match(html, /Unavailable — no status retained/, "unrelated CAN cannot invent motor status");
  assert.doesNotMatch(html, /Retained target versus actual position/);

  // These are application presentation reports, not a second motor decoder.
  // The Rust boundary owns validation of actual motor status payloads.
  const statusObservation = { ...observation, frame: { ...rawFrame, identifier: "0x101" } };
  nextReport = { ...report, facts: [...report.facts, statusObservation] };
  poll(); await flush(); tree = render();
  assert.match(renderToStaticMarkup(tree), /Observed fixture position, 10 ticks/);
  const later = { ...report.samples[0], rawSequence: "3", deviceTimeUs: "40", actualPositionTicks: 30 };
  nextReport = { ...nextReport, samples: [...report.samples, later],
    facts: [...nextReport.facts, { ...statusObservation, appendSequence: "3", deviceTimeUs: "40" }],
    diagnostic: { ...report.diagnostic, currentStatus: { ...report.diagnostic.currentStatus, rawHistorySequence: "3", actualPositionTicks: 30 } } };
  poll(); await flush(); tree = render(); html = renderToStaticMarkup(tree);
  assert.match(html, /30 \/ 725 ticks/);
  assert.match(html, /raw frame 3, Device time 40 µs/);
  assert.match(html, /aria-label="Retained CAN frame count">2<\/output>/);
  assert.ok(calls.every(command => command === "poll_live_h2_gateway"), "tracking does not Arm or send targets");

  // Exercise the callback boundary through the actual H2 evidence component;
  // shared chart tests separately exercise pointer/keyboard marker events.
  const evidence = all(tree).find(node => node.type.name === "H2Evidence");
  const physicalChart = all(evidence.type(evidence.props)).find(node => node.type === PhysicalMotorChart);
  physicalChart.props.onSelect("2");
  tree = render();
  let rawRow = all(tree).find(node => node.props?.["data-raw-row"] === "2");
  assert.equal(rawRow.props.className, "selected-row", "marker selects its raw row");
  rawRow = all(tree).find(node => node.props?.["data-raw-row"] === "3");
  let prevented = false;
  rawRow.props.onKeyDown({ key: "Enter", preventDefault() { prevented = true; } });
  assert.equal(prevented, true);
  assert.equal(values[8], "3", "raw keyboard selection selects the shared chart cursor");
  assert.match(renderToStaticMarkup(render()), /data-raw-sequence="3"[^>]*r="5"/);
  assert.ok(calls.every(command => command === "poll_live_h2_gateway"), "selection cannot dispatch physical actions");

  nextReport = { ...nextReport, facts: [...nextReport.facts,
    { ...observation, appendSequence: "4", kind: "Controller terminal result", frame: null },
    { ...observation, appendSequence: "5", kind: "Host data loss", frame: null }] };
  poll(); await flush(); tree = render(); html = renderToStaticMarkup(tree);
  assert.match(html, /aria-label="Retained CAN frame count">2<\/output>/, "controller/loss evidence is not a received frame");
  assert.match(html, /Last retained frame #3/, "a later non-frame cannot replace last received frame");
  values[4] = { ...nextReport, historyExhausted: true };
  html = renderToStaticMarkup(render());
  assert.match(html, /Receive intake refused later facts/);
  nextReport = report; values[4] = report;
  tree = render();
  assert.equal(button(tree, "Apply target").props.disabled, false);
  assert.equal(target(tree).props.disabled, false);

  failNext = true;
  poll();
  await flush();
  tree = render();
  assert.equal(button(tree, "Apply target").props.disabled, true, "fault blocks applying retained authority");
  assert.equal(target(tree).props.disabled, true, "fault blocks editing target");
  assert.equal(button(tree, "Disable control").props.disabled, false, "fault preserves disabling control");
  const historical = renderToStaticMarkup(tree);
  assert.match(historical, /Historical only/);
  assert.match(historical, /fresh session/);
  assert.match(historical, /retained frames are historical evidence/);
  assert.match(historical, /Retained target versus actual position/, "history remains visible");

  // An empty successful poll returns exactly the unchanged retained report.
  // It conveys no recovered observation continuity or new capability evidence.
  failNext = false;
  poll();
  await flush();
  tree = render();
  assert.equal(button(tree, "Apply target").props.disabled, true, "empty successful poll cannot clear interruption");
  assert.equal(target(tree).props.disabled, true);
  assert.match(renderToStaticMarkup(tree), /Historical only/);

  button(tree, "Disable control").props.onClick();
  await flush();
  assert.equal(calls.at(-1), "disarm_live_h2_gateway", "Disarm remains dispatchable");
  tree = render();
  assert.equal(button(tree, "Apply target").props.disabled, true, "successful control response cannot clear interruption");

  values[4] = { ...report, controlState: { kind: "disarmed" } };
  tree = render();
  assert.equal(button(tree, "Enable control").props.disabled, true, "fault blocks enabling control");
  assert.equal(button(tree, "Disconnect").props.disabled, false);
  button(tree, "Disconnect").props.onClick();
  await flush();
  tree = render();

  failNext = true;
  button(tree, "Connect guarded H2").props.onClick();
  await flush();
  assert.equal(values[7], true, "failed fresh connection cannot clear interruption");
  tree = render();
  failNext = false;
  button(tree, "Connect guarded H2").props.onClick();
  await flush();
  tree = render();
  assert.equal(values[7], false, "successful deliberate fresh connection clears interruption");
  assert.equal(values[8], null, "new connection cannot retain the old raw cursor");
  assert.equal(button(tree, "Apply target").props.disabled, false);
  assert.equal(target(tree).props.disabled, false);
  assert.match(renderToStaticMarkup(tree), /Latest retained observation in an uninterrupted segment/);
  // The rename is presentation-only: the existing protocol/backend command
  // remains Arm, and simply rendering the label must not invoke it.
  values[4] = { ...report, controlState: { kind: "disarmed" } };
  tree = render();
  const beforeEnable = calls.length;
  assert.equal(button(tree, "Enable control").props.disabled, false);
  assert.equal(calls.length, beforeEnable);
  button(tree, "Enable control").props.onClick();
  await flush();
  assert.equal(calls.at(-1), "arm_live_h2_gateway");
  for (const [controlState, expected] of [
    [{ kind: "disarmed" }, /Control disabled/],
    [{ kind: "armPending", requestId: "1" }, /Enabling control/],
    [{ kind: "armed", expiresAtUs: "99" }, /Control enabled until 99/],
    [{ kind: "disarmPending", requestId: "2" }, /Disabling control/],
    [{ kind: "commandSettled" }, /disable control required/],
  ]) {
    values[4] = { ...report, controlState };
    assert.match(renderToStaticMarkup(render()), expected);
  }
  console.log("H2 observation regression passed: receive evidence, poll-updated chart, fault guards, empty-poll latch, Disarm, historical evidence, deliberate fresh-session recovery.");
})().catch(error => { console.error(error); process.exitCode = 1; });
