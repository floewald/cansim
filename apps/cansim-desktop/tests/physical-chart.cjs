// Presentation only: application-owned samples, no CAN decoder or serial I/O.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const load = (file, requireFn = require) => {
  const result = {};
  const compiled = ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src", file), "utf8"), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX },
  }).outputText;
  vm.runInNewContext(compiled, { exports: result, require: requireFn });
  return result;
};
const model = load("physicalChartModel.ts");
const chartModel = load("chartModel.ts");
const viewport = load("chartViewport.ts");
const gestures = load("chartGestures.ts");
const chart = load("EngineeringChart.tsx", name => name === "./chartModel" ? chartModel : name === "./chartViewport" ? viewport : name === "./chartGestures" ? gestures : require(name));
const physical = load("PhysicalMotorChart.tsx", name => name === "./physicalChartModel" ? model
  : name === "./EngineeringChart" ? chart : require(name));
const sample = (rawSequence, deviceTimeUs, segment = "0", actualPositionTicks = 10) => ({
  rawSequence, deviceTimeUs, segment, actualPositionTicks, targetPositionTicks: 725,
});
// Large absolute clocks cannot be rounded before subtraction: adjacent
// microseconds above Number.MAX_SAFE_INTEGER must remain distinct.
const origin = 9007199254740993n;
const input = [sample("1", String(origin)), sample("2", String(origin + 1n)),
  sample("3", String(origin + 100001n), "0", 30), sample("4", "20", "1"),
  sample("5", "30", "0"), sample("6", "2", "0")];
const before = JSON.stringify(input);
const groups = model.physicalChartGroups(input);
assert.equal(groups.length, 4, "segment changes, reused labels and backwards time cannot be stitched");
assert.deepEqual(Array.from(groups[0].series[0].samples, point => point.timeMs), [0, 0.001, 100.001]);
assert.equal(groups[0].series[0].samples.length, 3, "unchanged observations still have markers");
assert.equal(groups[0].series[0].samples[1].value, 10);
assert.equal(groups[1].series[0].samples[0].timeMs, 0, "reset clocks get a new local origin");
assert.equal(groups[0].series[1].interpolation, "step");
assert.equal(groups[0].series[0].samples[1].evidenceLabel, `Device time ${origin + 1n} µs`);
assert.equal(JSON.stringify(input), before, "presentation cannot mutate raw observations");
const invalid = model.physicalChartGroups([sample("1", "10"), sample("2", "bad"), sample("3", "20")]);
const lane = chartModel.buildLane(invalid[0].series[0], 400);
assert.equal(lane.rejected, 1, "invalid time is not converted to zero");
assert.equal(lane.paths.length, 2, "invalid time breaks interpolation");
assert.equal(model.physicalChartGroups([]).length, 0);
const render = (samples, extras = {}) => renderToStaticMarkup(React.createElement(physical.PhysicalMotorChart, {
  samples, sourceLabel: "Real source label · adapter 1 / channel 0", selectedSequence: "2", onSelect() {}, ...extras,
}));
let html = render(input);
assert.match(html, /Segment-relative device time \(ms\)/);
assert.match(html, /Retained observations/);
assert.doesNotMatch(html, /Last loaded · historical/);
assert.match(html, new RegExp(`Device time ${origin + 1n} µs`));
assert.equal((html.match(/data-raw-sequence="2"/g) || []).length, 2, "actual and target share a raw fact");
assert.match(render([], {}), /No motor status observations retained/);
assert.doesNotMatch(render([], {}), /<circle/);
assert.match(render(input, { interrupted: true }), /historical evidence/);
assert.match(render(input, { exhausted: true }), /later facts were refused/);
console.log("Physical chart passed: exact clock subtraction, continuity groups, unchanged markers, invalid time, original evidence and honest retained-source labels.");
