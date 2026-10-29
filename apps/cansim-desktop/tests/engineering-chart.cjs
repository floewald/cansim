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
const render = (input = [series]) => { cursor = 0; return component.EngineeringChart({ series: input, selectedSequence: "2", onSelect: value => { selected = value; }, sourceLabel: "Historical test source" }); };
const compact = (input = [series]) => { cursor = 0; return component.EngineeringChart({series:input, selectedSequence:'2', onSelect:value=>{selected=value;}, sourceLabel:'Virtual', compactLegend:true}); };
const pageRelative = () => { cursor = 0; return component.EngineeringChart({series:[series], selectedSequence:'2', onSelect:value=>{selected=value;}, sourceLabel:'Saved', compactLegend:true, sampleTimeContext:'since first status on this page'}); };
states.length = 0;
const relativeMarker = all(pageRelative()).find(node => node.type === 'circle' && node.props['data-raw-sequence'] === '2');
assert.match(relativeMarker.props['aria-label'], /100 ms since first status on this page, raw frame 2/);
assert.match(renderToStaticMarkup(relativeMarker), /100 ms since first status on this page/);
states.length = 0;
const defaultMarker = all(compact()).find(node => node.type === 'circle' && node.props['data-raw-sequence'] === '2');
assert.match(defaultMarker.props['aria-label'], /100 ms, raw frame 2/);
assert.doesNotMatch(defaultMarker.props['aria-label'], /since first status/);
const second = {...series, id:'target', label:'Target', colour:'orange'};
const overlay = input => { cursor = 0; return component.EngineeringChart({series:input, selectedSequence:'2', onSelect:value=>{selected=value;}, sourceLabel:'Virtual', compactLegend:true, overlaySharedScale:true}); };
states.length = 0;
let overlayTree = overlay([series, second]);
const plotSvg = tree => all(tree).find(node => node.type === 'svg' && node.props.role === 'group');
assert.equal(plotSvg(overlayTree).props.viewBox, '0 0 500 173', 'compatible virtual signals share one plot');
assert.equal(all(overlayTree).filter(node => node.type === 'circle').length, 10, 'both observed series remain selectable');
assert.equal(all(overlayTree).filter(node => node.type === 'g' && node.props.transform === 'translate(0 0)').length, 2);
assert.equal(all(overlayTree).filter(node => node.props?.className === 'chart-grid').length, 9, 'the shared grid is drawn once');
all(overlayTree).find(node => node.type === 'circle' && node.props['data-raw-sequence'] === '3').props.onClick();
assert.equal(selected, '3');
assert.equal(plotSvg(overlay([series, {...second, unit:'degrees'}])).props.viewBox, '0 0 500 311', 'different units retain independent axes');
assert.equal(plotSvg(overlay([series, {...second, maximum:20}])).props.viewBox, '0 0 500 311', 'different bounds retain independent axes');
const mismatched = overlay([series, {...second, maximum:20}]);
all(mismatched).find(node => node.props?.['aria-label'] === 'Show Target').props.onChange({target:{checked:false}});
assert.equal(plotSvg(overlay([series, {...second, maximum:20}])).props.viewBox, '0 0 500 173');
all(overlay([series, {...second, maximum:20}])).find(node => node.props?.['aria-label'] === 'Show Target').props.onChange({target:{checked:true}});
assert.equal(plotSvg(overlay([series, {...second, maximum:20}])).props.viewBox, '0 0 500 311', 'restoring an incompatible series never overlays it');
states.length = 0;
assert.match(renderToStaticMarkup(overlay([series, {...second, samples:[{...samples[0], value:NaN}]}])), /Target: 1 invalid observations omitted; connectors broken/);
states.length = 0;
let visibleLegend = compact([series, second]);
const legendGroup = all(visibleLegend).find(node => node.props?.['aria-label'] === 'Chart signals');
assert.ok(legendGroup && legendGroup.type === 'fieldset', 'compact signal selectors are visible in the chart');
assert.equal(legendGroup.props.className, 'chart-side-signals', 'selectors belong in a side legend');
assert.match(renderToStaticMarkup(legendGroup), /Last loaded.*historical/);
assert.match(renderToStaticMarkup(legendGroup), /6 ticks.*50 ms.*raw #5/, 'last value retains its time and raw link');

assert.equal(all(legendGroup).filter(node => node.type === 'input' && node.props.type === 'checkbox').length, 2);
for (const signal of [series, second]) {
  const label = all(legendGroup).find(node => node.type === 'label' && all(node).some(child => child.props?.['aria-label'] === `Show ${signal.label}`));
  assert.equal(all(label).find(node => node.props?.className === 'chart-inline-signal-name').props.style.color, signal.colour);
  assert.ok(all(visibleLegend).some(node => node.type === 'path' && node.props.stroke === signal.colour), 'legend and line use the same series color');
}
const oldSamples = JSON.stringify([series, second]);
selected = null;
all(legendGroup).find(node => node.props?.['aria-label'] === 'Show Position').props.onChange({target:{checked:false}});
visibleLegend = compact([series, second]);
assert.equal(all(visibleLegend).filter(node => node.type === 'circle').length, 5, 'hiding one signal leaves the other observations visible');
assert.equal(all(visibleLegend).find(node => node.props?.['aria-label'] === 'Show Position').props.checked, false);
assert.equal(all(visibleLegend).find(node => node.props?.['aria-label'] === 'Show Target').props.checked, true);
assert.equal(selected, null, 'signal visibility is not raw-frame selection');
assert.equal(JSON.stringify([series, second]), oldSamples, 'signal visibility cannot alter source samples');
all(visibleLegend).find(node => node.props?.['aria-label'] === 'Show Position').props.onChange({target:{checked:true}});
states.length = 0;
const emptyLegend = compact([{...series, samples:[]}]);
assert.match(renderToStaticMarkup(all(emptyLegend).find(node => node.props?.['aria-label'] === 'Chart signals')), /No samples/, 'missing values remain explicit');
states.length = 0;
const invalidLegend = compact([{...series, samples:[{...samples[0], value:NaN}]}]);
assert.match(renderToStaticMarkup(all(invalidLegend).find(node => node.props?.['aria-label'] === 'Chart signals')), /Invalid latest sample.*raw #1/, 'invalid latest samples are not presented as valid values');

states.length = 0;

const compactTree = compact();
const timeDetails = all(compactTree).find(node => node.type === 'details' && node.props.className === 'chart-time-disclosure');
assert.ok(timeDetails && !timeDetails.props.open, 'occasional time controls start folded');
assert.ok(all(timeDetails).some(node => node.type === 'summary' && node.props.children === 'Time navigation'));
assert.ok(all(timeDetails).some(node => node.type === 'button' && node.props.children === 'Fit history'));
assert.ok(all(compactTree).some(node => node.type === 'button' && node.props.children === 'Follow latest'), 'follow action remains visible');
assert.ok(renderToStaticMarkup(compactTree).includes('Loaded history'), 'current view mode remains visible');
all(timeDetails).find(node => node.type === 'button' && node.props['aria-label'] === 'Zoom in').props.onClick();
assert.ok(renderToStaticMarkup(compact()).includes('View paused'), 'manual navigation reports its paused view even with the menu closed');
all(compact()).find(node => node.type === 'button' && node.props.children === 'Resume following').props.onClick();
assert.ok(renderToStaticMarkup(compact()).includes('Following samples'));
all(compact()).find(node => node.type === 'button' && node.props.children === 'Pause following').props.onClick();
all(compact()).find(node => node.type === 'button' && node.props.children === 'Fit history').props.onClick();
assert.equal(samples.length, 5, 'time navigation leaves source evidence intact');


assert.equal(all(compact()).filter(node => node.type === 'circle').length, 5, 'the visible legend preserves every observed marker');
assert.equal(all(compact()).find(node => node.type === 'svg' && node.props.role === 'group').props.viewBox, '0 0 500 173', 'compact chart keeps lane height while adapting its width');
assert.ok(!all(render()).some(node => node.props?.className === 'chart-legend-disclosure'), 'existing charts retain the default legend');
assert.match(renderToStaticMarkup(render()), /Time \(ms\)/);
assert.match(renderToStaticMarkup(render()), /Last loaded/);
const fullLegendInput = all(render()).find(node => node.type === 'input' && node.props['aria-label'] === 'Show Position');
const fullLegendLabel = all(render()).find(node => node.type === 'label' && node.props.htmlFor === fullLegendInput.props.id);
assert.ok(fullLegendLabel, 'the searchable catalog name is a clickable label for its checkbox');
assert.equal(all(fullLegendLabel).find(node => node.props?.className === 'chart-signal-name').props.style.color, series.colour);

assert.equal(all(render()).filter(node => node.type === "circle").length, 5);
all(render()).find(node => node.type === "circle" && node.props["data-raw-sequence"] === "3").props.onClick();
assert.equal(selected, "3");
let prevented = false;
all(render()).find(node => node.type === "circle" && node.props["data-raw-sequence"] === "4").props.onKeyDown({ key: "Enter", preventDefault() { prevented = true; } });
assert.equal(selected, "4"); assert.equal(prevented, true, "markers also support keyboard inspection");
all(render()).find(node => node.type === "input" && node.props.type === "checkbox").props.onChange({ target: { checked: false } });
assert.equal(all(render()).filter(node => node.type === "circle").length, 0);
assert.match(renderToStaticMarkup(render()), /Select a signal/);
assert.equal(samples.length, 5, "visibility must not mutate input observations");
// A narrow/short host pane must scroll a full stack, never turn extra signals
// into tiny lanes or discard markers to achieve a small rendered height.
states.length = 0;
const stack = Array.from({ length: 12 }, (_, index) => ({ ...series, id: `signal-${index}`, label: `Signal ${index}`, samples: samples.map(sample => ({ ...sample, rawSequence: `${index}:${sample.rawSequence}` })) }));
const original = JSON.stringify(stack);
let stacked = render(stack);
const surface = all(stacked).find(node => node.props?.className === "chart-scroll");
assert.ok(surface, "stack belongs in a scroll surface, not the unbounded page");
assert.equal(surface.props.role, "region");
assert.equal(surface.props["aria-label"], "Scrollable signal lanes");
assert.equal(surface.props.tabIndex, 0, "native PageUp/PageDown scrolling must be focusable");
const svg = all(stacked).find(node => node.type === "svg" && node.props["aria-label"] === "Signal chart with received samples");
assert.equal(svg.props.viewBox, "0 0 840 1691", "each extra lane keeps 138 units rather than shrinking into fixed height");
assert.equal(all(stacked).filter(node => node.type === "circle").length, 60);
const last = all(stacked).filter(node => node.type === "input" && node.props.type === "checkbox").at(-1);
last.props.onChange({ target: { checked: false } }); stacked = render(stack);
assert.equal(all(stacked).filter(node => node.type === "circle").length, 55);
all(stacked).filter(node => node.type === "input" && node.props.type === "checkbox").at(-1).props.onChange({ target: { checked: true } }); stacked = render(stack);
const finalMarker = all(stacked).find(node => node.props?.["data-raw-sequence"] === "11:5");
finalMarker.props.onClick(); assert.equal(selected, "11:5", "a final-lane marker retains its original raw link");
assert.equal(JSON.stringify(stack), original);
assert.equal(all(stacked).find(node => node.type === "aside").props.tabIndex, 0, "the bounded legend is keyboard scrollable too");
// A large signal catalog must not turn searching into implicit display hiding.
states.length = 0;
const thirty = Array.from({ length: 30 }, (_, index) => ({ ...series, id: `s${index}`, label: `Signal ${index}`, group: index < 15 ? "Node A" : "Node B" }));
let many = render(thirty);
assert.equal(all(many).filter(n => n.type === "circle").length, 150);
assert.equal(all(many).find(n => n.type === "svg" && n.props.role === "group").props.viewBox, "0 0 840 4175");
const search = all(many).find(n => n.props["aria-label"] === "Find signals");
assert.ok(search, "left signal catalog needs search");
search.props.onChange({ target: { value: "Signal 29" } }); many = render(thirty);
assert.equal(all(many).filter(n => n.type === "input" && n.props.type === "checkbox").length, 1);
assert.equal(all(many).filter(n => n.type === "circle").length, 150, "list search must not discard plotted observations");
for (const label of ["Zoom in", "Zoom out"]) {
  const button = all(many).find(n => n.type === "button" && n.props["aria-label"] === label);
  assert.ok(button); assert.ok(all(button).some(n => n.type === "svg"), "zoom action uses a magnifier icon");
}
assert.ok(all(many).some(n => n.type === "summary" && n.props["aria-label"] === "Chart help"));
all(many).find(n => n.type === "button" && n.props["aria-expanded"] === true).props.onClick();
many = render(thirty);
assert.equal(all(many).filter(n => n.type === "input" && n.props.type === "checkbox").length, 0, "collapsed group hides catalog entries only");
assert.equal(all(many).filter(n => n.type === "circle").length, 150);
search.props.onChange({ target: { value: "" } }); many = render(thirty);
assert.equal(all(many).filter(n => n.type === "input" && n.props.type === "checkbox").length, 15, "clear search restores uncollapsed groups only");
console.log("Engineering chart passed: independent lanes, unchanged markers, gap/time-reset breaks, interpolation and raw cursor selection.");
