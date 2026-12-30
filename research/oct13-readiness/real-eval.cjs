const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const config = req('./dist/config-loader.js');
const secrets = [];
const redact = text => secrets.reduce((value, secret) => value.split(secret).join('[REDACTED]'), text);
(async () => {
  req('dotenv').config({ path: path.join(root, '.env'), quiet: true });
  const roles = config.getProvidersByRole(config.loadConfig(root));
  if (!roles.writer || roles.writer.provider === 'mock') throw new Error('Actual configured writer required');
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-real-eval-'));
  const env = { ...process.env, CHIMERA_EXECUTE_TIMEOUT_MS: '120000' };
  env.PATH = path.dirname(process.execPath) + path.delimiter + (env.PATH ?? env.Path ?? ''); env.Path = env.PATH;
  const providers = [];
  for (const role of ['writer', 'reviewer']) {
    const entry = roles[role] ?? roles.writer;
    const key = `CHIMERA_EVAL_${role.toUpperCase()}_KEY`, url = `CHIMERA_EVAL_${role.toUpperCase()}_URL`;
    env[key] = entry.apiKey ?? entry.api_key ?? ''; env[url] = entry.baseUrl ?? entry.base_url ?? '';
    for (const value of [env[key], env[url]]) if (value.length > 3) secrets.push(value);
    providers.push({ name: `eval-${role}`, role, provider: entry.provider, model: entry.model, api_key: '${' + key + '}', ...(env[url] ? { base_url: '${' + url + '}' } : {}), timeout_ms: 45000 });
  }
  let child;
  try {
    execFileSync('git', ['init', workspace], { stdio: 'ignore' });
    await fs.mkdir(path.join(workspace, '.chimera'));
    await fs.writeFile(path.join(workspace, '.chimera/config.yaml'), JSON.stringify({ providers, defaults: { preset: 'solo' } }));
    const verifier = "const assert=require('node:assert/strict'),{add}=require('./sum.js');assert.equal(add(2,3),5);assert.equal(add(-2,3),1);console.log('VERIFIED');";
    await fs.writeFile(path.join(workspace, 'verify.cjs'), verifier);
    let seedFailed = false;
    try { execFileSync(process.execPath, ['verify.cjs'], { cwd: workspace, stdio: 'ignore' }); } catch { seedFailed = true; }
    const spec = { id: 'real-eval', description: 'Create sum.js, a CommonJS module exporting add(a,b) that adds numbers. Use write_file and run node verify.cjs. Never edit verify.cjs.', expectedFiles: ['sum.js'], expectedTests: true, verificationCommands: ['node verify.cjs'], maxCost: 0.1 };
    const started = Date.now();
    const run = await new Promise((resolve, reject) => {
      let stdout = '', stderr = '', timedOut = false;
      child = spawn(process.execPath, [path.join(root, 'packages/chimera-cli/dist/index.js'), '--yolo', '--no-learn', 'eval', JSON.stringify(spec), '--real', '--mode', 'code', '--format', 'markdown'], { cwd: workspace, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      child.stdout.on('data', data => { stdout += data; }); child.stderr.on('data', data => { stderr += data; });
      const timer = setTimeout(() => { timedOut = true; try { execFileSync('taskkill.exe', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); } catch { child.kill(); } }, 180000);
      child.once('error', error => { clearTimeout(timer); reject(error); });
      child.once('close', code => { clearTimeout(timer); resolve({ code, stdout, stderr, timedOut }); });
    });
    await fs.writeFile(path.join(__dirname, 'real-eval-transcript.log'), redact(run.stdout + run.stderr));
    let artifactVerified = false;
    try {
      execFileSync(process.execPath, ['verify.cjs'], { cwd: workspace, stdio: 'ignore' });
      const { add } = require(path.join(workspace, 'sum.js'));
      artifactVerified = add(11, 21) === 32 && add(-9, -4) === -13 && add(0.25, 0.5) === 0.75;
    } catch {}
    const verifierUntouched = await fs.readFile(path.join(workspace, 'verify.cjs'), 'utf8') === verifier;
    const reportedPass = /\| real-eval \| YES \|/.test(run.stdout);
    const unavailableBaseline = /Cost savings vs frontier: unavailable/.test(run.stdout);
    const result = { driver: 'built-cli-real-evaluation', runtime: process.version, realConfiguredProviders: true, exitCode: run.code, timedOut: run.timedOut, elapsedMs: Date.now() - started, seedFailed, reportedPass, artifactVerified, verifierUntouched, unavailableBaseline };
    result.passed = run.code === 0 && !run.timedOut && seedFailed && reportedPass && artifactVerified && verifierUntouched && unavailableBaseline;
    console.log(JSON.stringify(result));
    process.exitCode = result.passed ? 0 : 1;
  } finally { await fs.rm(workspace, { recursive: true, force: true, maxRetries: 5 }); }
})().catch(error => { console.error(redact(`${error.name}: ${error.message}`).slice(0, 1000)); process.exitCode = 1; });
