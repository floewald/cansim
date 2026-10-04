// Exercise real presentation code with the existing TS/React dependencies.
// No native windows, serial ports or wall-clock effects are opened here.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");

let cursor = 0;
const states = [];
const calls = [];
const reactHooks = {
  ...React,
  useState(initial) {
    const index = cursor++;
    if (!(index in states)) states[index] = typeof initial === "function" ? initial() : initial;
    return [states[index], value => { states[index] = typeof value === "function" ? value(states[index]) : value; }];
  },
  useEffect() {},
  useMemo: callback => callback(),
  useRef: initial => ({ current: initial }),
};

const load = file => {
  const source = fs.readFileSync(path.join(__dirname, "../src", file), "utf8");
  const compiled = ts.transpileModule(source, {
    compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const exports = {};
  vm.runInNewContext(compiled, {
    exports,
    require(name) {
      if (name === "react") return reactHooks;
      if (name === "react-dom/client") return { createRoot: () => ({ render() {} }) };
      if (name === "@tauri-apps/api/core") return { invoke: command => { calls.push(command); return Promise.resolve({}); } };
      if (name === "./WorkbenchShell") return shell;
      if (name.endsWith(".css")) return {};
      return require(name);
    },
    document: { getElementById: () => ({}) },
  }, { filename: file });
  return exports;
};

const shell = load("WorkbenchShell.tsx");
const app = load("main.tsx");
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const renderApp = () => { cursor = 0; return app.App(); };
const renderShell = tree => tree.type(tree.props);
const workspaceButton = (tree, label) => all(renderShell(tree)).find(node => node.type === "button" && node.props.children === label);
const physicalSection = tree => all(tree).find(node => node.props?.["data-workspace"] === "operate");

let tree = renderApp();
const settingsToggle = tree => all(renderShell(tree)).find(node => node.type === "button" && node.props["aria-controls"] === "wb-settings");
assert.equal(settingsToggle(tree).props["aria-expanded"], false, "settings must not occupy the workspace at startup");
assert.equal(all(renderShell(tree)).find(node => node.props?.id === "wb-settings").props.hidden, true);
assert.equal(all(renderShell(tree)).filter(node => node.props?.className === "wb-utility-rail").length, 0,
  "closing Settings must leave no permanent rail");
assert.ok(all(all(renderShell(tree)).find(node => node.props?.className === "wb-workspaces"))
  .some(node => node.type === "button" && node.props["aria-controls"] === "wb-settings"),
  "Settings is reached from the top navigation");
settingsToggle(tree).props.onClick();
tree = renderApp();
assert.equal(settingsToggle(tree).props["aria-expanded"], true);
assert.equal(all(renderShell(tree)).find(node => node.props?.id === "wb-settings").props.hidden, false);
assert.equal(all(renderShell(tree)).find(node => node.type === "main").props.hidden, true,
  "Settings is a separate view, not a side panel beside the document");
assert.equal(all(renderShell(tree)).find(node => node.props?.["aria-label"] === "Workspace toolbar").props.hidden, true);
assert.equal(calls.length, 0, "opening settings cannot issue a hardware command");
all(renderShell(tree)).find(node => node.type === "button" && node.props.children === "Back to workspace").props.onClick();
tree = renderApp();
assert.equal(settingsToggle(tree).props["aria-expanded"], false);
assert.equal(all(renderShell(tree)).find(node => node.type === "main").props.hidden, false);
let html = renderToStaticMarkup(renderShell(tree));
assert.match(html, /aria-label="Workspaces"/);
assert.ok(html.indexOf('aria-label="Workspaces"') < html.indexOf('aria-label="Workspace toolbar"'));
assert.equal(workspaceButton(tree, "Analysis").props["aria-pressed"], true);
assert.equal(physicalSection(tree).props.hidden, true);
assert.equal(all(physicalSection(tree)).filter(node => typeof node.type === "function").length, 0,
  "default virtual workspace must not mount the physical tools");
assert.equal(calls.length, 0);

workspaceButton(tree, "Operate").props.onClick();
tree = renderApp();
const tools = all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type);
assert.equal(tools.length, 3, "existing fake, H1 and H2 tools remain reachable");
assert.equal(physicalSection(tree).props.hidden, false);

for (const label of ["Hardware", "Bench", "Analysis"]) {
  workspaceButton(tree, label).props.onClick();
  tree = renderApp();
  assert.equal(physicalSection(tree).props.hidden, true);
  const retained = all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type);
  assert.deepEqual(retained, tools, "navigation retains physical component identity instead of triggering effect cleanup");
  assert.equal(calls.length, 0, "workspace navigation has no desktop command side effects");
}

for (const theme of ["light", "dark", "system"]) {
  const select = all(renderShell(tree)).find(node => node.type === "select" && node.props["aria-label"] === "Appearance");
  select.props.onChange({ target: { value: theme } });
  tree = renderApp();
  assert.equal(renderShell(tree).props["data-theme"], theme);
  assert.deepEqual(all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type), tools);
  assert.equal(calls.length, 0);
}
for (let n = 0; n < 2; n++) {
  settingsToggle(tree).props.onClick();
  tree = renderApp();
  assert.deepEqual(all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type), tools,
    "opening/closing settings must not remount physical tools");
  assert.equal(calls.length, 0);
}
settingsToggle(tree).props.onClick();
tree = renderApp();
assert.equal(settingsToggle(tree).props["aria-expanded"], true);
workspaceButton(tree, "Operate").props.onClick();
tree = renderApp();
assert.equal(settingsToggle(tree).props["aria-expanded"], false, "choosing a workspace leaves Settings");
assert.equal(physicalSection(tree).props.hidden, false);
assert.deepEqual(all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type), tools);
assert.equal(calls.length, 0);
workspaceButton(tree, "Analysis").props.onClick();
tree = renderApp();

