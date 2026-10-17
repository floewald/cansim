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
const gestures = load("chartGestures.ts");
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
// Manual inspection must freeze only coordinates, not intake or raw evidence.
const pan = viewport.panChart(follow, 15000, -0.25);
assert.equal(JSON.stringify(viewport.chartWindow(pan, 25000)), '{"startMs":2500,"endMs":12500}');
assert.equal(pan.mode, "paused");
assert.equal(JSON.stringify(viewport.chartWindow(viewport.panChart(pan, 15000, -100), 15000)), '{"startMs":0,"endMs":10000}');
assert.equal(JSON.stringify(viewport.chartWindow(viewport.panChart(pan, 15000, 100), 15000)), range(follow));
const zoom = viewport.zoomChart(follow, 15000, 0.5);
assert.equal(JSON.stringify(viewport.chartWindow(zoom, 25000)), '{"startMs":7500,"endMs":12500}');
assert.equal(JSON.stringify(viewport.chartWindow(viewport.zoomChart(zoom, 15000, 2), 15000)), range(follow));
assert.equal(JSON.stringify(viewport.chartWindow(viewport.zoomChart(follow, 15000, 100), 15000)), '{"startMs":0,"endMs":15000}');
assert.equal(JSON.stringify(viewport.chartWindow(viewport.zoomChart(follow, 15000, 0.5, 0.2), 15000)), '{"startMs":6000,"endMs":11000}', "pointer time 7000 ms stays at 20 percent");
for (const anchor of [0, 0.25, 0.75, 1]) {
  const zoomed = viewport.chartWindow(viewport.zoomChart(follow, 15000, 0.5, anchor), 15000);
  assert.equal(zoomed.startMs + (zoomed.endMs - zoomed.startMs) * anchor, 5000 + 10000 * anchor);
}
for (const anchor of [-0.1, 1.1, NaN, Infinity]) assert.equal(viewport.zoomChart(follow, 15000, 0.5, anchor), follow);
let tiny = follow;
for (let i = 0; i < 40; i++) tiny = viewport.zoomChart(tiny, 15000, 0.5);
assert.equal(viewport.chartWindow(tiny, 15000).endMs - viewport.chartWindow(tiny, 15000).startMs, 1);
for (const invalid of [0, -1, NaN, Infinity]) assert.equal(viewport.zoomChart(follow, 15000, invalid), follow);
assert.equal(viewport.panChart(follow, 15000, NaN), follow);
assert.equal(viewport.panChart(follow, 15000, Infinity), follow);
assert.equal(JSON.stringify(viewport.chartWindow(viewport.zoomChart(viewport.initialChartViewport(false), 1, 2), 1)), '{"startMs":0,"endMs":2}');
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
  : name === "./chartGestures" ? gestures : name === "react" ? { ...React, useEffect() {}, useRef(initial) { const index = cursor++; return slots[index] ??= { current: initial }; }, useId: () => "test-clip", useState(initial) {
    const index = cursor++;
    if (!(index in slots)) slots[index] = typeof initial === "function" ? initial() : initial;
    return [slots[index], value => { slots[index] = typeof value === "function" ? value(slots[index]) : value; }];
  } } : require(name));
let currentSeries = [signal];
const render = (defaultFollowing = true) => { cursor = 0; return chart.EngineeringChart({ series: currentSeries, defaultFollowing,
  sourceLabel: "Retained test observations", selectedSequence: "1", onSelect: id => { selected = id; } }); };
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const button = (tree, text) => all(tree).find(n => n.type === "button" && (n.props.children === text || n.props["aria-label"] === text));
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
button(tree, "Reset time").props.onClick(); tree = render();
button(tree, "Earlier").props.onClick(); tree = render();
assert.equal(slots[1].mode, "paused");
const frozen = JSON.stringify(viewport.chartWindow(slots[1], 25000));
currentSeries = [{ ...signal, samples: [...currentSeries[0].samples, point(35000, "6")] }];
tree = render();
assert.equal(JSON.stringify(viewport.chartWindow(slots[1], 35000)), frozen);
const plot = () => all(render()).find(n => n.type === "svg" && n.props.role === "group");
let navigationPrevented = false;
const keyboard = (key, extra = {}) => {
  const target = {};
  plot().props.onKeyDown({ key, target, currentTarget: target, preventDefault() { navigationPrevented = true; }, ...extra });
};
keyboard("+");
assert.equal(navigationPrevented, true);
const keyboardZoom = JSON.stringify(slots[1]);
button(render(), "Zoom out").props.onClick();
button(render(), "Zoom in").props.onClick();
assert.equal(JSON.stringify(slots[1]), keyboardZoom, "buttons and keyboard share transforms");
navigationPrevented = false;
const unchanged = JSON.stringify(slots[1]);
keyboard("ArrowRight", { target: {} });
keyboard("+", { ctrlKey: true });
keyboard("Escape");
assert.equal(navigationPrevented, false, "marker/input and modified keys are not intercepted");
assert.equal(JSON.stringify(slots[1]), unchanged);
keyboard("ArrowRight"); assert.notEqual(JSON.stringify(slots[1]), unchanged);
keyboard("ArrowLeft"); assert.equal(JSON.stringify(slots[1]), unchanged);
keyboard("Home"); assert.equal(slots[1].mode, "fit");
button(render(), "Reset time").props.onClick(); tree = render();
assert.equal(slots[1].mode, "follow"); assert.equal(slots[1].windowMs, 10000);
assert.equal(markers(tree).at(-1).props["data-raw-sequence"], "6");
assert.equal(plot().props.tabIndex, 0);
assert.match(renderToStaticMarkup(tree), /Arrow keys/);
assert.equal(currentSeries[0].samples.length, 6);
slots.length = 0; tree = render(false);
assert.equal(slots[1].mode, "fit", "completed virtual history starts fitted");
button(tree, "Zoom in").props.onClick(); tree = render(false);
const view = viewport.chartWindow(slots[1], 35000);
assert.ok(markers(tree).every(n => {
  const sample = currentSeries[0].samples.find(p => p.rawSequence === n.props["data-raw-sequence"]);
  return sample.timeMs >= view.startMs && sample.timeMs <= view.endMs;
}), "navigation never creates synthetic markers");
all(tree).find(n => n.type === "input" && n.props.type === "checkbox").props.onChange({ target: { checked: false } });
button(render(false), "Reset time").props.onClick(); tree = render(false);
assert.equal(slots[1].mode, "fit");
assert.equal(markers(tree).length, 0, "Reset time does not change signal visibility or raw selection");
console.log("Chart viewport passed: sample-time following, frozen pause/resume, fit, visible evidence and no source mutation.");
