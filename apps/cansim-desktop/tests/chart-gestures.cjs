// Exercise the actual native subscription, without timers, serial or a UI simulator.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const result = {};
vm.runInNewContext(ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src/chartGestures.ts"), "utf8"), {
  compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText, { exports: result, require });
const { bindChartGestures, wheelZoomFactor } = result;
assert.equal(wheelZoomFactor(-100, 0, 300) < 1, true);
assert.equal(wheelZoomFactor(100, 0, 300) > 1, true);
assert.equal(wheelZoomFactor(1, 1, 300), wheelZoomFactor(16, 0, 300));
assert.equal(wheelZoomFactor(1, 2, 300), wheelZoomFactor(300, 0, 300));
assert.ok(wheelZoomFactor(1e9, 0, 300) < 2, "cap extreme event scale");
for (const [delta, mode] of [[0, 0], [NaN, 0], [Infinity, 0], [1, 3]]) assert.equal(wheelZoomFactor(delta, mode, 300), null);

const listeners = new Map(); const captures = new Set(); let focuses = 0;
let scale = 2; let origin = { viewport: { mode: "follow", windowMs: 10000, frozen: null }, latest: 15000 };
const svg = {
  addEventListener(type, callback, options) { assert.ok(!listeners.has(type)); listeners.set(type, { callback, options }); },
  removeEventListener(type, callback, options) { assert.equal(listeners.get(type)?.callback, callback); assert.equal(listeners.get(type)?.options, options); listeners.delete(type); },
  getScreenCTM() { return { inverse: () => ({ scale }) }; },
  createSVGPoint() { return { x: 0, y: 0, matrixTransform(matrix) { return { x: (this.x - 100) / matrix.scale, y: (this.y - 50) / matrix.scale }; } }; },
  getBoundingClientRect() { return { height: 600 }; },
  focus() { focuses++; },
  setPointerCapture(id) { captures.add(id); },
  hasPointerCapture(id) { return captures.has(id); },
  releasePointerCapture(id) { captures.delete(id); },
};
const pans = []; const zooms = [];
const cleanup = bindChartGestures(svg, { width: 840, lanes: 2,
  read: () => origin, onPan: (snapshot, fraction) => pans.push({ snapshot, fraction }),
  onZoom: (factor, anchor) => zooms.push({ factor, anchor }),
});
const target = (marker = false) => ({ closest: () => marker ? {} : null });
const event = (extras = {}) => ({ clientX: 100 + 300 * scale, clientY: 50 + 70 * scale,
  pointerId: 1, isPrimary: true, pointerType: "mouse", button: 0, buttons: 1,
  target: target(), deltaY: -100, deltaMode: 0, cancelable: true, detail: 1,
  prevented: false, stopped: false, preventDefault() { this.prevented = true; },
  stopImmediatePropagation() { this.stopped = true; }, ...extras });
const fire = (type, extras = {}) => { const e = event(extras); listeners.get(type).callback(e); return e; };
assert.equal(listeners.get("wheel").options.passive, false);
fire("pointerdown"); assert.ok(captures.has(1));
fire("pointermove", { clientX: 703 }); assert.equal(pans.length, 0, "below four CSS pixels is not a drag");
fire("pointermove", { clientX: 720 });
assert.equal(pans[0].fraction, -10 / 770);
const initial = origin;
origin = { ...origin, latest: 25000 };
fire("pointermove", { clientX: 740 });
assert.equal(pans[1].snapshot, initial, "intake cannot replace drag origin");
assert.equal(pans[1].fraction, -20 / 770, "moves are absolute, not compounded");
fire("pointerup"); assert.equal(captures.size, 0);
assert.equal(fire("click", { target: target(true) }).stopped, true, "ending over a marker must not select it");
fire("pointerdown", { target: target(true) });
assert.equal(captures.size, 0, "marker presses never begin pan");
assert.equal(fire("click", { target: target(true) }).stopped, false, "fresh marker click survives");
fire("pointerdown"); fire("pointermove", { clientX: 760 }); fire("pointerup");
assert.equal(fire("click", { detail: 0, target: target(true) }).stopped, false, "keyboard selection is not suppressed");
fire("pointerdown"); fire("pointercancel"); assert.equal(captures.size, 0);
const panCount = pans.length; fire("pointermove", { clientX: 800 }); assert.equal(pans.length, panCount);
fire("pointerdown"); captures.clear(); fire("lostpointercapture");
fire("pointermove", { clientX: 800 }); assert.equal(pans.length, panCount);
for (const extras of [{ button: 2 }, { isPrimary: false }, { pointerType: "touch" }, { ctrlKey: true }]) {
  fire("pointerdown", extras); assert.equal(captures.size, 0);
}
const wheel = fire("wheel"); assert.ok(wheel.prevented);
assert.equal(zooms.at(-1).anchor, (300 - 56) / 770);
scale = 1;
fire("wheel", { clientX: 100 + 500, clientY: 50 + 200 });
assert.equal(zooms.at(-1).anchor, (500 - 56) / 770, "resized lower lane uses SVG coordinates");
const zoomCount = zooms.length;
for (const extras of [{ ctrlKey: true }, { metaKey: true }, { shiftKey: true }, { altKey: true },
  { cancelable: false }, { deltaY: 0, deltaX: 50 }, { deltaY: NaN },
  { clientX: 120 }, { clientY: 50 + 120 }, { clientY: 50 + 300 }]) {
  assert.equal(fire("wheel", extras).prevented, false);
}
assert.equal(zooms.length, zoomCount, "host/axis/gap/invalid input never zooms");
fire("pointerdown"); assert.ok(captures.has(1));
cleanup(); assert.equal(captures.size, 0); assert.equal(listeners.size, 0);
const rebound = bindChartGestures(svg, { width: 840, lanes: 2,
  read: () => origin, onPan: (snapshot, fraction) => pans.push({ snapshot, fraction }),
  onZoom: (factor, anchor) => zooms.push({ factor, anchor }),
});
assert.equal(fire("click", { target: target(true) }).stopped, false, "rebinding cannot retain drag suppression");
assert.equal(fire("wheel").prevented, true, "rebound native listener still consumes eligible zoom");
rebound(); assert.equal(listeners.size, 0);
assert.ok(focuses > 0);
console.log("Chart gestures passed: anchored wheel, SVG scaling, drag threshold/origin, capture/cancel, marker/host guards and cleanup.");
