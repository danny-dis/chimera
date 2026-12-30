const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const Module = require('node:module');
const ts = require('../../node_modules/typescript');
const { ToolRegistry, ToolExecutor, runShellCommandTool } = require('../../packages/chimera-tools/dist/index.js');
const source = path.resolve(__dirname, '../../.worktrees/daily-core/packages/chimera-core/src/services/verification-controller.ts');
const filename = path.resolve(__dirname, '../../packages/chimera-core/dist/services/verification-controller.js');
const mod = new Module(filename, module); mod.filename = filename; mod.paths = Module._nodeModulePaths(path.dirname(filename));
mod._compile(ts.transpileModule(fs.readFileSync(source, 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS, esModuleInterop: true } }).outputText, filename);
const { VerificationController } = mod.exports;
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-real-verification-'));
(async () => {
  try {
    const registry = new ToolRegistry(); registry.register(runShellCommandTool);
    const executor = new ToolExecutor(registry, () => 'allow');
    const verifier = new VerificationController();
    fs.writeFileSync(path.join(root, 'check.cjs'), "console.log('CHECK_OK');\n");
    const request = { runId: 'real-shell-pass', commands: ['node check.cjs'], registry, executor, workspaceRoot: root, mode: 'code' };
    const passed = await verifier.runCommandChecks(request);
    assert.equal(passed.verified, true, passed.reason);
    assert.equal(passed.bundle.summary.passed, 1);
    const denied = await verifier.runCommandChecks({ ...request, runId: 'real-shell-deny', executor: new ToolExecutor(registry, () => 'deny') });
    assert.equal(denied.verified, false); assert.match(denied.reason, /failed or was denied/);
    fs.writeFileSync(path.join(root, 'mutate.cjs'), "require('node:fs').writeFileSync('changed.ts','export const changed = true;');\n");
    const stale = await verifier.runCommandChecks({ ...request, runId: 'real-shell-stale', commands: ['node mutate.cjs'] });
    assert.equal(stale.verified, false); assert.match(stale.reason, /stale/);
    console.log(JSON.stringify({ status: 'PASS', scope: 'worktree verifier source plus root built real tool executor', checks: ['canonical shell succeeds', 'permission denial blocks verification', 'stale artifact rejected'] }));
  } finally { fs.rmSync(root, { recursive: true, force: true }); }
})().catch(error => { console.error(error); process.exitCode = 1; });
