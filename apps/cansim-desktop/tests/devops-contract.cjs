// Tooling contracts: no browser, native app, network or physical bus.
const assert = require("node:assert/strict");
const fs = require("node:fs"), os = require("node:os"), path = require("node:path");
const { spawnSync } = require("node:child_process");
const { frontendChanged, changedFiles } = require("../../../scripts/ci/frontend-changes.cjs");
const pkg = require("../package.json");
const lock = require("../package-lock.json");
// Exercise the installed dependency, not only a version string: the old
// consumer accepted this offset, which could later expand into millions of
// mapping separators. Constructor-only rejection avoids triggering that DoS.
const { SourceMapConsumer } = require("source-map-js");
const indexedMap = line => ({ version: 3, sections: [{
  offset: { line, column: 0 },
  map: { version: 3, sources: ["input.ts"], names: [], mappings: "AAAA" },
}] });
const consumer = new SourceMapConsumer(indexedMap(2));
const mappings = [];
consumer.eachMapping(mapping => mappings.push(mapping));
assert.deepEqual(mappings, [{
  source: "input.ts", generatedLine: 3, generatedColumn: 0,
  originalLine: 1, originalColumn: 0, name: null,
}], "ordinary indexed source maps must still decode after the security update");
assert.throws(() => new SourceMapConsumer(indexedMap(10_000_001)),
  "reject an oversized section offset before mapping expansion");
assert.equal(pkg.devDependencies.vite, "^7.3.7",
  "keep the reviewed patched Vite baseline when regenerating the lockfile");
assert.deepEqual(lock.packages[""].engines, pkg.engines, "lockfile root metadata follows the version contract");
assert.equal(fs.readFileSync(path.join(__dirname, "../.node-version"), "utf8").trim(), "24.21.0");
assert.equal(pkg.packageManager, "npm@11.19.0");
const workflowPath = path.join(__dirname, "../../../.github/workflows/pr-ci.yml.disabled");
const activeWorkflowPath = workflowPath.replace(/\.disabled$/, "");
assert.notEqual(fs.existsSync(workflowPath), fs.existsSync(activeWorkflowPath), "keep exactly one workflow copy; activation is an explicit rename");
// Validate either name so a later approved rename does not break its own gate.
// The delivery receipt separately records whether hosted execution is enabled.
const workflow = fs.readFileSync(fs.existsSync(workflowPath) ? workflowPath : activeWorkflowPath, "utf8");
for (const line of workflow.split("\n").filter(line => line.includes("uses:"))) {
  assert.match(line, /uses: [\w/-]+@[0-9a-f]{40}(?:\s|$)/, "actions must use immutable SHAs");
}
const commands = pkg.scripts["test:frontend"].split(" && ");
const names = commands.map(command => {
  assert.match(command, /^npm run test:[a-z0-9-]+$/); return command.slice("npm run ".length);
});
assert.deepEqual([...names].sort(), Object.keys(pkg.scripts).filter(n => n.startsWith("test:") && n !== "test:frontend").sort(), "every focused browserless script must appear exactly once");
assert.equal(new Set(names).size, names.length);
for (const file of ["apps/cansim-desktop/src/main.tsx", "apps/cansim-desktop/package-lock.json", ".github/workflows/pr-ci.yml", "scripts/ci/frontend-changes.cjs"]) {
  assert.equal(frontendChanged([file]), true);
}
assert.equal(frontendChanged(["docs/backlog.md", "crates/cansim-core/src/lib.rs"]), false);
assert.equal(frontendChanged([]), false);
assert.equal(frontendChanged(["apps/cansim-desktop-old/foo"]), false);
const zero = "0".repeat(40), base = "a".repeat(40), head = "b".repeat(40);
let args;
assert.deepEqual(changedFiles(base, head, a => { args = a; return "docs/a\0apps/cansim-desktop/deleted.ts\0"; }), ["docs/a", "apps/cansim-desktop/deleted.ts"]);
assert.ok(args.includes("--no-renames"), "renames must expose both old and new paths, not just a destination");
assert.ok(args.includes("--diff-filter=ACDMRT"), "deletions and type changes must trigger checks too");
changedFiles(zero, head, a => { args = a; return ""; }); assert.equal(args[0], "ls-tree");
assert.throws(() => changedFiles("main; touch /tmp/no", head, () => { throw Error("must not execute"); }), /SHA/);
assert.throws(() => changedFiles(base, zero, () => []), /SHA/);
assert.throws(() => changedFiles(base, head, () => { throw Error("missing diff"); }), /missing diff/, "missing history must fail, not skip the frontend");

// Execute the actual aggregate recipe against temporary harmless scripts.
// Failure of its first command must stop the chain, not produce a green exit.
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "cansim-frontend-gate-"));
try {
  const scripts = Object.fromEntries(names.map((name, i) => [name, `node step.cjs ${i}`]));
  scripts["test:frontend"] = pkg.scripts["test:frontend"];
  fs.writeFileSync(path.join(dir, "package.json"), JSON.stringify({ private: true, scripts }));
  fs.writeFileSync(path.join(dir, "step.cjs"), 'console.log("STEP:" + process.argv[2]); process.exit(process.argv[2] === "0" ? 7 : 0);\n');
  assert.ok(process.env.npm_execpath, "run this test through its npm script");
  const result = spawnSync(process.execPath, [process.env.npm_execpath, "run", "test:frontend"], { cwd: dir, encoding: "utf8" });
  assert.equal(result.status, 7); assert.match(result.stdout, /STEP:0/); assert.ok(!result.stdout.includes("STEP:1"));
} finally { fs.rmSync(dir, { recursive: true, force: true }); }
console.log("DevOps contracts passed: complete aggregate, fail-fast exit and conservative frontend diff filtering.");
