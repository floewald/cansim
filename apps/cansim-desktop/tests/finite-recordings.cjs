// Real component, controlled native replies; no hardware or automatic capture.
const fs = require("node:fs"), path = require("node:path"), vm = require("node:vm");
const assert = require("node:assert/strict"), ts = require("typescript"), React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const compiled = ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src/FiniteRecordingControls.tsx"), "utf8"), {
  compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText;
function harness(preview = false) {
  let cursor = 0; const hooks = [], effects = [], calls = [], pending = [], exports = {};
  vm.runInNewContext(compiled, { exports, require(name) {
    if (name === "react") return { ...React,
      useState(initial) { const i = cursor++; if (!(i in hooks)) hooks[i] = initial;
        return [hooks[i], v => { hooks[i] = typeof v === "function" ? v(hooks[i]) : v; }]; },
      useRef(initial) { const i = cursor++; return hooks[i] ??= { current: initial }; },
      useEffect(callback, deps) { const i = cursor++; const old = hooks[i];
        if (!old || deps.some((d, j) => d !== old.deps[j])) {
          old?.cleanup?.(); const entry = { deps, callback }; hooks[i] = entry;
          effects.push(() => { entry.cleanup = callback(); });
        } },
    };
    if (name === "./desktopBridge") return { browserPreview: preview, invoke(command, args) {
      calls.push({ command, args }); return new Promise((resolve, reject) => pending.push({ resolve, reject }));
    } };
    if (name === "./PhysicalMotorChart") return { PhysicalMotorChart: p => React.createElement("p", null, `${p.sourceLabel}: ${p.samples.length} historical samples`) };
    return require(name);
  } });
  const render = () => { cursor = 0; const tree = exports.FiniteRecordingControls();
    while (effects.length) effects.shift()(); return tree; };
  const all = tree => !tree || typeof tree !== "object" ? [] : [tree, ...React.Children.toArray(tree.props?.children).flatMap(all)];
  return { calls, pending, render, html: () => renderToStaticMarkup(render()),
    node: (type, label) => all(render()).find(n => n.type === type && (n.props["aria-label"] === label || n.props.children === label)),
    unmount: () => hooks.forEach(h => h?.cleanup?.()),
    replay: () => { hooks.forEach(h => h?.cleanup?.()); hooks.forEach(h => { if (h?.callback) h.cleanup = h.callback(); }); },
    state: () => JSON.stringify(hooks),
  };
}
const receipt = { attemptId: "7", destination: "/owned/recording-1", sourceLabel: "Fake gateway test — not live hardware", state: "capturing", admittedFacts: "0", sinkAcknowledgedFacts: "0", pendingFacts: 0, factLimit: 4096, firstFailure: null, fixtureEventsWritten: 0, fixtureEventsTotal: 4, fixtureExhausted: false };
const click = (h, label) => h.node("button", label).props.onClick();
(async () => {
  const h = harness(); h.render(); h.render(); assert.equal(h.calls.length, 0, "mount/navigation performs no I/O");
  assert.match(h.node("button", "Start fake recording").props.className, /wb-command-record/);
  const start = click(h, "Start fake recording"), duplicate = click(h, "Start fake recording");
  assert.equal(h.calls.length, 1); assert.equal(h.calls[0].command, "start_fake_motor_recording");
  assert.equal(h.calls[0].args, undefined, "Start cannot send path, port, source or frame");
  assert.equal(h.node("button", "Start fake recording").props.disabled, true);
  assert.ok(!h.html().includes(receipt.destination), "no optimistic receipt");
  h.pending.shift().resolve(receipt); await start; await duplicate;
  assert.match(h.html(), /Capturing/); assert.match(h.html(), /not live hardware/);
  assert.equal(h.node("button", "Finalize").props.disabled, true);
  const advance = click(h, "Advance one fixture event"); assert.equal(h.calls.at(-1).args.attemptId, "7");
  h.pending.shift().reject("append failed"); await advance;
  assert.match(h.html(), /append failed/); assert.match(h.html(), /Acknowledged<\/dt><dd>0/);
  assert.equal(h.node("button", "Advance one fixture event").props.disabled, true);
  const refresh = click(h, "Refresh attempts / health");
  h.pending.shift().resolve([{ ...receipt, state: "failed", firstFailure: "Record: WriterIndeterminate", sinkAcknowledgedFacts: "1" }]); await refresh;
  assert.match(h.html(), /WriterIndeterminate/); assert.equal(h.node("button", "Finalize").props.disabled, true);
  const reopen = click(h, "Reopen saved evidence");
  h.pending.shift().resolve({ attemptId: "7", sourceLabel: receipt.sourceLabel, disposition: "uncleanVerifiedPrefix", verifiedFactCount: "1", sourceHistoryExhausted: null, facts: [{ appendSequence: "1", deviceTimeUs: "100000", kind: "Gateway capabilities", detail: "raw evidence", frame: null }], samples: [] }); await reopen;
  assert.match(h.html(), /Unclean verified prefix/); assert.match(h.html(), /Source retention completeness: unknown/);
  const forget = click(h, "Forget handle (keep files)"); h.pending.shift().resolve(null); await forget;
  assert.equal(h.calls.at(-1).command, "forget_finite_recording"); assert.ok(!h.html().includes(receipt.destination));
  const recovered = harness(); recovered.render(); const list = click(recovered, "Refresh attempts / health");
  recovered.pending.shift().resolve([{ ...receipt, state: "stopped" }]); await list;
  assert.equal(recovered.node("button", "Finalize").props.disabled, false);
  const finish = click(recovered, "Finalize"); recovered.pending.shift().resolve({ ...receipt, state: "finalized" }); await finish;
  assert.match(recovered.html(), /Finalized/); assert.equal(recovered.node("button", "Stop intake").props.disabled, true);
  const loop = harness(); loop.render(); const begun = click(loop, "Start fake recording");
  loop.pending.shift().resolve(receipt); await begun;
  // Event exhaustion is a producer fact, not implicit Stop or Finalize.
  const step = click(loop, "Advance one fixture event");
  loop.pending.shift().resolve({ ...receipt, fixtureEventsWritten: 4, fixtureExhausted: true, sinkAcknowledgedFacts: "4" }); await step;
  assert.equal(loop.node("button", "Advance one fixture event").props.disabled, true);
  assert.equal(loop.node("button", "Finalize").props.disabled, true);
  const refused = click(loop, "Finalize"); await refused; assert.equal(loop.calls.length, 2, "handler guards also reject wrong-state actions");
  const stopped = click(loop, "Stop intake"); loop.pending.shift().resolve({ ...receipt, state: "stopped" }); await stopped;
  assert.equal(loop.node("button", "Finalize").props.disabled, false);
  const wrongReply = click(loop, "Finalize"); loop.pending.shift().resolve({ ...receipt, attemptId: "foreign", state: "finalized" }); await wrongReply;
  assert.match(loop.html(), /different recording attempt/); assert.match(loop.html(), /Stopped — not finalized/);
  const gone = harness(); gone.render(); const late = click(gone, "Start fake recording"), reply = gone.pending.shift();
  gone.unmount(); const before = gone.state(); reply.resolve(receipt); await late; assert.equal(gone.state(), before);
  const replayed = harness(); replayed.render(); const stale = click(replayed, "Start fake recording"), old = replayed.pending.shift();
  replayed.replay(); old.resolve(receipt); await stale;
  assert.ok(!replayed.html().includes(receipt.destination)); assert.equal(replayed.calls.length, 1);
  const preview = harness(true); assert.match(preview.html(), /unavailable in browser preview/); assert.equal(preview.calls.length, 0);
  console.log("Finite recording controls passed: actions, state guards, failure recovery and lifetime isolation.");
})().catch(e => { console.error(e); process.exitCode = 1; });
