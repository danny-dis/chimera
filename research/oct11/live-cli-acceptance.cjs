const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const { stringify } = req('yaml');
const config = req('./dist/config-loader.js');
const secrets = [];
const redact = text => secrets.reduce((value, secret) => value.split(secret).join('[REDACTED]'), text);
(async () => {
  req('dotenv').config({ path: path.join(root, '.env'), quiet: true });
  const roles = config.getProvidersByRole(config.loadConfig(root));
  if (!roles.writer) throw new Error('MissingWriter');
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-built-cli-'));
  const env = { ...process.env, CHIMERA_EXECUTE_TIMEOUT_MS: '120000' };
  const providers = [];
  for (const role of ['writer', 'reviewer', 'challenger']) {
    const entry = roles[role];
    if (!entry || entry.provider === 'mock') continue;
    const key = `CHIMERA_ACCEPTANCE_${role.toUpperCase()}_KEY`;
    const url = `CHIMERA_ACCEPTANCE_${role.toUpperCase()}_URL`;
    env[key] = entry.apiKey ?? entry.api_key ?? ''; env[url] = entry.baseUrl ?? entry.base_url ?? '';
    for (const value of [env[key], env[url]]) if (value.length > 3) secrets.push(value);
    providers.push({ name: `acceptance-${role}`, role, provider: entry.provider, model: entry.model,
      ...(env[url] ? { base_url: '${' + url + '}' } : {}),
      api_key: '${' + key + '}', timeout_ms: 45000, constraints: entry.constraints ? {
        max_tokens_per_turn: entry.constraints.maxTokensPerTurn ?? entry.constraints.max_tokens_per_turn,
        cost_cap_per_task: entry.constraints.costCapPerTask ?? entry.constraints.cost_cap_per_task,
        cost_cap_per_session: entry.constraints.costCapPerSession ?? entry.constraints.cost_cap_per_session,
        cost_cap_per_day: entry.constraints.costCapPerDay ?? entry.constraints.cost_cap_per_day,
        max_parallel_instances: entry.constraints.maxParallelInstances ?? entry.constraints.max_parallel_instances,
        rate_limit_rpm: entry.constraints.rateLimitRpm ?? entry.constraints.rate_limit_rpm,
      } : undefined });
  }
  let child;
  try {
    execFileSync('git', ['init', workspace], { stdio: 'ignore' });
    await fs.mkdir(path.join(workspace, '.chimera'), { recursive: true });
    await fs.writeFile(path.join(workspace, '.chimera/config.yaml'), stringify({ providers, defaults: { preset: 'solo' } }));
    const verifier = "const assert=require('node:assert/strict'),{add}=require('./sum.js'); for(const [a,b,expected] of [[2,3,5],[-2,3,1],[0,0,0]])assert.equal(add(a,b),expected); console.log('VERIFY_PASS');";
    await fs.writeFile(path.join(workspace, 'verify.cjs'), verifier);
    const task = 'Create sum.js as a CommonJS module exporting add(a,b), correctly adding numbers. Use canonical write_file and run_shell_command. Run node verify.cjs. Do not edit verify.cjs. Report success only after it passes.';
    const args = [path.join(root, 'packages/chimera-cli/dist/index.js'), '--yolo', '--no-learn', 'goal', task, '--verify', 'node verify.cjs'];
    const started = Date.now();
    const run = await new Promise((resolve, reject) => {
      let text = '', timedOut = false;
      child = spawn(process.execPath, args, { cwd: workspace, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      child.stdout.on('data', data => text += data); child.stderr.on('data', data => text += data);
      const timer = setTimeout(() => {
        timedOut = true;
        try { execFileSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); }
        catch { child.kill(); }
      }, 180000);
      child.once('error', error => { clearTimeout(timer); reject(error); });
      child.once('close', code => { clearTimeout(timer); resolve({ code, timedOut, text }); });
    });
    const plain = run.text.replace(/\u001b\[[0-9;]*m/g, '');
    await fs.writeFile(path.join(root, 'research/oct11/live-cli-transcript.log'), redact(plain));
    let artifactVerified = false, verifierUntouched = false;
    try {
      verifierUntouched = (await fs.readFile(path.join(workspace, 'verify.cjs'), 'utf8')) === verifier;
      execFileSync(process.execPath, ['verify.cjs'], { cwd: workspace, stdio: 'ignore' });
      const add = require(path.join(workspace, 'sum.js')).add;
      for (const [a,b,expected] of [[11,21,32],[-9,-4,-13],[0.25,0.5,0.75],[100,0,100]]) {
        if (add(a,b) !== expected) throw new Error('IndependentCheckFailed');
      }
      artifactVerified = true;
    } catch {}
    const statuses = [...plain.matchAll(/^[ \t]*(?:[✓✗][ \t]*)?Status:[ \t]*(\w+)/gm)].map(match => match[1]);
    const result = { exitCode: run.code, timedOut: run.timedOut, elapsedMs: Date.now() - started,
      statuses, artifactVerified, verifierUntouched, driver: 'built-cli' };
    console.log(JSON.stringify(result));
    if (run.code !== 0 || run.timedOut || !artifactVerified || !verifierUntouched) process.exitCode = 1;
  } finally { await fs.rm(workspace, { recursive: true, force: true }); }
})().catch(error => { console.error(`Acceptance failed: ${error.name}`); process.exitCode = 1; });
