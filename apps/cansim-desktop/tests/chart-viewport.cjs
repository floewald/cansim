// Sample-driven viewport tests: no timers, serial port or recording mutations.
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
const viewport = load("chartViewport.ts");
const model = load("chartModel.ts");
const point = (timeMs, rawSequence, segment = "a") => ({ timeMs, rawSequence, segment, value: 5 });
const signal = { id: "p", label: "Position", unit: "ticks", colour: "blue", minimum: 0, maximum: 10,
  interpolation: "step", samples: [point(0, "1"), point(5000, "2"), point(10000, "3"), point(15000, "4")] };
const follow = viewport.initialChartViewport(true);
assert.equal(follow.mode, "follow");
assert.equal(follow.windowMs, 10000);
const range = state => JSON.stringify(viewport.chartWindow(state, 15000));
assert.equal(range(follow), '{"startMs":5000,"endMs":15000}');
assert.equal(JSON.stringify(viewport.chartWindow(follow, 100)), '{"startMs":0,"endMs":10000}', "startup keeps a fixed width");
const paused = viewport.pauseChart(follow, 15000);
assert.equal(JSON.stringify(viewport.chartWindow(paused, 25000)), range(follow), "new samples cannot shift a paused range");
assert.equal(JSON.stringify(viewport.chartWindow({ ...paused, mode: "follow" }, 25000)), '{"startMs":15000,"endMs":25000}');
assert.equal(JSON.stringify(viewport.chartWindow({ ...follow, mode: "fit" }, 25000)), '{"startMs":0,"endMs":25000}');
assert.equal(viewport.chartEndMs([{ ...signal, samples: [point(NaN, "bad"), point(-1, "negative"), point(Infinity, "infinite")] }]), 1);
assert.equal(viewport.chartEndMs([signal]), 15000);
const before = JSON.stringify(signal);
const lane = model.buildLane(signal, 400, undefined, { startMs: 5000, endMs: 10000 });
assert.deepEqual(Array.from(lane.points, p => p.rawSequence), ["2", "3"]);
assert.equal(lane.points[0].x, 56); assert.equal(lane.points[1].x, 386);
assert.equal(model.buildLane(signal, 400, undefined, { startMs: 5, endMs: 5 }).points.length, 0);
assert.equal(JSON.stringify(signal), before, "viewport filtering never truncates retained input");
for (const interpolation of ["step", "linear"]) {
  const crossing = model.buildLane({ ...signal, interpolation, samples: [point(0, "before"), point(15000, "after")] },
    400, undefined, { startMs: 5000, endMs: 10000 });
  assert.equal(crossing.points.length, 0, "clipped display boundaries cannot become received markers");
  assert.equal(crossing.paths.length, 1, "offscreen connector context is retained for clipping");
  assert.match(crossing.paths[0], interpolation === "step" ? /H.*V/ : /L/);
}
const gap = model.buildLane({ ...signal, samples: [point(0, "1"), point(15000, "2", "b")] }, 400, undefined, { startMs: 5000, endMs: 10000 });
assert.equal(gap.points.length, 0);
assert.ok(gap.paths.every(p => !/H|L/.test(p)), "viewport cannot bridge a continuity gap");

const slots = []; let cursor = 0; let selected;
const chart = load("EngineeringChart.tsx", name => name === "./chartModel" ? model : name === "./chartViewport" ? viewport
  : name === "react" ? { ...React, useId: () => "test-clip", useState(initial) {
    const index = cursor++;
    if (!(index in slots)) slots[index] = typeof initial === "function" ? initial() : initial;
    return [slots[index], value => { slots[index] = typeof value === "function" ? value(slots[index]) : value; }];
  } } : require(name));
let currentSeries = [signal];
const render = () => { cursor = 0; return chart.EngineeringChart({ series: currentSeries, defaultFollowing: true,
  sourceLabel: "Retained test observations", selectedSequence: "1", onSelect: id => { selected = id; } }); };
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const button = (tree, text) => all(tree).find(n => n.type === "button" && n.props.children === text);
const markers = tree => all(tree).filter(n => n.type === "circle");
let tree = render();
assert.equal(markers(tree).length, 3);
assert.equal(all(tree).filter(n => n.props?.className === "chart-cursor").length, 0, "offscreen selection cannot draw a cursor outside the plot");
assert.match(renderToStaticMarkup(tree), /clip-path/);
button(tree, "Pause following").props.onClick();
currentSeries = [{ ...signal, samples: [...signal.samples, point(25000, "5")] }];
tree = render();
assert.deepEqual(markers(tree).map(n => n.props["data-raw-sequence"]), ["2", "3", "4"], "paused view stays frozen while retained input grows");
assert.equal(all(tree).find(n => n.type === "select").props.disabled, true);
button(tree, "Resume following").props.onClick(); tree = render();
assert.deepEqual(markers(tree).map(n => n.props["data-raw-sequence"]), ["4", "5"]);
markers(tree)[1].props.onClick(); assert.equal(selected, "5");
button(tree, "Fit history").props.onClick(); tree = render();
assert.equal(markers(tree).length, 5, "fit restores all retained evidence");
all(tree).find(n => n.type === "select").props.onChange({ target: { value: "5000" } });
button(render(), "Follow latest").props.onClick(); tree = render();
assert.deepEqual(markers(tree).map(n => n.props["data-raw-sequence"]), ["5"]);
assert.equal(currentSeries[0].samples.length, 5);
assert.match(renderToStaticMarkup(tree), /does not stop reception or recording/);
console.log("Chart viewport passed: sample-time following, frozen pause/resume, fit, visible evidence and no source mutation.");
