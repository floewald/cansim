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
  useId: () => "shell-chart",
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
      if (name === "@tauri-apps/api/core") return { isTauri: () => true, invoke: command => { calls.push(command); return Promise.resolve({}); } };
      if (name === "./desktopBridge") return bridge;
      if (name === "./chartModel") return chartModel;
      if (name === "./chartViewport") return chartViewport;
      if (name === "./chartGestures") return chartGestures;
      if (name === "./EngineeringChart") return chart;
      if (name === "./physicalChartModel") return physicalModel;
      if (name === "./PhysicalMotorChart") return physicalChart;
      if (name === "./WorkbenchShell") return shell;
      if (name === "./HardwareWorkspace") return hardware;
      if (name === "./CanHardwareSetup") return {CanHardwareSetup: () => React.createElement("section", {"aria-label":"CAN hardware setup"})};
      if (name === "./GuardedV2Monitor") return { GuardedV2Monitor: () => null };
      if (name === "./LatestMessages") return latest;
      if (name === "./PhysicalLatestMessages") return { PhysicalLatestMessages: () => null };
      if (name === "./RecordingStorageSettings") return recordingSettings;
      if (name === "./FiniteRecordingControls") return finiteRecordings;
      if (name === "./WorkspacePanel") return workspacePanel;
      if (name === "./VirtualWorkspaceRecordings") return virtualRecordings;
      if (name === "./dockLayout") return dockLayout;
      if (name === "./VirtualGraphics") return virtualGraphics;
      if (name === "./DetachedVirtualGraphics") return detachedGraphics;
      if (name === "./VirtualMotorWorkspace") return virtualWorkspace;
      if (name.endsWith(".css")) return {};
      return require(name);
    },
    document: { getElementById: () => ({}) },
    window: {location: {search: ""}}, URLSearchParams,
  }, { filename: file });
  return exports;
};

const bridge = load("desktopBridge.ts");
const recordingSettings = load("RecordingStorageSettings.tsx");
const shell = load("WorkbenchShell.tsx");
const chartModel = load("chartModel.ts");
const chartViewport = load("chartViewport.ts");
const chartGestures = load("chartGestures.ts");
const chart = load("EngineeringChart.tsx");
const physicalModel = load("physicalChartModel.ts");
const physicalChart = load("PhysicalMotorChart.tsx");
const hardware = load("HardwareWorkspace.tsx");
const latest = load("LatestMessages.tsx");
const finiteRecordings = load("FiniteRecordingControls.tsx");
const workspacePanel = load("WorkspacePanel.tsx");
const virtualRecordings = load("VirtualWorkspaceRecordings.tsx");
const dockLayout = load("dockLayout.ts");
const virtualGraphics = load("VirtualGraphics.tsx");
const detachedGraphics = load("DetachedVirtualGraphics.tsx");
const virtualWorkspace = load("VirtualMotorWorkspace.tsx");
const app = load("main.tsx");
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const renderApp = () => { cursor = 0; return app.App(); };
const renderShell = tree => tree.type(tree.props);
const workspaceButton = (tree, label) => all(renderShell(tree)).find(node => node.type === "button" && node.props["aria-label"] === label);
const physicalSection = tree => all(tree).find(node => node.props?.["data-workspace"] === "operate");

let tree = renderApp();
const settingsToggle = tree => all(renderShell(tree)).find(node => node.type === "button" && node.props["aria-controls"] === "wb-settings");
assert.equal(settingsToggle(tree).props["aria-expanded"], false, "settings must not occupy the workspace at startup");
assert.equal(all(renderShell(tree)).find(node => node.props?.id === "wb-settings").props.hidden, true);
assert.equal(all(renderShell(tree)).filter(node => node.props?.className === "wb-utility-rail").length, 0,
  "closing Settings must leave no permanent rail");
assert.ok(all(all(renderShell(tree)).find(node => node.props?.className === "wb-activity-bar"))
  .some(node => node.type === "button" && node.props["aria-controls"] === "wb-settings"),
  "Settings is reached from the activity bar");
