const assert = require('node:assert/strict');
const { EventEmitter } = require('node:events');
const { PassThrough } = require('node:stream');
const childProcess = require('node:child_process');
const Module = require('node:module');
const { runShellCommandTool } = require('../packages/chimera-tools/dist/tools/shell.js');
const { MAX_OUTPUT_SIZE } = require('../packages/chimera-tools/dist/tool-schema.js');
const originalSpawn = childProcess.spawn, originalLoad = Module._load;
(async () => {
  let scenario, spawned = 0;
  const controller = new AbortController();
  Module._load = function(name, ...args) {
    if (scenario === 'abort' && name === '@chimera/lsp/dist/windows-owned-process.js') controller.abort();
    return originalLoad.call(this, name, ...args);
  };
  childProcess.spawn = () => {
    spawned++;
    const child = Object.assign(new EventEmitter(), { pid: 99999999, stdout: new PassThrough(), stderr: new PassThrough(),
      kill: () => { queueMicrotask(() => child.emit('close', null, 'SIGKILL')); return true; } });
    queueMicrotask(() => {
      if (scenario === 'missing') { child.emit('error', new Error('spawn missing-command ENOENT')); child.emit('close', -1, null); }
      else if (scenario === 'buffer') child.stdout.end(Buffer.alloc(MAX_OUTPUT_SIZE + 1, 'x'));
      else if (scenario === 'signal') child.emit('close', null, 'SIGTERM');
      else { child.stdout.end('OK\n'); child.emit('close', 0, null); }
    });
    return child;
  };
  for (const failure of ['missing', 'buffer', 'signal']) {
    scenario = failure;
    const result = await runShellCommandTool.execute({ command: 'echo CONTROLLED', timeout: 1000 }, { workspaceRoot: process.cwd() });
    assert.notEqual(result.exitCode, 0, JSON.stringify({ failure, result }));
    assert.ok(result.stderr, 'Failure must carry a useful diagnostic');
  }
  scenario = 'success';
  const ok = await runShellCommandTool.execute({ command: 'echo CONTROLLED', timeout: 1000 }, { workspaceRoot: process.cwd() });
  assert.equal(ok.exitCode, 0); assert.equal(ok.stdout, 'OK');
  scenario = 'abort'; const before = spawned;
  if (process.platform === 'win32') {
    const cancelled = await runShellCommandTool.execute({ command: 'echo CONTROLLED', timeout: 1000 }, { workspaceRoot: process.cwd(), signal: controller.signal });
    assert.notEqual(cancelled.exitCode, 0); assert.match(cancelled.stderr, /cancel/i);
  } else {
    controller.abort();
    await assert.rejects(runShellCommandTool.execute({ command: 'echo CONTROLLED', timeout: 1000 }, { workspaceRoot: process.cwd(), signal: controller.signal }), /cancel/i);
  }
  assert.equal(spawned, before, 'Cancellation during dependency loading must prevent spawn');
  console.log(JSON.stringify({ controlled: true, failedResultsRejected: 3, positiveSuccess: true, startupCancellation: true }));
})().catch(error => { console.error(error); process.exitCode = 1; }).finally(() => { childProcess.spawn = originalSpawn; Module._load = originalLoad; });
