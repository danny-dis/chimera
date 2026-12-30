const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-offline-diag-'));
try {
  const home = path.join(root, 'home'); fs.mkdirSync(home);
  const env = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (/^(systemroot|windir|comspec|pathext|path|temp|tmp|processor_architecture|number_of_processors)$/i.test(key)) env[key] = value;
  }
  Object.assign(env, { HOME: home, USERPROFILE: home, APPDATA: home, LOCALAPPDATA: home, NONINTERACTIVE: '1', NO_COLOR: '1' });
  const start = Date.now();
  const cli = path.resolve('packages/chimera-cli/dist/index.js');
  const instrumentation = path.resolve('research/oct13-consolidation/bootstrap-timing.cjs');
  const run = spawnSync(process.execPath, ['--require', instrumentation, cli, '--verbose', '--no-learn', 'ask', 'Hello', '--json'], { cwd: root, env, encoding: 'utf8', timeout: Number(process.argv[2] ?? 30000), maxBuffer: 8 * 1024 * 1024 });
  console.log(JSON.stringify({ elapsedMs: Date.now() - start, exitCode: run.status, signal: run.signal, errorCode: run.error?.code, stdout: run.stdout, stderr: run.stderr }));
  process.exitCode = run.error || run.status !== 0 ? 1 : 0;
} finally { fs.rmSync(root, { recursive: true, force: true }); }
