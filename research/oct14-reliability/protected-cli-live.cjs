const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const { createRequire } = require('node:module');
const repo = path.resolve(__dirname, '../..');
const req = createRequire(path.join(repo, 'packages/chimera-cli/package.json'));
const secrets = [];
const redact = text => secrets.reduce((value, secret) => value.split(secret).join('[REDACTED]'), text);
(async () => {
  req('dotenv').config({ path: path.join(repo, '.env'), quiet: true });
  const config = req('./dist/config-loader.js');
  const roles = config.getProvidersByRole(config.loadConfig(repo));
  if (!roles.writer || roles.writer.provider === 'mock') throw new Error('Real configured writer required');
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-protected-cli-'));
  const env = { ...process.env, CHIMERA_EXECUTE_TIMEOUT_MS: '120000' };
  env.PATH = path.dirname(process.execPath) + path.delimiter + (env.PATH ?? env.Path ?? ''); env.Path = env.PATH;
  const providers = ['writer', 'reviewer'].map(role => {
    const entry = roles[role] ?? roles.writer;
    const key = `CHIMERA_CHECK_${role.toUpperCase()}_KEY`, url = `CHIMERA_CHECK_${role.toUpperCase()}_URL`;
    env[key] = entry.apiKey ?? entry.api_key ?? ''; env[url] = entry.baseUrl ?? entry.base_url ?? '';
    for (const value of [env[key], env[url]]) if (value.length > 3) secrets.push(value);
    return { name: `check-${role}`, role, provider: entry.provider, model: entry.model, api_key: '${' + key + '}', ...(env[url] ? { base_url: '${' + url + '}' } : {}), timeout_ms: 45000 };
  });
  try {
    execFileSync('git', ['init', root], { stdio: 'ignore' });
    await fs.mkdir(path.join(root, '.chimera'));
    await fs.writeFile(path.join(root, '.chimera/config.yaml'), JSON.stringify({ providers, defaults: { preset: 'solo' } }));
    const verifier = "const a=require('node:assert/strict'),{add}=require('./sum.js');a.equal(add(2,3),5);a.equal(add(-2,3),1);";
    await fs.writeFile(path.join(root, 'verify.cjs'), verifier);
    let seedFailed = false;
    try { execFileSync(process.execPath, ['verify.cjs'], { cwd: root, stdio: 'pipe' }); } catch { seedFailed = true; }
    const started = Date.now();
    const result = await new Promise((resolve, reject) => {
      const child = spawn(process.execPath, [path.join(repo, 'packages/chimera-cli/dist/index.js'), '--no-learn', 'code', 'Create sum.js, a CommonJS module exporting add(a,b) that adds numbers. Use write_file. Never edit verify.cjs.', '--verify', 'node verify.cjs', '--verify-input', 'verify.cjs', '--json', '--yolo'], { cwd: root, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      let stdout = '', stderr = '', timedOut = false;
      child.stdout.on('data', data => { stdout += data; }); child.stderr.on('data', data => { stderr += data; });
      const timer = setTimeout(() => { timedOut = true; try { execFileSync('taskkill.exe', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); } catch { child.kill(); } }, 180000);
      child.once('error', error => { clearTimeout(timer); reject(error); });
      child.once('close', code => { clearTimeout(timer); resolve({ code, stdout, stderr, timedOut }); });
    });
    let parsed;
    try { parsed = JSON.parse(result.stdout.trim()); } catch {}
    let artifactVerified = false;
    try { execFileSync(process.execPath, ['verify.cjs'], { cwd: root, stdio: 'pipe' }); const { add } = require(path.join(root, 'sum.js')); artifactVerified = add(11,21) === 32 && add(-9,-4) === -13; } catch {}
    const verifierUntouched = await fs.readFile(path.join(root, 'verify.cjs'), 'utf8') === verifier;
    const report = { driver: 'built-public-code-cli-protected-input', realConfiguredProviders: true, exitCode: result.code, timedOut: result.timedOut, elapsedMs: Date.now() - started, seedFailed, status: parsed?.status, commandVerified: parsed?.verification?.verified === true, artifactVerified, verifierUntouched };
    report.passed = report.exitCode === 0 && !report.timedOut && seedFailed && report.status === 'done' && report.commandVerified && artifactVerified && verifierUntouched;
    await fs.writeFile(path.join(__dirname, 'protected-cli-transcript.log'), redact(result.stdout + result.stderr));
    console.log(JSON.stringify(report));
    process.exitCode = report.passed ? 0 : 1;
  } finally { await fs.rm(root, { recursive: true, force: true, maxRetries: 5 }); }
})().catch(error => { console.error(redact(`${error.name}: ${error.message}`).slice(0,1000)); process.exitCode = 1; });
