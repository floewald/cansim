const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const root = path.join(__dirname, "../src");
const css = fs.readFileSync(path.join(root, "layout-preview.css"), "utf8");
assert.match(css, /\.layout-preview\[data-theme="dark"\]\s*\{[^}]*--wb-background: #000000/);
assert.match(css, /\.lp-activity\s*\{[^}]*background: var\(--lp-sidebar\)/);
const previewBrand = css.match(/--lp-brand:\s*(#[\da-f]{6})/)[1];
assert.ok(previewBrand.slice(1,3) === previewBrand.slice(3,5) && previewBrand.slice(3,5) === previewBrand.slice(5,7), "proposal brand must not retain the abandoned sage accent");
const entry = fs.readFileSync(path.join(root, "layout-preview.tsx"), "utf8");
assert.ok(entry.includes("WorkbenchLayoutPreview"));
assert.ok(!/desktopBridge|main\.tsx|@tauri/.test(entry));
assert.ok(!fs.readFileSync(path.join(root, "main.tsx"), "utf8").includes("WorkbenchLayoutPreview"), "proposal must not replace the current app");
const states = []; let cursor = 0;
const react = { ...React, useState(initial) {
  const i = cursor++;
  if (!(i in states)) states[i] = typeof initial === "function" ? initial() : initial;
  return [states[i], value => { states[i] = typeof value === "function" ? value(states[i]) : value; }];
} };
const load = file => {
  const result = {};
  const source = fs.readFileSync(path.join(root, file), "utf8");
  assert.ok(!/desktopBridge|@tauri|fetch\(|WebSocket|serial/i.test(source), "preview must not import/open an external source");
  vm.runInNewContext(ts.transpileModule(source, { compilerOptions: {
    module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX,
  } }).outputText, { exports: result, require(name) {
    if (name === "react") return react;
    if (name === "./layoutPreviewData") return data;
    if (name === "./EngineeringChart") return { EngineeringChart: () => null };
    return require(name);
  } });
  return result;
};
const data = load("layoutPreviewData.ts");
const component = load("WorkbenchLayoutPreview.tsx");
const original = JSON.stringify(data.previewFrames);
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const render = () => { cursor = 0; return component.WorkbenchLayoutPreview(); };
let tree = render();
assert.match(renderToStaticMarkup(tree), /OFFLINE DESIGN PREVIEW/);
assert.equal(all(tree).filter(n => n.type === "tr" && n.props["data-message-id"]).length, 2, "latest monitor is per identity, not all 25 samples");
for (const name of ["Arm", "Apply target", "Disarm", "Start measurement", "Start recording"]) {
  const button = all(tree).find(n => n.type === "button" && n.props["aria-label"] === name);
  assert.equal(button?.props.disabled, true, `${name} unavailable offline`);
}
const chart = all(tree).find(n => n.props.sourceLabel === "Example CAN 1 · synthetic snapshot");
assert.ok(chart); assert.equal(chart.props.series.length, 2);
chart.props.onSelect("7"); tree = render();
assert.equal(all(tree).find(n => n.props["data-testid"] === "inspector-sequence").props.children, "#7");
const filter = all(tree).find(n => n.props["aria-label"] === "Filter latest messages");
filter.props.onChange({ target: { value: "does-not-exist" } });
assert.match(renderToStaticMarkup(render()), /No messages match/);
filter.props.onChange({ target: { value: "0x102" } });
tree = render(); assert.equal(all(tree).filter(n => n.type === "tr" && n.props["data-message-id"]).length, 1);
all(tree).find(n => n.props["aria-label"] === "Inspect MotorHeartbeat").props.onClick();
assert.match(renderToStaticMarkup(render()), /Heartbeat counter/);
all(render()).find(n => n.props["aria-label"] === "Show motor example").props.onChange({ target: { checked: false } });
assert.equal(all(render()).find(n => n.props.title === "Motor example")?.props.hidden, true);
const header = all(render()).find(n => n.type === "header" && n.props.className === "lp-titlebar");
assert.equal(all(header).some(n => n.props["aria-label"] === "Appearance"), false, "Appearance belongs in Settings, not the title bar");
all(render()).find(n => n.props.className === "lp-settings").props.onClick();
const settings = all(render()).find(n => n.props["aria-label"] === "Preview settings");
assert.equal(settings?.props.hidden, false);
all(settings).find(n => n.props["aria-label"] === "Appearance").props.onChange({ target: { value: "dark" } });
assert.equal(render().props["data-theme"], "dark");
const selectedBeforeReturn = all(render()).find(n => n.props["data-testid"] === "inspector-sequence").props.children;
all(render()).find(n => n.props["aria-label"] === "Back to workbench").props.onClick();
assert.equal(all(render()).find(n => n.props.className === "lp-workspace").props.hidden, false);
assert.equal(all(render()).find(n => n.props["data-testid"] === "inspector-sequence").props.children, selectedBeforeReturn);
assert.equal(all(render()).find(n => n.props.title === "Motor example")?.props.hidden, true, "Settings must not reset pane visibility");
all(render()).find(n => n.props["aria-label"] === "Pane order").props.onChange({ target: { value: "messages" } });
assert.equal(all(render()).find(n => n.props.className === "lp-main-column").props["data-layout"], "messages");
assert.equal(JSON.stringify(data.previewFrames), original, "view changes cannot rewrite observations");
assert.equal(data.previewFrames.filter(frame => frame.id === "0x101").length, 25);
assert.deepEqual([...data.previewFrames.at(-2).payload], [169, 1, 119, 1, 3, 24, 100, 0]);
console.log("Layout preview passed: isolated entry, disabled physical actions, bounded rows, shared cursor, filter and local views.");
