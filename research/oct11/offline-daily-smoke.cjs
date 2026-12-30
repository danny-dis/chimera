const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const { SessionOrchestrator, EventStream } = req('@chimera/core');
const { createToolContext } = req(path.join(root, 'packages/chimera-cli/dist/tool-context.js'));
const usage = { inputTokens: 1, outputTokens: 1 };
const writer = { complete: async () => ({ content: JSON.stringify({ response: 'COMPLETE', confidence: 0.9 }), usage }) };
const reviewer = { complete: async () => ({ content: JSON.stringify({ verdict: 'PASS', confidence: 0.9, findings: [] }), usage }) };

(async () => {
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-offline-acceptance-'));
  const stream = new EventStream();
  const tools = createToolContext('code', { yolo: true, interactive: false });
  assert(tools.toolRegistry.has('run_shell_command'));
  const orch = new SessionOrchestrator(stream, { registry: tools.toolRegistry, executor: tools.toolExecutor }, workspace);
  const context = signal => ({ workspaceRoot: workspace, eventStream: stream, sessionId: 'acceptance', mode: 'code', signal });
  try {
    const results = {};
    await fs.writeFile(path.join(workspace, 'pass.cjs'), "console.log('CHECK_OK');\n");
    await fs.writeFile(path.join(workspace, 'fail.cjs'), 'process.exit(1);\n');
    const positive = await tools.toolExecutor.execute('run_shell_command', { command: 'node pass.cjs' }, context());
    assert(positive.success); assert.equal(positive.data.exitCode, 0); assert(positive.data.stdout.includes('CHECK_OK'));
    results.positiveShell = true;
    await fs.writeFile(path.join(workspace, 'wait.cjs'), "const fs=require('node:fs'),cp=require('node:child_process'); const child=cp.spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{stdio:'ignore'}); fs.writeFileSync('ready.json',JSON.stringify({parent:process.pid,child:child.pid})); setInterval(()=>{},1000);\n");
    const kill = new AbortController();
    const running = tools.toolExecutor.execute('run_shell_command', { command: 'node wait.cjs', timeout: 20000 }, context(kill.signal));
    let owned;
    try {
      const deadline = Date.now() + 15000;
      while (Date.now() < deadline) {
        try { owned = JSON.parse(await fs.readFile(path.join(workspace, 'ready.json'), 'utf8')); break; } catch {}
        await new Promise(resolve => setTimeout(resolve, 50));
      }
      assert(owned?.parent && owned?.child, 'owned parent/child ready marker missing');
      kill.abort();
      const cancelledTool = await running;
      assert.equal(cancelledTool.data.exitCode, -1);
      assert.match(cancelledTool.data.stderr, /cancelled/i);
      for (const pid of [owned.parent, owned.child]) assert.throws(() => process.kill(pid, 0), /ESRCH/);
      results.ownedShellCancellation = true;
    } finally {
      kill.abort(); await running;
      if (owned) for (const pid of [owned.child, owned.parent]) {
        try { process.kill(pid, 0); require('node:child_process').spawnSync('taskkill.exe', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore' }); } catch {}
      }
    }
    const readonly = createToolContext('review', { yolo: true, interactive: false });
    const denial = await readonly.toolExecutor.execute('write_file', { path: 'denied.txt', content: 'must not land' }, { ...context(), mode: 'review' });
    assert.equal(denial.success, false);
    await assert.rejects(fs.access(path.join(workspace, 'denied.txt'))); results.denial = true;
    const failed = await orch.execute({ task: 'implement feature', mode: 'code', providers: { writer, reviewer }, verificationCommands: ['node fail.cjs'] });
    assert.notEqual(failed.status, 'done'); assert.equal(failed.verification.verified, false); results.failedCheck = true;
    const aborted = new AbortController(); aborted.abort();
    const cancelled = await orch.execute({ task: 'implement feature', mode: 'code', providers: { writer, reviewer }, signal: aborted.signal, verificationCommands: ['node pass.cjs'] });
    assert.notEqual(cancelled.status, 'done'); results.preAborted = true;
    const recovery = await orch.execute({ task: 'implement feature', mode: 'code', providers: { writer, reviewer }, verificationCommands: ['node pass.cjs'] });
    assert.equal(recovery.status, 'done'); assert.equal(recovery.verification.verified, true); results.recovery = true;
    console.log(JSON.stringify({ offlineOnly: true, results }));
  } finally {
    orch.dispose(); await fs.rm(workspace, { recursive: true, force: true });
  }
})().catch(error => { console.error(error.message); process.exitCode = 1; });
