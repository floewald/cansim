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
  vm.runInNewContext(compiled, { exports: result, require: requireFn }); return result;
};
const model = load("chartModel.ts");
const viewport = load("chartViewport.ts");
const gestures = load("chartGestures.ts");
const samples = [
  { timeMs: 0, value: 0, rawSequence: "1", segment: "a" },
  { timeMs: 100, value: 0, rawSequence: "2", segment: "a" },
  { timeMs: 200, value: 10, rawSequence: "3", segment: "a" },
  { timeMs: 300, value: 5, rawSequence: "4", segment: "b" },
  { timeMs: 50, value: 6, rawSequence: "5", segment: "b" },
];
const series = { id: "position", label: "Position", unit: "ticks", colour: "blue", minimum: 0, maximum: 10, interpolation: "step", samples };
const lane = model.buildLane(series, 400);
assert.equal(lane.points.length, 5, "unchanged observations must still have markers");
assert.equal(lane.paths.length, 3, "known segment break and backwards time both split connectors");
assert.match(lane.paths[0], /H.*V/);
assert.equal(lane.points[1].rawSequence, "2");
assert.ok(lane.points[2].y < lane.points[0].y, "larger values are higher on their independent axis");
assert.match(model.buildLane({ ...series, interpolation: "linear" }, 400).paths[0], /L/);
const invalid = model.buildLane({ ...series, samples: [samples[0], { ...samples[1], value: NaN }, samples[2]] }, 400);
assert.equal(invalid.rejected, 1); assert.equal(invalid.paths.length, 2);
assert.equal(model.buildLane({ ...series, maximum: 0 }, 400).points.length, 0);
assert.equal(model.buildLane({ ...series, samples: [] }, 400).points.length, 0);
assert.equal(model.buildLane({ ...series, samples: [{ ...samples[0], value: 99 }] }, 400).points[0].outOfRange, true);
assert.equal(model.buildLane(series, 400, 800).points[2].x, model.buildLane({ ...series, maximum: 100 }, 400, 800).points[2].x,
  "independent value scales retain the same time-axis mapping");
const states = []; let cursor = 0; let selected;
const component = load("EngineeringChart.tsx", name => name === "./chartModel" ? model : name === "./chartViewport" ? viewport : name === "./chartGestures" ? gestures : name === "react"
  ? { ...React, useEffect() {}, useRef(initial) { const index = cursor++; return states[index] ??= { current: initial }; }, useId: () => "chart-test", useState: initial => {
    const index = cursor++;
    if (!(index in states)) states[index] = typeof initial === "function" ? initial() : initial;
    return [states[index], value => { states[index] = typeof value === "function" ? value(states[index]) : value; }];
  } } : require(name));
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const render = () => { cursor = 0; return component.EngineeringChart({ series: [series], selectedSequence: "2", onSelect: value => { selected = value; }, sourceLabel: "Historical test source" }); };
assert.match(renderToStaticMarkup(render()), /Time \(ms\)/);
assert.match(renderToStaticMarkup(render()), /Last loaded/);
assert.equal(all(render()).filter(node => node.type === "circle").length, 5);
all(render()).find(node => node.type === "circle" && node.props["data-raw-sequence"] === "3").props.onClick();
assert.equal(selected, "3");
let prevented = false;
all(render()).find(node => node.type === "circle" && node.props["data-raw-sequence"] === "4").props.onKeyDown({ key: "Enter", preventDefault() { prevented = true; } });
assert.equal(selected, "4"); assert.equal(prevented, true, "markers also support keyboard inspection");
all(render()).find(node => node.type === "input").props.onChange({ target: { checked: false } });
assert.equal(all(render()).filter(node => node.type === "circle").length, 0);
assert.match(renderToStaticMarkup(render()), /Select a signal/);
assert.equal(samples.length, 5, "visibility must not mutate input observations");
console.log("Engineering chart passed: independent lanes, unchanged markers, gap/time-reset breaks, interpolation and raw cursor selection.");