const activities = all(renderShell(tree)).find(node => node.props?.className === "wb-activity-bar");
assert.equal(all(activities).filter(node => node.type === "button").at(-1).props["aria-controls"], "wb-settings",
  "Settings follows the workspace activities and is bottom-aligned");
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
assert.match(html, /aria-label="Application menu"/);
assert.match(html, /<summary>View<\/summary>/);
assert.equal(workspaceButton(tree, "Analysis").props["aria-pressed"], true);
assert.equal(physicalSection(tree).props.hidden, true);
assert.equal(all(physicalSection(tree)).filter(node => typeof node.type === "function").length, 0,
  "default virtual workspace must not mount the physical tools");
assert.equal(calls.length, 0);

workspaceButton(tree, "Operate").props.onClick();
tree = renderApp();
const tools = all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type);
assert.equal(tools.length, 4, "guarded-v2 monitor and existing fake/H1/H2 tools remain reachable");
assert.equal(physicalSection(tree).props.hidden, false);

const paneControl = (tree, label) => all(renderShell(tree)).find(node => node.type === "input" && node.props["aria-label"] === label);
assert.equal(paneControl(tree, "Signal charts").props.checked, true);
assert.equal(paneControl(tree, "Raw traces").props.checked, true);
assert.equal(paneControl(tree, "Live node monitor").props.disabled, true);
assert.equal(paneControl(tree, "Live node monitor").props.checked, false);
const viewDisclosure = all(renderShell(tree)).find(node => node.type === "details");
let summaryFocused = false;
const disclosureElement = { open: true, querySelector: name => {
  assert.equal(name, "summary"); return { focus: () => { summaryFocused = true; } };
} };
viewDisclosure.props.onKeyDown({ key: "Escape", currentTarget: disclosureElement });
assert.equal(disclosureElement.open, false);
assert.equal(summaryFocused, true, "Escape closes View and restores focus to its disclosure");
for (const label of ["Signal charts", "Raw traces"]) {
  paneControl(tree, label).props.onChange({ target: { checked: false } });
  tree = renderApp();
  assert.deepEqual(all(physicalSection(tree)).filter(node => typeof node.type === "function").map(node => node.type), tools,
    "View hides panes, not the component that owns reception/authority");
  assert.equal(calls.length, 0);
}
assert.equal(renderShell(tree).props["data-show-charts"], false);
assert.equal(renderShell(tree).props["data-show-traces"], false);
settingsToggle(tree).props.onClick();
tree = renderApp();
workspaceButton(tree, "Analysis").props.onClick();
tree = renderApp();
assert.equal(renderShell(tree).props["data-show-charts"], false, "Settings/navigation preserve pane choices");
assert.equal(renderShell(tree).props["data-show-traces"], false);
all(renderShell(tree)).find(node => node.type === "button" && node.props.children === "Restore observation panes").props.onClick();
tree = renderApp();
assert.equal(renderShell(tree).props["data-show-charts"], true);
assert.equal(renderShell(tree).props["data-show-traces"], true);
assert.equal(calls.length, 0);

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

// Fake recording presentation stays mounted across source/workspace changes;
// its native owner, not the React window, owns recording lifetime.
const recordingNode = t => all(t).find(n => n.type === finiteRecordings.FiniteRecordingControls);
assert.ok(recordingNode(tree));
const recordingContainer = t => all(t).find(n => n.type === "div" && React.Children.toArray(n.props.children).some(c => c.type === finiteRecordings.FiniteRecordingControls));
assert.equal(recordingContainer(tree).props.hidden, true);
all(renderShell(tree)).find(n => n.props?.["aria-label"] === "Analysis source").props.onChange({ target: { value: "finite" } });
tree = renderApp();
assert.equal(recordingContainer(tree).props.hidden, false);
workspaceButton(tree, "Hardware").props.onClick(); tree = renderApp();
assert.ok(recordingNode(tree));
workspaceButton(tree, "Analysis").props.onClick(); tree = renderApp();
assert.equal(all(renderShell(tree)).find(n => n.props?.["aria-label"] === "Analysis source").props.value, "finite");
assert.equal(calls.length, 0, "switching recording presentation never issues native recording commands");

