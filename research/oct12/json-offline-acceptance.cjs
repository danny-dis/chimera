const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const cli = path.resolve(__dirname, '../../packages/chimera-cli/dist/index.js');
const results = [];
for (const mode of ['ask', 'plan', 'review']) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-json-offline-'));
  try {
    const home = path.join(root, 'home');
    fs.mkdirSync(home);
    const env = {};
    for (const [key, value] of Object.entries(process.env)) {
      if (/^(systemroot|windir|comspec|pathext|path|temp|tmp|processor_architecture|number_of_processors)$/i.test(key)) env[key] = value;
    }
    Object.assign(env, { HOME: home, USERPROFILE: home, APPDATA: home, LOCALAPPDATA: home, NONINTERACTIVE: '1', NO_COLOR: '1' });
    const run = spawnSync(process.execPath, [cli, '--verbose', '--no-learn', mode, 'Hello', '--json'], { cwd: root, env, encoding: 'utf8', timeout: 30000, maxBuffer: 8 * 1024 * 1024 });
    assert.equal(run.error, undefined, `${mode}: subprocess failed`);
    assert.equal(run.status, 0, `${mode}: exit ${run.status}`);
    const result = JSON.parse(run.stdout);
    assert.ok(result.status, `${mode}: result status missing`);
    assert.equal(run.stdout.trim().split('\n').length, 1, `${mode}: stdout was contaminated`);
    assert.match(run.stderr, /offline|mock/i, `${mode}: offline provider warning path not exercised`);
    assert.match(run.stderr, /\[event\]/, `${mode}: verbose event path not exercised`);
    results.push({ mode, exitCode: run.status, status: result.status, cleanJson: true, offlineWarningOnStderr: true, verboseEventsOnStderr: true });
  } finally { fs.rmSync(root, { recursive: true, force: true }); }
}
console.log(JSON.stringify(results));
