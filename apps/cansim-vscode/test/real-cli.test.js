'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {runCli} = require('../src/extension');

const executable = process.env.CANSIM_CLI_TEST_PATH;
test('actual CLI validates saved virtual JSON and rejects invalid data', {skip: !executable && 'Set CANSIM_CLI_TEST_PATH to a built cansim-cli'}, async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cansim-vscode test '));
  try {
    const input = path.join(root, 'saved workspace.json');
    fs.copyFileSync(path.join(__dirname,'../../../examples/motor-workspace/servo.workspace.json'), input);
    let result = await runCli(executable, ['workspace','validate','--input', input]);
    assert.equal(result.kind, 'success', result.text);
    assert.match(result.text, /Valid virtual motor workspace/);
    fs.writeFileSync(input, '{"version":999}');
    result = await runCli(executable, ['workspace','validate','--input', input]);
    assert.equal(result.kind, 'failure');
    assert.ok(result.text, 'native validator explains the failure');
  } finally { fs.rmSync(root, {recursive:true,force:true}); }
});