// Configuration headings must not masquerade as working editors. Render just
// the shell's own markup; do not execute the legacy data-dependent components.
const hardwareSection = all(tree).find(node => node.props?.["data-workspace"] === "hardware");
assert.equal(all(hardwareSection).find(node => node.type === hardware.HardwareWorkspace)?.type, hardware.HardwareWorkspace,
  "the Hardware document mounts the real candidate list, not the old placeholder");
const bench = all(tree).find(node => node.props?.["data-workspace"] === "bench");
assert.ok(all(bench).some(node => node.type === virtualWorkspace.VirtualMotorWorkspace),
  "Bench keeps the real virtual workspace panel mounted across navigation/Settings");
const placeholder = shell.BenchPlaceholder();
const placeholderHtml = renderToStaticMarkup(placeholder);
assert.match(placeholderHtml, /not implemented/i);
assert.equal(all(placeholder).filter(node => node.type === "button" || node.type === "input").length, 0);

const css = fs.readFileSync(path.join(__dirname, "../src/workbench-shell.css"), "utf8");
const legacyCss = fs.readFileSync(path.join(__dirname, "../src/styles.css"), "utf8");
assert.ok(!legacyCss.includes("var(--wb-accent)"), "brand accent must not silently recolour data/authority controls");
const accentRules = css.split("}").filter(rule => rule.includes("var(--wb-accent)"));
assert.equal(accentRules.length, 1, "the brand token is separate from the explicit primary-action tokens");
assert.ok(accentRules.every(rule => /\.wb-brand/.test(rule)));
assert.match(css, /\.wb-settings-entry\s*\{[^}]*margin-top:\s*auto/);
assert.match(css, /\[data-show-charts="false"\]\s*\[data-view-pane="chart"\]/);
assert.match(css, /\[data-show-traces="false"\]\s*\[data-view-pane="trace"\]/);

