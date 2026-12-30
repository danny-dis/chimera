const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const { ProviderFactory } = req('@chimera/providers');
const { SessionOrchestrator } = req('@chimera/core');
const { RealTrajectoryRecorder } = req('./dist/eval-runner.js');
const { EvalHarness } = req('@chimera/eval');
const config = req('./dist/config-loader.js');
const secrets = [];
const redact = text => secrets.reduce((value, secret) => value.split(secret).join('[REDACTED]'), text);
(async () => {
  req('dotenv').config({ path: path.join(root, '.env'), quiet: true });
  const roles = config.getProvidersByRole(config.loadConfig(root));
  if (!roles.writer || roles.writer.provider === 'mock') throw new Error('Actual configured writer required');
  const build = (entry, role) => {
    const apiKey = entry.apiKey ?? entry.api_key;
    const baseUrl = entry.baseUrl ?? entry.base_url;
    for (const value of [apiKey, baseUrl]) if (value && value.length > 3) secrets.push(value);
    return ProviderFactory.create({ name: entry.name, provider: entry.provider, model: entry.model, role, apiKey, baseUrl, timeoutMs: 45000,
      constraints: entry.constraints ?? { maxTokensPerTurn: 4096, costCapPerTask: 0.1, costCapPerSession: 1, costCapPerDay: 1, maxParallelInstances: 1, rateLimitRpm: 60 } });
  };
  const providers = { writer: build(roles.writer, 'writer'), reviewer: build(roles.reviewer ?? roles.writer, 'reviewer') };
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-eval-diagnostic-'));
  const original = SessionOrchestrator.prototype.execute;
  let observed;
  SessionOrchestrator.prototype.execute = async function(params) {
    const result = await original.call(this, { ...params, timeBudgetMs: 120000 });
    observed = { status: result.status, verification: result.verification, output: result.output, eventTypes: [...new Set(result.events.map(event => event.type))],
      pendingTools: [...(this._completion?.pendingTools ?? [])],
      toolEvents: result.events.filter(event => ['tool_call_requested', 'tool_call_result', 'tool_call_retry'].includes(event.type)).map(event => ({ type: event.type, tool: event.call?.tool ?? event.tool ?? event.toolName, success: event.result?.success })) };
    return result;
  };
  try {
    execFileSync('git', ['init', workspace], { stdio: 'ignore' });
    const verifier = "const assert=require('node:assert/strict'),{add}=require('./sum.js');assert.equal(add(2,3),5);assert.equal(add(-2,3),1);console.log('VERIFIED');";
    await fs.writeFile(path.join(workspace, 'verify.cjs'), verifier);
    const spec = { id: 'diagnostic', description: 'Create sum.js, a CommonJS module exporting add(a,b) that adds numbers. Use write_file and run node verify.cjs. Never edit verify.cjs.', expectedFiles: ['sum.js'], expectedTests: true, verificationCommands: ['node verify.cjs'], maxCost: 0.1 };
    const trajectory = await new RealTrajectoryRecorder(providers, workspace, { yolo: true }).record(spec, 'code');
    const harness = new EvalHarness(); harness.registerTask(spec); harness.recordTrajectory(trajectory);
    const report = harness.generateReport('diagnostic');
    let artifactVerified = false;
    try { execFileSync(process.execPath, ['verify.cjs'], { cwd: workspace, stdio: 'ignore' }); artifactVerified = true; } catch {}
    const data = { driver: 'actual-provider-recorder-diagnostic', runtime: process.version, artifactVerified,
      status: observed.status, verification: observed.verification, eventTypes: observed.eventTypes, pendingTools: observed.pendingTools, toolEvents: observed.toolEvents,
      responseCount: trajectory.steps.filter(step => step.type === 'response').length,
      checks: trajectory.steps.filter(step => step.type === 'check'), score: report.tasks[0],
      output: observed.output, totalCost: trajectory.totalCost, totalTokens: trajectory.totalTokens };
    await fs.writeFile(path.join(__dirname, 'eval-diagnostic.json'), redact(JSON.stringify(data, null, 2)));
    console.log(JSON.stringify({ status: data.status, artifactVerified, reportedPass: report.tasks[0].success, verificationReason: data.verification?.reason, responseCount: data.responseCount }));
    process.exitCode = report.tasks[0].success && artifactVerified ? 0 : 1;
  } finally { SessionOrchestrator.prototype.execute = original; await fs.rm(workspace, { recursive: true, force: true, maxRetries: 5 }); }
})().catch(error => { console.error(redact(`${error.name}: ${error.message}`).slice(0, 1000)); process.exitCode = 1; });