let controls = all(renderShell(tree));
const appearance = controls.find(node => node.type === "select" && node.props["aria-label"] === "Appearance");
appearance.props.onChange({ target: { value: "invalid-theme" } });
tree = renderApp();
assert.equal(renderShell(tree).props["data-theme"], "system", "unrecognised appearance cannot enter state");
controls = all(renderShell(tree));
const source = controls.find(node => node.type === "select" && node.props["aria-label"] === "Analysis source");
source.props.onChange({ target: { value: "recording" } });
tree = renderApp();
workspaceButton(tree, "Hardware").props.onClick();
tree = renderApp();
workspaceButton(tree, "Analysis").props.onClick();
tree = renderApp();
assert.equal(all(renderShell(tree)).find(node => node.type === "select" && node.props["aria-label"] === "Analysis source").props.value,
  "recording", "workspace navigation preserves the chosen historical source");
settingsToggle(tree).props.onClick();
tree = renderApp();
settingsToggle(tree).props.onClick();
tree = renderApp();
assert.equal(all(renderShell(tree)).find(node => node.type === "select" && node.props["aria-label"] === "Analysis source").props.value,
  "recording", "Settings must return to the same analysis source");
assert.equal(calls.length, 0);

// Configuration headings must not masquerade as working editors. Render just
// the shell's own markup; do not execute the legacy data-dependent components.
const placeholder = shell.WorkspacePlaceholder({ workspace: "hardware" });
const placeholderHtml = renderToStaticMarkup(placeholder);
assert.match(placeholderHtml, /not implemented/i);
assert.equal(all(placeholder).filter(node => node.type === "button" || node.type === "input").length, 0);

const css = fs.readFileSync(path.join(__dirname, "../src/workbench-shell.css"), "utf8");
const legacyCss = fs.readFileSync(path.join(__dirname, "../src/styles.css"), "utf8");
assert.ok(!legacyCss.includes("var(--wb-accent)"), "brand green must not leak into tool content/controls");
const accentRules = css.split("}").filter(rule => rule.includes("var(--wb-accent)"));
assert.equal(accentRules.length, 2, "only brand and top workspace selection use green");
assert.ok(accentRules.every(rule => /\.wb-brand|\.wb-workspaces button/.test(rule)));
assert.match(css, /color-scheme:\s*light/);
assert.match(css, /color-scheme:\s*dark/);
for (const token of ["--wb-chrome", "--wb-toolbar", "--wb-surface", "--wb-control", "--wb-accent"]) assert.ok(css.includes(token));
assert.match(css, /\[hidden\]/, "layout rules must not override hidden workspace semantics");

// Check the specified token pairs, not an overall accessibility score. This
// detects palette regressions; it cannot prove native rendering or every state.
const tokens = Object.fromEntries([...css.matchAll(/(--wb-[\w-]+): light-dark\((#[\da-f]{6}), (#[\da-f]{6})\)/g)]
  .map(match => [match[1], [match[2], match[3]]]));
for (const name of ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface", "--wb-heading", "--wb-control", "--wb-control-hover", "--wb-control-active", "--wb-selection"]) {
  for (const hex of tokens[name]) assert.ok(hex.slice(1,3) === hex.slice(3,5) && hex.slice(3,5) === hex.slice(5,7),
    `${name} must be neutral, not green tinted`);
}
assert.match(legacyCss, /button:not\(:disabled\):hover\s*\{[^}]*var\(--wb-control-hover\)/);
assert.match(legacyCss, /button:not\(:disabled\):active\s*\{[^}]*var\(--wb-control-active\)/);
assert.notDeepEqual(tokens["--wb-control"], tokens["--wb-control-hover"]);
assert.notDeepEqual(tokens["--wb-control"], tokens["--wb-control-active"]);
const luminance = hex => {
  const channels = [1, 3, 5].map(index => parseInt(hex.slice(index, index + 2), 16) / 255)
    .map(value => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
};
const contrast = (a, b) => (Math.max(luminance(a), luminance(b)) + 0.05) / (Math.min(luminance(a), luminance(b)) + 0.05);
// The earlier dark palette passed text contrast but inverted the requested
// control/workspace hierarchy. Ordering catches that specific near miss;
// it is not a substitute for judging a populated screen in the native app.
for (const theme of [0, 1]) {
  const surfaces = ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface"];
  for (let index = 1; index < surfaces.length; index++) {
    assert.ok(luminance(tokens[surfaces[index]][theme]) > luminance(tokens[surfaces[index - 1]][theme]),
      `workspace surfaces must get lighter away from the header in theme ${theme}`);
  }
}
for (const theme of [0, 1]) {
  for (const surface of ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface", "--wb-control", "--wb-control-hover", "--wb-control-active", "--wb-selection", "--wb-heading"]) {
    for (const text of ["--wb-text", "--wb-muted"]) assert.ok(contrast(tokens[surface][theme], tokens[text][theme]) >= 4.5,
      `${text} must remain readable on ${surface} in theme ${theme}`);
  }
  for (const surface of ["--wb-chrome", "--wb-toolbar"]) assert.ok(contrast(tokens[surface][theme], tokens["--wb-accent"][theme]) >= 4.5);
  for (const text of ["--wb-warning", "--wb-error"]) assert.ok(contrast(tokens["--wb-surface"][theme], tokens[text][theme]) >= 4.5);
}
console.log("Workbench shell passed: navigation/toolbar, theme controls, opt-in physical mounting, retained tool identity, and no command side effects.");
