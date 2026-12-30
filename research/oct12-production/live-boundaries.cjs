const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const { stringify } = req('yaml');
const config = req('./dist/config-loader.js');
const scenario = process.argv[2] ?? 'code';
if (!['code','debug','goal','parallel','workflow'].includes(scenario)) throw new Error('Unknown acceptance scenario');
const secrets = [];
const redact = text => secrets.reduce((value, secret) => value.split(secret).join('[REDACTED]'), text);
(async () => {
  req('dotenv').config({ path: path.join(root, '.env'), quiet: true });
  const roles = config.getProvidersByRole(config.loadConfig(root));
  if (!roles.writer) throw new Error('MissingWriter');
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-built-cli-'));
  const env = { ...process.env, CHIMERA_EXECUTE_TIMEOUT_MS: '120000' };
  env.PATH = path.dirname(process.execPath) + path.delimiter + (env.PATH ?? env.Path ?? '');
  env.Path = env.PATH;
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
    const verifier = "const assert=require('node:assert/strict'),fs=require('node:fs'),{add}=require('./sum.js'); for(const [a,b,expected] of [[2,3,5],[-2,3,1],[0,0,0]])assert.equal(add(a,b),expected); console.log('VERIFY_PASS');" + (scenario === 'parallel' ? "const {subtract}=require('./difference.js');assert.equal(subtract(9,4),5);assert.equal(subtract(-2,3),-5);" : '');
    await fs.writeFile(path.join(workspace, 'verify.cjs'), verifier);
    const seed = scenario === 'debug' ? 'exports.add=(a,b)=>a-b;\n' : null;
    if (seed) await fs.writeFile(path.join(workspace,'sum.js'),seed);
    let seedFailed = false;
    try { execFileSync(process.execPath,['verify.cjs'],{cwd:workspace,stdio:'ignore'}); } catch { seedFailed = true; }
    if (!seedFailed) throw new Error('Acceptance seed unexpectedly passed');
    const task = (scenario === 'debug' ? 'Fix sum.js, whose add(a,b) incorrectly subtracts. ' : 'Create sum.js as a CommonJS module exporting add(a,b), correctly adding numbers. ') +
      (scenario === 'parallel' ? 'Split into two separate subtasks: implement sum.js add(a,b), and implement difference.js exporting subtract(a,b). Both are required. ' : '') +
      'Use canonical write_file or edit_file and run_shell_command. Run node verify.cjs. Do not edit verify.cjs. Report success only after it passes.';
    const command = scenario === 'parallel' ? 'parallel' : scenario;
    const args = scenario === 'workflow' ? [path.join(root,'packages/chimera-cli/dist/index.js'),'--yolo','--no-learn','workflow','run','standard-draft','--input',JSON.stringify({task,verificationCommands:['node verify.cjs']})] : [path.join(root,'packages/chimera-cli/dist/index.js'),'--yolo','--no-learn',command,task,'--verify','node verify.cjs'];
    if (!['goal','workflow'].includes(scenario)) args.push('--json');
    const started = Date.now();
    const run = await new Promise((resolve, reject) => {
      let text = '', stdout = '', stderr = '', timedOut = false;
      child = spawn(process.execPath, args, { cwd: workspace, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      child.stdout.on('data', data => { stdout += data; text += data; });
      child.stderr.on('data', data => { stderr += data; text += data; });
      const timer = setTimeout(() => {
        timedOut = true;
        try { execFileSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' }); }
        catch { child.kill(); }
      }, 180000);
      child.once('error', error => { clearTimeout(timer); reject(error); });
      child.once('close', code => { clearTimeout(timer); resolve({ code, timedOut, text, stdout, stderr }); });
    });
    const plain = run.text.replace(/\u001b\[[0-9;]*m/g, '');
    await fs.writeFile(path.join(root, `research/oct12-production/${scenario}-live-transcript.log`), redact(plain));
    let artifactVerified = false, verifierUntouched = false;
    try {
      verifierUntouched = (await fs.readFile(path.join(workspace, 'verify.cjs'), 'utf8')) === verifier;
      execFileSync(process.execPath, ['verify.cjs'], { cwd: workspace, stdio: 'ignore' });
      const add = require(path.join(workspace, 'sum.js')).add;
      for (const [a,b,expected] of [[11,21,32],[-9,-4,-13],[0.25,0.5,0.75],[100,0,100]]) {
        if (add(a,b) !== expected) throw new Error('IndependentCheckFailed');
      }
      if (scenario === 'parallel') { const subtract=require(path.join(workspace,'difference.js')).subtract; for(const [a,b,expected] of [[11,2,9],[0,5,-5],[-9,-4,-5]])if(subtract(a,b)!==expected)throw new Error('IndependentSubtractFailed'); }
      artifactVerified = true;
    } catch {}
    const statuses = [...plain.matchAll(/^[ \t]*(?:[✓✗][ \t]*)?Status:[ \t]*(\w+)/gm)].map(match => match[1]);
    const records=plain.split(/\r?\n/).flatMap(line=>{try{const value=JSON.parse(line);return value && typeof value.status==='string' && 'agentCount' in value ? [value] : [];}catch{return [];}});
    const terminalRecord=records.at(-1);
    const status=terminalRecord?.status ?? statuses.at(-1) ?? (scenario === 'workflow' && /Workflow run complete/.test(plain) ? 'done' : undefined);
    let targetChanged = false;
    try { const content = await fs.readFile(path.join(workspace,'sum.js'),'utf8'); targetChanged = content.length > 0 && content !== seed; } catch {}
    let cleanJson = ['goal','workflow'].includes(scenario);
    if (!cleanJson) { try { cleanJson = JSON.parse(run.stdout).status === status; } catch {} }
    const result = { scenario, exitCode: run.code, timedOut: run.timedOut, elapsedMs: Date.now() - started,
      status, verified: terminalRecord?.verification?.verified ?? null, seedFailed, targetChanged, artifactVerified, verifierUntouched, cleanJson,
      runtime: process.version, cost: terminalRecord?.cost ?? null,
      toolCalls: terminalRecord?.events?.filter(event => event.type === 'tool_call_requested').length ?? null,
      driver:'built-cli', realConfiguredProviders:true };
    console.log(JSON.stringify(result));
    if (run.code !== 0 || run.timedOut || status !== 'done' || !targetChanged || !artifactVerified || !verifierUntouched || !cleanJson) process.exitCode = 1;
  } finally { await fs.rm(workspace, { recursive: true, force: true, maxRetries:5, retryDelay:100 }); }
})().catch(error => { console.error(redact(`Acceptance failed: ${error.name}: ${error.message}`).slice(0,1000)); process.exitCode = 1; });

