// The ordinary native launch must use the reviewed engineering workbench.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const root = path.join(__dirname, '..');
const config = JSON.parse(fs.readFileSync(path.join(root, 'src-tauri/tauri.conf.json')));
assert.equal(config.app.windows[0].url, 'workbench-reset.html');
assert.equal(config.app.windows[0].dragDropEnabled, false, 'native file-drop interception must not swallow pane gestures');
assert.ok(fs.existsSync(path.join(root, config.app.windows[0].url)));
const legacy = JSON.parse(fs.readFileSync(path.join(root, 'tauri.legacy.conf.json')));
assert.equal(legacy.app.windows[0].url, 'index.html', 'retain explicit access to tools awaiting migration');
assert.notEqual(config.identifier, legacy.identifier, 'legacy and normal workspace storage remain separate');
console.log('Default workbench and explicit legacy entry passed.');
