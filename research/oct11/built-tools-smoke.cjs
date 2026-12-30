const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { ToolRegistry, ToolExecutor, runShellCommandTool, writeFileTool } = require('../../packages/chimera-tools/dist/index.js');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-built-tools-'));
const sibling = root + '-sibling'; fs.mkdirSync(sibling);
const oldSentinel = process.env.CHIMERA_SMOKE_PRIVATE_SENTINEL;
process.env.CHIMERA_SMOKE_PRIVATE_SENTINEL = 'must-not-be-inherited';
(async () => {
  try {
    const registry = new ToolRegistry();
    registry.register(runShellCommandTool); registry.register(writeFileTool);
    const executor = new ToolExecutor(registry, (_name, params) => params.overwrite === true ? 'deny' : 'allow');
    const ctx = { workspaceRoot: root, sessionId: 'built-smoke', eventStream: { append() {} } };
    fs.writeFileSync(path.join(root, 'child.cjs'), "if(process.env.CHIMERA_SMOKE_PRIVATE_SENTINEL)throw Error('sentinel leak');if(!(process.env.PATH||process.env.Path))throw Error('PATH missing');console.log('CHILD_OK');\n");
    const child = await executor.execute('run_shell_command', { command: 'node child.cjs' }, ctx);
    assert.equal(child.success, true, child.error);
    assert.equal(child.data.exitCode, 0, child.data.stderr);
    assert.match(child.data.stdout, /CHILD_OK/);
    const escaped = await executor.execute('run_shell_command', { command: 'node --version', cwd: sibling }, ctx);
    assert.equal(escaped.success, false);
    assert.match(escaped.error, /escapes workspace/);
    const first = await executor.execute('write_file', { path: 'retained.txt', content: 'original' }, ctx);
    assert.equal(first.success, true, first.error);
    const denied = await executor.execute('write_file', { path: 'retained.txt', content: 'unauthorized replacement' }, ctx);
    assert.equal(denied.success, false);
    assert.equal(fs.readFileSync(path.join(root, 'retained.txt'), 'utf8'), 'original');
    console.log(JSON.stringify({ status: 'PASS', checks: ['built public exports', 'real child startup', 'environment isolation', 'sibling cwd denied', 'overwrite retry denied without data loss'] }));
  } finally {
    if (oldSentinel === undefined) delete process.env.CHIMERA_SMOKE_PRIVATE_SENTINEL;
    else process.env.CHIMERA_SMOKE_PRIVATE_SENTINEL = oldSentinel;
    fs.rmSync(root, { recursive: true, force: true });
    fs.rmSync(sibling, { recursive: true, force: true });
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
