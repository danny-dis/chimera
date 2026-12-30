const assert = require('node:assert/strict');
const Module = require('node:module');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { runShellCommandTool } = require('../packages/chimera-tools/dist/tools/shell.js');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-shell-lightweight-'));
const original = Module._load;
let loadedFullLsp = false;
Module._load = function(name, ...rest) {
  if (name === '@chimera/lsp') { loadedFullLsp = true; throw new Error('Full LSP package loaded for shell ownership'); }
  return original.call(this, name, ...rest);
};
(async () => {
  const result = await runShellCommandTool.execute({ command: 'echo LIGHTWEIGHT_OWNERSHIP_OK', timeout: 10000 }, { workspaceRoot: root });
  assert.equal(loadedFullLsp, false, 'Shell ownership must not initialize the LSP service');
  assert.equal(result.exitCode, 0, result.stderr);
  assert.equal(result.stdout.trim(), 'LIGHTWEIGHT_OWNERSHIP_OK');
  console.log(JSON.stringify({ loadedFullLsp, result }));
})().catch(error => { console.error(error); process.exitCode = 1; }).finally(() => { Module._load = original; fs.rmSync(root, { recursive: true, force: true, maxRetries: 5 }); });
