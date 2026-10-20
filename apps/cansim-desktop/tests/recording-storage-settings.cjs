// Real settings component, controlled desktop replies; no native files or CAN.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const compiled = ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src/RecordingStorageSettings.tsx"), "utf8"), {
  compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText;
function harness(preview = false) {
  let cursor = 0;
  const hooks = [], effects = [], calls = [], pending = [];
  const exports = {};
  vm.runInNewContext(compiled, { exports, require(name) {
    if (name === "react") return { ...React,
      useState(initial) { const i = cursor++; if (!(i in hooks)) hooks[i] = initial;
        return [hooks[i], value => { hooks[i] = typeof value === "function" ? value(hooks[i]) : value; }]; },
      useRef(initial) { const i = cursor++; return hooks[i] ??= { current: initial }; },
      useEffect(callback, deps) { const i = cursor++; const old = hooks[i];
        if (!old || deps.some((d, index) => d !== old.deps[index])) {
          old?.cleanup?.(); const entry = { deps, callback }; hooks[i] = entry;
          effects.push(() => { entry.cleanup = callback(); });
        } },
    };
    if (name === "./desktopBridge") return { browserPreview: preview, invoke(command, args) {
      calls.push({ command, args }); return new Promise((resolve, reject) => pending.push({ resolve, reject }));
    } };
    return require(name);
  } });
  const render = (active = true) => { cursor = 0; const tree = exports.RecordingStorageSettings({ active });
    while (effects.length) effects.shift()(); return tree; };
  const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
  return { calls, pending, render,
    html: () => renderToStaticMarkup(render()),
    node: (type, label) => all(render()).find(node => node.type === type && (node.props["aria-label"] === label || node.props.children === label)),
    unmount: () => hooks.forEach(hook => hook?.cleanup?.()),
    replayEffects: () => {
      hooks.forEach(hook => hook?.cleanup?.());
      hooks.forEach(hook => { if (hook?.callback) hook.cleanup = hook.callback(); });
    },
    state: () => JSON.stringify(hooks),
  };
}
const original = { defaultDirectory: "/app/recordings", customDirectory: null, effectiveDirectory: "/app/recordings",
  sizePolicy: { maxTraceMiB: "64", maxRunMiB: "1024", atTraceLimit: "stop" } };
const tick = async () => { await Promise.resolve(); await Promise.resolve(); };
(async () => {
  const h = harness();
  h.render(false); assert.equal(h.calls.length, 0, "hidden Settings cannot read preferences");
  h.render(); assert.equal(h.calls.length, 1);
  assert.equal(h.calls[0].command, "get_recording_storage_settings");
  h.pending.shift().resolve(original); await tick();
  assert.match(h.html(), /App-managed default/);
  assert.match(h.html(), /Future recordings only/);
  h.render(false); h.render(); assert.equal(h.calls.length, 1, "navigation cannot reread or mutate settings");
  h.node("input", "Use custom recording directory").props.onChange({ target: { checked: true } });
  h.node("input", "Custom recording directory").props.onChange({ target: { value: "/custom" } });
  h.node("input", "Maximum trace size (MiB)").props.onChange({ target: { value: "128" } });
  h.node("select", "At trace limit").props.onChange({ target: { value: "continueLinked" } });
  const submit = () => h.node("form", "Recording storage").props.onSubmit({ preventDefault() {} });
  const first = submit(); const duplicate = submit();
  assert.equal(h.calls.length, 2, "duplicate submit cannot write twice before rerender");
  assert.equal(h.calls[1].args.customDirectory, "/custom");
  assert.deepEqual(JSON.parse(JSON.stringify(h.calls[1].args.sizePolicy)), { maxTraceMiB: "128", maxRunMiB: "1024", atTraceLimit: "continueLinked" });
  assert.equal(h.node("button", "Save recording settings").props.disabled, true);
  assert.match(h.html(), /\/app\/recordings/, "pending save cannot optimistically change the effective path");
  h.pending.shift().reject("disk unavailable"); await first; await duplicate;
  assert.match(h.html(), /disk unavailable/);
  assert.equal(h.node("input", "Custom recording directory").props.value, "/custom");
  assert.match(h.html(), /Effective folder<\/dt><dd>\/app\/recordings/);
  const next = submit(); h.pending.shift().resolve({ ...original, customDirectory: "/custom", effectiveDirectory: "/custom", sizePolicy: { ...original.sizePolicy, maxTraceMiB: "128", atTraceLimit: "continueLinked" } }); await next;
  assert.match(h.html(), /Saved/);
  assert.match(h.html(), /Effective folder<\/dt><dd>\/custom/);
  const reset = h.node("button", "Restore default").props.onClick();
  assert.equal(h.calls.at(-1).args.customDirectory, null);
  assert.equal(h.calls.at(-1).args.sizePolicy.maxTraceMiB, "128", "folder reset preserves size settings");
  h.pending.shift().resolve(original); await reset;
  assert.equal(h.node("input", "Use custom recording directory").props.checked, false);
  for (const value of ["0", "01", "1.5", "17592186044416"]) {
    h.node("input", "Maximum trace size (MiB)").props.onChange({target:{value}});
    assert.equal(h.node("button", "Save recording settings").props.disabled, true, "invalid/overflow sizes cannot look saveable");
  }
  assert.ok(h.calls.every(call => ["get_recording_storage_settings", "save_recording_storage_settings"].includes(call.command)));

  const failed = harness(); failed.render(); failed.pending.shift().reject("invalid saved settings"); await tick();
  assert.match(failed.html(), /invalid saved settings/);
  assert.ok(!failed.html().includes("/app/recordings"), "load failure cannot invent defaults");
  assert.equal(failed.node("button", "Restore default").props.disabled, false, "explicit reset can repair bad preferences");
  const repair = failed.node("button", "Restore default").props.onClick();
  failed.pending.shift().resolve(original); await repair;
  assert.match(failed.html(), /Effective folder<\/dt><dd>\/app\/recordings/);

  const gone = harness(); gone.render(); const late = gone.pending.shift(); gone.unmount();
  const before = gone.state(); late.resolve(original); await tick();
  assert.equal(gone.state(), before, "reply after unmount cannot publish settings");
  const replayed = harness(); replayed.render(); const cancelled = replayed.pending.shift();
  replayed.replayEffects();
  assert.equal(replayed.calls.length, 2, "effect replay starts a replacement read");
  replayed.pending.shift().resolve(original); await tick();
  cancelled.reject("cancelled read failure"); await tick();
  assert.match(replayed.html(), /Effective folder<\/dt><dd>\/app\/recordings/);
  assert.ok(!replayed.html().includes("cancelled read failure"));
  const preview = harness(true); assert.match(preview.html(), /unavailable in browser preview/);
  assert.equal(preview.calls.length, 0);
  console.log("Recording settings passed: explicit persisted preference calls, defaults/reset, honest failure and no capture side effects.");
})().catch(error => { console.error(error); process.exitCode = 1; });
