const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const ts = require("typescript");
const compiled = ts.transpileModule(fs.readFileSync(path.join(__dirname, "../src/desktopBridge.ts"), "utf8"), {
  compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
}).outputText;
const calls = []; let fetches = 0;
const report = { preset: "forward", sessionId: "1", latestMessages: { referenceNanos: "1000000000", totalObservations: "6", omittedObservations: "0", rows: [{ observedCount: "6" }] }, tracePage: { rows: Array.from({ length: 6 }, (_, i) => ({ sequence: String(i + 1) })), hasMore: false } };
function load(preview, native, version = 2, source = report) {
  const result = {};
  vm.runInNewContext(compiled, {
    exports: result, URLSearchParams, structuredClone,
    window: { location: { search: preview ? "?preview=1" : "" } },
    fetch: async () => { fetches++; return { ok: true, json: async () => ({ version, reports: [source] }) }; },
    require: () => ({ invoke: async (...args) => { calls.push(args); return "native result"; }, isTauri: () => native }),
  });
  return result;
}
(async () => {
  const bridge = load(true, true); // Explicit preview overrides native availability.
  for (const command of ["start_live_h1_gateway_receive", "start_live_h2_gateway", "arm_live_h2_gateway", "apply_live_h2_target", "stop_live_h2_gateway", "list_serial_device_candidates", "get_recording_storage_settings", "save_recording_storage_settings", "open_development_recording_fixture", "unknown"]) {
    await assert.rejects(bridge.invoke(command), /unavailable in browser preview/i);
  }
  for (const command of ["start_fake_motor_recording", "list_finite_recordings", "get_finite_recording_health", "advance_fake_motor_recording", "stop_finite_recording", "finalize_finite_recording", "forget_finite_recording", "reopen_finite_recording"]) {
    await assert.rejects(bridge.invoke(command, { attemptId: "1" }), /unavailable in browser preview/i);
  }
  assert.equal(calls.length, 0); assert.equal(fetches, 0, "refusals occur before even loading preview data");
  const first = await bridge.invoke("run_motor_preset", { preset: "forward" });
  const second = await bridge.invoke("run_motor_preset", { preset: "forward" });
  assert.notEqual(first.sessionId, second.sessionId, "presentation cursors cannot share continuation state");
  assert.equal(first.tracePage.rows.length, 4); assert.equal(first.tracePage.hasMore, true);
  assert.equal(first.latestMessages.rows[0].observedCount, "6", "counts do not depend on four returned trace rows");
  first.latestMessages.rows[0].observedCount = "mutated";
  assert.equal(second.latestMessages.rows[0].observedCount, "6", "preset selections get independent immutable projections");
  first.tracePage.rows[0].sequence = "mutated";
  assert.equal(second.tracePage.rows[0].sequence, "1", "cached source remains immutable");
  const tail = await bridge.invoke("load_next_trace_page", { sessionId: first.sessionId });
  assert.equal(tail.rows[0].sequence, "5"); assert.equal(tail.hasMore, false);
  assert.equal((await bridge.invoke("load_next_trace_page", { sessionId: first.sessionId })).rows.length, 0);
  await assert.rejects(bridge.invoke("load_next_trace_page", { sessionId: "foreign" }), /unknown preview/i);
  await assert.rejects(bridge.invoke("run_motor_preset", { preset: "physical" }), /unknown preview/i);
  const native = load(false, true);
  assert.equal(await native.invoke("run_motor_preset", { preset: "forward" }), "native result");
  assert.equal(calls.length, 1, "native dispatch retains its existing arguments and authority boundary");
  assert.equal(calls[0][1].preset, "forward");
  await assert.rejects(load(false, false).invoke("run_motor_preset"), /preview=1/);
  await assert.rejects(load(true, false, 99).invoke("run_motor_preset", { preset: "forward" }), /unsupported preview/i);
  await assert.rejects(load(true, false, 1).invoke("run_motor_preset", { preset: "forward" }), /unsupported preview/i);
  await assert.rejects(load(true, false, 2, { ...report, latestMessages: undefined }).invoke("run_motor_preset", { preset: "forward" }), /unsupported preview/i);
  assert.equal(fetches, 4, "one cached fetch per preview instance, including rejected legacy/missing-model versions");
  console.log("Desktop bridge passed: explicit cached preview, isolated cursors, and no hardware/native fallthrough.");
})().catch(error => { console.error(error); process.exitCode = 1; });
