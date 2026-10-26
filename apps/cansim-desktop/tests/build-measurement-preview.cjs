// Writes generated, isolated visual-test artifacts only. Never starts Tauri or
// imports the real desktop bridge. Serve the output directory to inspect it.
const fs = require("node:fs"), path = require("node:path");
const {build} = require("esbuild");
const outdir = process.argv[2];
if (!outdir || !path.isAbsolute(outdir)) throw Error("absolute output directory required");
build({entryPoints:[path.join(__dirname,"measurement-preview.tsx")], bundle:true, outdir, format:"esm", jsx:"automatic",
  plugins:[{name:"no-native-ipc",setup(b) {
    b.onLoad({filter:/[/\\]desktopBridge\.ts$/}, () => ({contents:fs.readFileSync(path.join(__dirname,"fixtures/measurement-preview-bridge.ts"),"utf8"), loader:"ts",resolveDir:path.join(__dirname,"fixtures")}));
  }}],
}).then(() => fs.copyFileSync(path.join(__dirname,"measurement-preview.html"),path.join(outdir,"index.html")))
  .catch(e => {console.error(e);process.exitCode = 1;});
