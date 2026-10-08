// Real component and controlled asynchronous desktop replies, not a hardware
// emulator. No native window, serial device or timer is opened by this test.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const source = fs.readFileSync(path.join(__dirname, "../src/HardwareWorkspace.tsx"), "utf8");
const compiled = ts.transpileModule(source, {
  compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText;
let cursor = 0;
const hooks = [];
const cleanups = [];
const calls = [];
const pending = [];
const componentExports = {};
vm.runInNewContext(compiled, { exports: componentExports, require(name) {
  if (name === "react") return {
    ...React,
    useState(initial) {
      const i = cursor++;
      if (!(i in hooks)) hooks[i] = typeof initial === "function" ? initial() : initial;
      return [hooks[i], value => { hooks[i] = typeof value === "function" ? value(hooks[i]) : value; }];
    },
    useRef(initial) { const i = cursor++; return hooks[i] ??= { current: initial }; },
    useEffect(callback) {
      const i = cursor++;
      if (!(i in hooks)) { hooks[i] = true; const cleanup = callback(); if (cleanup) cleanups.push(cleanup); }
    },
  };
  if (name === "./desktopBridge") return { browserPreview: false, invoke(command) {
    calls.push(command);
    return new Promise((resolve, reject) => pending.push({ resolve, reject }));
  } };
  return require(name);
} }, { filename: "HardwareWorkspace.tsx" });
const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
const render = () => { cursor = 0; return componentExports.HardwareWorkspace(); };
const html = () => renderToStaticMarkup(render());
const refresh = () => all(render()).find(node => node.type === "button" && node.props.children === "Refresh devices").props.onClick();
const radio = endpoint => all(render()).find(node => node.type === "input" && node.props["aria-label"] === `Inspect ${endpoint}`);
const usb = { vendorId: 0x10c4, productId: 0xea60, serialNumber: "shared", manufacturer: null, product: "<script>not a CAN device</script>" };
const inventory = { providerKey: "serial", candidates: [
  { endpoint: "port-a", usb }, { endpoint: "port-b", usb }, { endpoint: "port-c", usb: null },
] };

(async () => {
  assert.match(html(), /Not scanned/);
  assert.match(html(), /does not connect, configure or arm/);
  assert.equal(calls.length, 0, "mount/render must not enumerate or connect");
  let request = refresh();
  assert.match(html(), /Listing serial candidates/);
  assert.equal(radio("port-a"), undefined);
  pending.shift().resolve(inventory);
  await request;
  assert.match(html(), /3 candidates/);
  assert.match(html(), /Unverified/);
  assert.match(html(), /10C4:EA60/);
  assert.match(html(), /not reported/);
  assert.match(html(), /&lt;script&gt;/);
  assert.ok(!html().includes("<script>"), "reported metadata must remain text");
  assert.equal(all(render()).filter(node => node.type === "input" && node.props.type === "radio").length, 3,
    "duplicate USB serial numbers must not collapse distinct endpoints");
  radio("port-a").props.onChange();
  assert.equal(radio("port-a").props.checked, true);
  assert.match(html(), /Inspection only/);
  assert.equal(calls.length, 1, "selection cannot call any desktop command");
  request = refresh();
  assert.equal(radio("port-a"), undefined, "refresh clears stale inventory and selection before it completes");
  pending.shift().resolve({ providerKey: "serial", candidates: [{ endpoint: "port-c", usb: null }] });
  await request;
  assert.equal(radio("port-c").props.checked, false, "removed selected device must not select a replacement");
  assert.ok(!html().includes("port-a"));
  request = refresh();
  pending.shift().resolve({ providerKey: "serial", candidates: [] });
  await request;
  assert.match(html(), /No serial candidates reported/);
  assert.ok(!html().includes("Enumeration failed"));

  for (const kind of ["backendUnavailable", "duplicateEndpoint", "capacityExceeded"]) {
    request = refresh(); pending.shift().resolve(inventory); await request;
    radio("port-b").props.onChange();
    request = refresh();
    pending.shift().reject({ kind, message: `failure ${kind}` }); await request;
    assert.match(html(), /Enumeration failed/);
    assert.ok(html().includes(kind));
    assert.ok(!html().includes("port-b"), "failure must not expose the old selected inventory as current");
    assert.ok(!html().includes("No serial candidates reported"));
  }

  // Invoke the handler twice before a rerender to exercise the event boundary,
  // even though the rendered button disables refresh while it is pending.
  for (const staleFailure of [false, true]) {
    const old = refresh(); const olderReply = pending.shift();
    const newest = refresh(); const newestReply = pending.shift();
    newestReply.resolve({ providerKey: "serial", candidates: [{ endpoint: "newest", usb: null }] });
    await newest;
    if (staleFailure) olderReply.reject({ kind: "backendUnavailable", message: "old failure" });
    else olderReply.resolve(inventory);
    await old;
    assert.ok(html().includes("newest"));
    assert.ok(!html().includes("port-a"));
    assert.ok(!html().includes("old failure"));
  }
  const older = refresh(); const olderReply = pending.shift();
  const newer = refresh(); const newerReply = pending.shift();
  olderReply.resolve(inventory); await older;
  assert.match(html(), /Listing serial candidates/,
    "an old completion cannot clear the newer request's loading state");
  assert.equal(radio("port-a"), undefined);
  newerReply.reject({ kind: "backendUnavailable", message: "new failure" }); await newer;
  assert.match(html(), /new failure/);
  assert.equal(radio("port-a"), undefined);
  request = refresh();
  const unmountedReply = pending.shift();
  for (const cleanup of cleanups) cleanup();
  const snapshot = JSON.stringify(hooks);
  unmountedReply.resolve(inventory); await request;
  assert.equal(JSON.stringify(hooks), snapshot, "reply after unmount cannot write component state");
  assert.ok(calls.every(command => command === "list_serial_device_candidates"),
    "only the read-only enumeration command is reachable");
  console.log("Hardware device list passed: manual listing, honest metadata, empty/error states, selection clearing and stale replies.");
})().catch(error => { console.error(error); process.exitCode = 1; });
