const { spawnSync } = require('node:child_process');
const path = require('node:path');
const fs = require('node:fs');
const assert = require('node:assert/strict');
const root = path.resolve(__dirname, '../..');
const env = { ...process.env, PATH: path.dirname(process.execPath) + path.delimiter + process.env.PATH };
env.Path = env.PATH;
const runtime = spawnSync('node.exe', ['--version'], { env, encoding: 'utf8' });
assert.equal(runtime.status, 0);
assert.equal(runtime.stdout.trim(), process.version);
console.log(JSON.stringify({ runtime: process.version, inheritedRuntime: runtime.stdout.trim(), task: process.argv[2] }));
const tasks = {
  build: ['build', '--force', '--concurrency=1'],
  static: ['typecheck', 'lint', '--force', '--concurrency=1'],
  test: ['test', '--force', '--concurrency=1', '--', '--pool=forks', '--maxWorkers=1', '--minWorkers=1'],
};
const args = tasks[process.argv[2]];
assert(args, 'Expected build, static, or test');
const started = Date.now();
const result = spawnSync(process.execPath, ['C:/Users/pc/AppData/Roaming/npm/node_modules/pnpm/bin/pnpm.cjs', 'exec', 'turbo', 'run', ...args], {
  cwd: root, env, stdio: 'inherit', timeout: 1800000, windowsHide: true,
});
console.log(JSON.stringify({ task: process.argv[2], exitCode: result.status, elapsedMs: Date.now() - started, error: result.error?.code ?? null }));
if (result.error || result.status !== 0) process.exitCode = 1;
else if (process.argv[2] === 'build') {
  const check = spawnSync(process.execPath, ['scripts/check-build-integrity.mjs'], { cwd: root, env, stdio: 'inherit' });
  process.exitCode = check.status ?? 1;
}
