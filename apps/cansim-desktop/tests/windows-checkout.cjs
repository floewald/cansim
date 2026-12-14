// Exercise a real Git checkout without changing the developer's index or configuration.
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const root = path.resolve(__dirname, "../../..");
const temp = fs.mkdtempSync(path.join(os.tmpdir(), "Cansim checkout ü "));
const door = "examples/door-project/";
const manifest = JSON.parse(fs.readFileSync(path.join(root, door, "project.json"), "utf8"));
const inputs = [manifest.bench, manifest.arxml, manifest.panel_source, manifest.panel];
const files = [
  ...inputs.map(input => door + input.path),
  "examples/arxml/wide-fd-matrix.arxml",
  "Cargo.lock",
  "crates/cansim-application/src/local_ticket.rs",
  "crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc",
  "crates/cansim-trace-blf/tests/fixtures/mixed-plain.blf",
];

try {
  // A test launched by a hook must never write to the parent's Git index.
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !/^GIT_/i.test(k)));
  env.GIT_CONFIG_GLOBAL = os.devNull;
  env.GIT_CONFIG_NOSYSTEM = "1";
  const git = (...args) => execFileSync("git", args, { cwd: temp, env, stdio: "pipe" });
  git("init", "--quiet");
  for (const file of [".gitattributes", ...files]) {
    const dest = path.join(temp, file);
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.copyFileSync(path.join(root, file), dest);
  }
  // An ARXML digest covers the original bytes, including the source line endings.
  const sources = new Map([
    ["examples/arxml/imported.arxml", Buffer.from("<AUTOSAR>\r\n</AUTOSAR>\r\n")],
    ["imported.arxml", Buffer.from("<AUTOSAR>\n</AUTOSAR>\n")],
  ]);
  for (const [file, bytes] of sources) fs.writeFileSync(path.join(temp, file), bytes);
  git("-c", "core.autocrlf=false", "add", "--", ".gitattributes", ...files, ...sources.keys());
  for (const mode of ["true", "false"]) {
    git("-c", "core.autocrlf=" + mode, "checkout-index", "--all", "--prefix=" + mode + "/");
    const read = file => fs.readFileSync(path.join(temp, mode, file));
    for (const [file, bytes] of sources) {
      assert.deepEqual(read(file), bytes, `Checkout changed ${file} with core.autocrlf=${mode}`);
    }
    for (const input of inputs) {
      assert.equal(createHash("sha256").update(read(door + input.path)).digest("hex"),
        input.sha256, `Door manifest mismatch for ${input.path} with core.autocrlf=${mode}`);
    }
    for (const file of files) {
      assert.deepEqual(read(file), fs.readFileSync(path.join(root, file)),
        `Checkout changed ${file} with core.autocrlf=${mode}`);
    }
  }
} finally {
  fs.rmSync(temp, { recursive: true, force: true });
}
console.log("Door project, ARXML, fingerprint inputs and trace fixtures survived both Git checkout modes.");
