'use strict';
const path = require('node:path');
const childProcess = require('node:child_process');
const fs = require('node:fs/promises');
const {constants} = require('node:fs');

const COMMAND = 'cansim.validateSavedWorkspace';
const OUTPUT_LIMIT = 16 * 1024;
const TIMEOUT_MS = 10000;
const FILE_LIMIT = 16 * 1024;
let latestRequest = 0;

async function readBoundedFile(filename) {
  const initial = await fs.lstat(filename);
  if (!initial.isFile() || initial.isSymbolicLink()) throw new Error('File must be a regular file, not a link.');
  // O_NONBLOCK prevents a raced FIFO replacement from hanging open on Unix.
  // O_NOFOLLOW closes a symlink swap where supported; Windows has no Unix FIFOs.
  const flags = constants.O_RDONLY | (constants.O_NONBLOCK || 0) | (constants.O_NOFOLLOW || 0);
  const file = await fs.open(filename, flags);
  try {
    const stat = await file.stat();
    if (!stat.isFile() || stat.size > FILE_LIMIT) throw new Error('File must be a regular file of at most 16384 bytes.');
    const bytes = Buffer.alloc(FILE_LIMIT + 1);
    let count = 0;
    while (count < bytes.length) {
      const read = await file.read(bytes, count, bytes.length - count, count);
      if (!read.bytesRead) break;
      count += read.bytesRead;
    }
    if (count > FILE_LIMIT) throw new Error('File exceeds 16384 bytes.');
    return bytes.subarray(0, count);
  } finally { await file.close(); }
}

function runCli(executable, args, options = {}) {
  const spawn = options.spawn || childProcess.spawn;
  const max = options.limit ?? OUTPUT_LIMIT;
  const timeoutMs = options.timeoutMs ?? TIMEOUT_MS;
  return new Promise(resolve => {
    let child, timer, escalation, finalTimer, cancelSubscription, settled = false;
    let reason = null, bytes = 0;
    const chunks = [];
    function finish(value) {
      if (settled) return;
      settled = true;
      clearTimeout(timer); clearTimeout(escalation); clearTimeout(finalTimer);
      cancelSubscription?.dispose();
      resolve(value);
    }
    function terminate(why) {
      if (settled || reason) return;
      reason = why;
      try { child.kill('SIGTERM'); } catch (_) { /* report below if no close arrives */ }
      escalation = setTimeout(() => { try { child.kill('SIGKILL'); } catch (_) {} }, 500);
      finalTimer = setTimeout(() => finish({kind:why, text:'Process termination could not be confirmed.'}), 1500);
    }
    try { child = spawn(executable, args, {shell:false, stdio:['ignore','pipe','pipe'], windowsHide:true}); }
    catch (error) { finish({kind:'unavailable', text:String(error.message || error)}); return; }
    function collect(chunk) {
      if (reason || settled) return;
      const data = Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk);
      bytes += data.length;
      if (bytes > max) { terminate('output_limit'); return; }
      chunks.push(data);
    }
    child.stdout.on('data', collect); child.stderr.on('data', collect);
    child.on('error', error => { if (!reason) finish({kind:'unavailable',text:String(error.message || error)}); });
    child.on('close', (code, signal) => {
      if (reason) return finish({kind:reason,text:signal ? `Process exited after ${signal}.` : 'Process exited.'});
      const text = Buffer.concat(chunks).toString('utf8').trim();
      finish(code === 0 ? {kind:'success',text} : {kind:'failure',text:text || `Validator exited with ${signal || code}.`});
    });
    timer = setTimeout(() => terminate('timeout'), timeoutMs);
    if (options.token) {
      if (options.token.isCancellationRequested) terminate('cancelled');
      else cancelSubscription = options.token.onCancellationRequested(() => terminate('cancelled'));
    }
  });
}

async function validate(vscode, runner = runCli, readBytes = readBoundedFile) {
  const request = ++latestRequest;
  if (!vscode.workspace.isTrusted) return vscode.window.showErrorMessage('Cansim validation requires a trusted workspace.');
  const document = vscode.window.activeTextEditor?.document;
  if (!document || document.isUntitled || document.uri.scheme !== 'file' || document.languageId !== 'json' || !document.uri.fsPath.toLowerCase().endsWith('.json')) return vscode.window.showErrorMessage('Open a saved local JSON file to validate.');
  if (document.isDirty) return vscode.window.showErrorMessage('Save the file before validating; Cansim validates the saved file on disk.');
  // Only the explicitly set user value is accepted, never workspace configuration.
  const executable = vscode.workspace.getConfiguration('cansim').inspect('cliPath')?.globalValue;
  if (typeof executable !== 'string' || !path.isAbsolute(executable)) return vscode.window.showErrorMessage('Set cansim.cliPath to an absolute trusted cansim-cli executable path in user settings.');
  const version = document.version;
  const uri = document.uri.toString();
  const current = () => {
    const active = vscode.window.activeTextEditor?.document;
    return request === latestRequest && active === document && active.uri.toString() === uri && active.version === version && !active.isDirty;
  };
  let before;
  try { before = await readBytes(document.uri.fsPath); }
  catch (error) { if (current()) return vscode.window.showErrorMessage(`Cansim: Cannot read saved file: ${String(error.message || error)}`); return; }
  if (!current()) return;
  if (!before.equals(Buffer.from(document.getText(), 'utf8'))) return vscode.window.showErrorMessage('Cansim: Saved file bytes do not match the editor as UTF-8 without BOM. Reopen or save the file before validation.');
  const result = await vscode.window.withProgress({location:vscode.ProgressLocation.Notification,title:'Validating saved virtual workspace',cancellable:true}, (_progress, token) => runner(executable, ['workspace','validate','--input',document.uri.fsPath], {token}));
  if (!current()) return;
  let after;
  try { after = await readBytes(document.uri.fsPath); }
  catch (error) { if (current()) return vscode.window.showErrorMessage(`Cansim: Cannot recheck saved file: ${String(error.message || error)}`); return; }
  if (!current()) return;
  if (!before.equals(after)) return vscode.window.showErrorMessage('Cansim: Saved file changed during validation; result discarded.');
  if (result.kind === 'success') return vscode.window.showInformationMessage(`Cansim: ${result.text || 'Saved virtual workspace is valid.'} Disk matched the editor before and after; concurrent changes could have gone undetected.`);
  const label = {failure:'Validation failed', unavailable:'Validator unavailable', timeout:'Validation timed out', cancelled:'Validation cancelled', output_limit:'Validator output exceeded limit'}[result.kind] || 'Validation unavailable';
  return vscode.window.showErrorMessage(`Cansim: ${label}. ${result.text || ''}`.trim());
}
function activateWith(vscode, context, runner = runCli) { context.subscriptions.push(vscode.commands.registerCommand(COMMAND, () => validate(vscode, runner))); }
function activate(context) { activateWith(require('vscode'), context); }
module.exports = {activate, activateWith, validate, runCli, readBoundedFile};
