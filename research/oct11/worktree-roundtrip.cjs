const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { execFileSync } = require('node:child_process');
const Module = require('node:module');
const ts = require('../../node_modules/typescript');
const source = path.resolve(__dirname, '../../.worktrees/daily-parallel/packages/chimera-core/src/agent/worktree-isolation.ts');
const compiled = ts.transpileModule(fs.readFileSync(source, 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } });
const mod = new Module(source, module); mod._compile(compiled.outputText, source);
const { WorktreeIsolation } = mod.exports;
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-roundtrip-'));
const repo = path.join(tmp, 'repo'); fs.mkdirSync(repo);
const git = (...args) => execFileSync('git', args, { cwd: repo, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 30000 }).trim();
(async () => {
  const start = Date.now();
  try {
    git('init', '-b', 'main'); git('config', 'core.autocrlf', 'false'); git('config', 'user.name', 'Chimera Test'); git('config', 'user.email', 'test@example.test');
    fs.writeFileSync(path.join(repo, 'base.txt'), 'base\n'); git('add', 'base.txt'); git('commit', '-m', 'base');
    const isolation = new WorktreeIsolation(repo);
    const first = await isolation.createIsolatedWorktree('task-1');
    const second = await isolation.createIsolatedWorktree('task-10');
    assert.notEqual(first.branch, second.branch);
    fs.writeFileSync(path.join(first.worktreePath, 'new.txt'), 'retained\n');
    assert.equal(fs.existsSync(path.join(repo, 'new.txt')), false);
    const result = await isolation.mergeBranch(first);
    assert.equal(result.success, true, result.conflict);
    assert.equal(fs.readFileSync(path.join(repo, 'new.txt'), 'utf8'), 'retained\n');
    await isolation.cleanupWorktree(first, false); await isolation.cleanupWorktree(second, false);
    console.log(JSON.stringify({ status: 'PASS', elapsedMs: Date.now() - start, checks: ['distinct branches', 'isolated output', 'new file merge', 'cleanup'] }));
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
})().catch(e => { console.error(e); process.exitCode = 1; });