// Verify the marker boundary in actual JSX, not just the menu state: hiding
// raw observations must never suppress H2 control, audit or concern sections.
const appSource = fs.readFileSync(path.join(__dirname, "../src/main.tsx"), "utf8");
const syntax = ts.createSourceFile("main.tsx", appSource, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const markers = [];
function inspect(node) {
  if (ts.isJsxElement(node)) {
    const marker = node.openingElement.attributes.properties.find(attribute => ts.isJsxAttribute(attribute) && attribute.name.getText(syntax) === "data-view-pane");
    if (marker) {
      assert.equal(node.openingElement.tagName.getText(syntax), "section");
      const pane = marker.initializer.text;
      const content = node.getText(syntax);
      assert.ok(!/Guarded command audit|Command lifecycle|Retained diagnostic concerns|Authority state/.test(content),
        "authority/audit/diagnostics cannot be hidden by an observation toggle");
      assert.match(content, pane === "chart" ? /<svg|<EngineeringChart|<PhysicalMotorChart/ : /<table/);
      assert.ok(pane === "chart" || pane === "trace");
      markers.push(pane);
    }
  }
  ts.forEachChild(node, inspect);
}
inspect(syntax);
assert.equal(markers.filter(pane => pane === "chart").length, 4, "all existing virtual/fake/H1/H2 charts are explicitly marked");
assert.equal(markers.filter(pane => pane === "trace").length, 4, "all raw frame/event traces, but not the recording fact inspector, are marked");
assert.match(css, /color-scheme:\s*light/);
assert.match(css, /color-scheme:\s*dark/);
for (const token of ["--wb-chrome", "--wb-toolbar", "--wb-surface", "--wb-control", "--wb-accent"]) assert.ok(css.includes(token));
assert.match(css, /\[hidden\]/, "layout rules must not override hidden workspace semantics");
assert.match(css, /--wb-background: light-dark\(#[\da-f]{6}, #000000\)/,
  "dark working background must be black, not tinted grey");
const shellTokens = Object.fromEntries([...css.matchAll(/(--wb-shell-[\w-]+): (#[\da-f]{6});/g)].map(m => [m[1], m[2]]));
assert.notEqual(shellTokens["--wb-shell-chrome"], shellTokens["--wb-shell-sidebar"], "menu and sidebar must remain separate surfaces");
assert.match(css, /\.wb-activity-bar\s*\{[^}]*background: var\(--wb-shell-sidebar\)/);

// Check the specified token pairs, not an overall accessibility score. This
// detects palette regressions; it cannot prove native rendering or every state.
const tokens = Object.fromEntries([...css.matchAll(/(--wb-[\w-]+): light-dark\((#[\da-f]{6}), (#[\da-f]{6})\)/g)]
  .map(match => [match[1], [match[2], match[3]]]));
for (const name of ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface", "--wb-heading", "--wb-control", "--wb-control-hover", "--wb-control-active", "--wb-selection", "--wb-accent", "--wb-command-primary", "--wb-command-primary-hover", "--wb-command-primary-active", "--wb-command-ink"]) {
  for (const hex of tokens[name]) assert.ok(hex.slice(1,3) === hex.slice(3,5) && hex.slice(3,5) === hex.slice(5,7),
    `${name} must be neutral, not green tinted`);
}
const brandAccent = css.match(/\.wb-titlebar\s*\{\s*--wb-accent:\s*(#[\da-f]{6})/)[1];
assert.ok(brandAccent.slice(1,3) === brandAccent.slice(3,5) && brandAccent.slice(3,5) === brandAccent.slice(5,7), "brand must use the neutral interface palette too");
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
// Retain the original light-document hierarchy. The later black-workspace
// decision deliberately changes dark ordering, not the readability requirement.
for (const theme of [0]) {
  const surfaces = ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface"];
  for (let index = 1; index < surfaces.length; index++) {
    assert.ok(luminance(tokens[surfaces[index]][theme]) > luminance(tokens[surfaces[index - 1]][theme]),
      `workspace surfaces must get lighter away from the header in theme ${theme}`);
  }
}
// Black is the recessed work area in dark mode; chrome must not share its fill.
assert.ok(luminance(tokens["--wb-background"][1]) < luminance(tokens["--wb-surface"][1]));
assert.ok(luminance(shellTokens["--wb-shell-sidebar"]) > luminance(shellTokens["--wb-shell-chrome"]));
for (const theme of [0, 1]) {
  for (const surface of ["--wb-chrome", "--wb-toolbar", "--wb-background", "--wb-surface", "--wb-control", "--wb-control-hover", "--wb-control-active", "--wb-selection", "--wb-heading"]) {
    for (const text of ["--wb-text", "--wb-muted"]) assert.ok(contrast(tokens[surface][theme], tokens[text][theme]) >= 4.5,
      `${text} must remain readable on ${surface} in theme ${theme}`);
  }
  for (const surface of ["--wb-chrome", "--wb-toolbar"]) assert.ok(contrast(tokens[surface][theme], tokens["--wb-accent"][theme]) >= 4.5);
  for (const text of ["--wb-warning", "--wb-error"]) assert.ok(contrast(tokens["--wb-surface"][theme], tokens[text][theme]) >= 4.5);
}
// Native chrome is deliberately dark in either working-surface theme. Check
// its own ink rather than the older neutral-surface token pairs above.
for (const name of ["chrome", "sidebar", "toolbar", "hover"]) {
  assert.ok(contrast(shellTokens[`--wb-shell-${name}`], shellTokens["--wb-shell-ink"]) >= 4.5);
}
for (const [theme, surface] of tokens["--wb-pane-heading"].entries()) {
  assert.ok(contrast(surface, tokens["--wb-text"][theme]) >= 4.5);
}
for (const theme of [0, 1]) {
  for (const state of ["primary", "primary-hover", "primary-active"]) {
    assert.ok(contrast(tokens[`--wb-command-${state}`][theme], tokens["--wb-command-ink"][theme]) >= 4.5);
  }
}
assert.match(css, /\.wb-command-primary:not\(:disabled\):hover/);
assert.match(css, /\.wb-command-primary:not\(:disabled\):active/);
console.log("Workbench shell passed: navigation/toolbar, theme controls, opt-in physical mounting, retained tool identity, and no command side effects.");
