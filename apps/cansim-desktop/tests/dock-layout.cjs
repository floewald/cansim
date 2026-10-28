// Presentation preferences are bounded and must not carry run identity.
const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
const assert = require('node:assert/strict'), ts = require('typescript');
const source = fs.readFileSync(path.join(__dirname, '../src/dockLayout.ts'), 'utf8');
const exportsObject = {};
vm.runInNewContext(ts.transpileModule(source, {compilerOptions: {module: ts.ModuleKind.CommonJS}}).outputText, {exports: exportsObject});
const { defaultLayout, parseLayout, movePane, resizePane } = exportsObject;
const styles = fs.readFileSync(path.join(__dirname, '../src/styles.css'), 'utf8');
assert.match(styles, /\.virtual-dock-pane\s*\{[^}]*border:\s*1px solid var\(--wb-border\)/, 'dock panes use the workbench theme border');
const plain = x => JSON.parse(JSON.stringify(x));
const base = defaultLayout();
assert.deepEqual(plain(base.order), ['graphics', 'panel', 'trace']);
assert.deepEqual(plain(movePane(base, 'trace', 'panel').order), ['graphics', 'trace', 'panel']);
assert.deepEqual(plain(movePane(base, 'unknown', 'panel')), plain(base));
assert.equal(resizePane(base, 'panel', 400).sizes.panel, 400);
assert.deepEqual(plain(resizePane(base, 'panel', Infinity)), plain(base));
for (const invalid of ['bad', '{}', ' '.repeat(2049) + JSON.stringify(base), JSON.stringify({...base, order:['panel','panel','trace']}), JSON.stringify({...base, sizes:{...base.sizes, graphics:999999}}), JSON.stringify({...base, token:'secret'})]) {
  assert.deepEqual(plain(parseLayout(invalid)), plain(base));
}
assert.deepEqual(plain(parseLayout(JSON.stringify(base))), plain(base));
