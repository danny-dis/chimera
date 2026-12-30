const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const Module = require('node:module');
const { runShellCommandTool } = require('../packages/chimera-tools/dist/tools/shell.js');
const { MAX_OUTPUT_SIZE } = require('../packages/chimera-tools/dist/tool-schema.js');
const original = Module._load;
Module._load = function(name, ...rest) {
  if (name === 'execa') throw new Error('Shell execution must not load Execa');
  return original.call(this, name, ...rest);
};
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-shell-native-'));
(async () => {
  fs.writeFileSync(path.join(root, 'positive.cjs'), "console.log('NATIVE_OK');console.error('STDERR_OK');");
  fs.writeFileSync(path.join(root, 'exit.cjs'), 'process.exitCode=7;');
  fs.writeFileSync(path.join(root, 'buffer.cjs'), `process.stdout.write('x'.repeat(${MAX_OUTPUT_SIZE + 10000}));setInterval(()=>{},1000);`);
  const execute = file => runShellCommandTool.execute({ command: `"${process.execPath}" ${file}`, timeout: 10000 }, { workspaceRoot: root });
  const positive = await execute('positive.cjs');
  assert.equal(positive.exitCode, 0, positive.stderr);
  assert.equal(positive.stdout, 'NATIVE_OK'); assert.equal(positive.stderr, 'STDERR_OK');
  const { spawnCaptured } = require('../packages/chimera-tools/dist/sandbox/captured-process.js');
  const missingProcess = await spawnCaptured('chimera_missing_executable_998877', [], { cwd: root }, 1024, () => {}).result;
  assert.equal(missingProcess.failed, true); assert.match(missingProcess.shortMessage, /ENOENT/);
  const nonzero = await execute('exit.cjs'); assert.equal(nonzero.exitCode, 7);
  const missing = await runShellCommandTool.execute({ command: 'chimera_missing_command_998877', timeout: 10000 }, { workspaceRoot: root });
  assert.notEqual(missing.exitCode, 0); assert.ok(missing.stderr);
  const capped = await execute('buffer.cjs');
  assert.notEqual(capped.exitCode, 0); assert.match(capped.stderr, /maxBuffer/i);
  assert.ok(Buffer.byteLength(capped.stdout) <= MAX_OUTPUT_SIZE + 100);
  console.log(JSON.stringify({ nativeShell: true, positive: true, nonzeroExit: true, missingCommand: true, boundedOutput: true }));
})().catch(error => { console.error(error); process.exitCode = 1; }).finally(async () => {
  Module._load = original;
  await fs.promises.rm(root, { recursive: true, force: true, maxRetries: 5 });
});
