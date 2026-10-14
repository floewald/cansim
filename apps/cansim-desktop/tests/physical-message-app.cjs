// Real receive-only hooks with deferred synthetic reports; no native or serial I/O.
const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const source = fs.readFileSync(path.join(__dirname, "../src/main.tsx"), "utf8");
const code = ts.transpileModule(source.slice(source.indexOf("function LiveEsp32Gateway()"), source.indexOf("function h2StateLabel(")), {
  compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2022 },
}).outputText;
const slots = []; let cursor = 0, pendingEffects = [], poll;
const calls = [];
const hooks = {
  useState(initial) { const i = cursor++; if (!(i in slots)) slots[i] = initial; return [slots[i], value => { slots[i] = typeof value === "function" ? value(slots[i]) : value; }]; },
  useRef(initial) { const i = cursor++; return slots[i] ??= { current: initial }; },
  useEffect(callback, deps) { const i = cursor++; if (!slots[i] || deps.some((value, index) => value !== slots[i].deps[index])) {
    const previous = slots[i]; slots[i] = { deps }; pendingEffects.push(() => { previous?.cleanup?.(); slots[i].cleanup = callback(); });
  } },
};
const PhysicalMotorChart = () => null, PhysicalLatestMessages = () => null;
const component = vm.runInNewContext(code + "\nLiveEsp32Gateway", {
  React, PhysicalMotorChart, PhysicalLatestMessages, payload: () => "", ...hooks,
  window: { setInterval: callback => { poll = callback; return 1; }, clearInterval() {} },
  invoke: command => new Promise((resolve, reject) => calls.push({ command, resolve, reject })),
});
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const render = () => { cursor = 0; pendingEffects = []; const tree = component(); pendingEffects.forEach(effect => effect()); return tree; };
const button = (tree, label) => all(tree).find(node => node.type === "button" && node.props.children === label);
const table = tree => all(tree).find(node => node.type === PhysicalLatestMessages);
const flush = async () => { for (let n = 0; n < 8; n++) await Promise.resolve(); };
const sample = { rawSequence: "1", segment: "0", deviceTimeUs: "1000000", actualPositionTicks: 10, targetPositionTicks: 500 };
const fact = { appendSequence: "1", deviceTimeUs: "1000000", kind: "CAN observation", detail: "raw", frame: null };
const report = feedId => ({ sourceLabel: "Fake H1 test — not hardware", adapter: "1", channel: "0", historyExhausted: false, facts: [fact], samples: [sample], latestMessages: { feedId, retainedObservations: "300", rows: [] } });
async function disconnect() { button(render(), "Disconnect").props.onClick(); calls.at(-1).resolve(); await flush(); render(); }
async function connect(feedId) { button(render(), "Connect receive-only").props.onClick(); calls.at(-1).resolve(report(feedId)); await flush(); return render(); }
(async () => {
  let tree = render();
  all(tree).find(node => node.type === "input").props.onChange({ target: { value: "/dev/fake" } }); tree = render();
  const connectButton = button(tree, "Connect receive-only"); connectButton.props.onClick(); connectButton.props.onClick();
  assert.equal(calls.length, 1, "duplicate connect cannot open twice");
  calls[0].resolve(report("7")); await flush(); tree = render();
  assert.equal(table(tree).props.snapshot.retainedObservations, "300");
  assert.equal(table(tree).props.loadedSequences.size, 1, "snapshot count is independent of trace-page size");
  const beforeSelection = calls.length;
  table(tree).props.onSelect("300"); tree = render();
  assert.equal(table(tree).props.selectedSequence, "300"); assert.equal(calls.length, beforeSelection);
  poll(); const oldSuccess = calls.at(-1);
  await disconnect(); tree = await connect("8");
  assert.equal(table(tree).props.selectedSequence, null);
  oldSuccess.resolve(report("OLD")); await flush(); tree = render();
  assert.equal(table(tree).props.snapshot.feedId, "8");
  poll(); const oldFailure = calls.at(-1);
  await disconnect(); await connect("9");
  oldFailure.reject(new Error("OLD FAILURE")); await flush(); tree = render();
  assert.equal(table(tree).props.snapshot.feedId, "9");
  assert.ok(!all(tree).some(node => node.type === "p" && String(node.props.children).includes("OLD FAILURE")));
  poll(); calls.at(-1).reject(new Error("USB interrupted")); await flush(); tree = render();
  assert.equal(table(tree).props.interrupted, true);
  assert.ok(button(tree, "Disconnect"), "poll failure cannot hide the owned-port release action");
  assert.ok(calls.every(call => ["start_live_h1_gateway_receive", "poll_live_h1_gateway_receive", "stop_live_h1_gateway_receive"].includes(call.command)));
  console.log("Physical monitor App passed: independent counts, passive selection, duplicate-open and stale-poll guards, explicit release after failure.");
})().catch(error => { console.error(error); process.exitCode = 1; });
