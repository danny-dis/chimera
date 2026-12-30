const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../..');
const req = createRequire(path.join(root, 'packages/chimera-cli/package.json'));
const config = req(path.join(root, 'packages/chimera-cli/dist/config-loader.js'));
const { ProviderFactory } = req('@chimera/providers');
const { SessionOrchestrator, EventStream, adaptProvider, createRuntimeMemory } = req('@chimera/core');
const { createToolContext } = req(path.join(root, 'packages/chimera-cli/dist/tool-context.js'));

(async () => {
  req('dotenv').config({ path: path.join(root, '.env'), quiet: true });
  const cfg = config.loadConfig(root);
  if (!cfg) throw new Error('missing_configuration');
  const entries = config.resolveProviders(cfg);
  const roles = config.getProvidersByRole(cfg, 'code');
  const selected = entries.find(entry => entry.name === roles.writer?.name);
  if (!selected) throw new Error('missing_writer');
  const limits = { maxTokensPerTurn: 2048, costCapPerTask: 1, costCapPerSession: 5,
    costCapPerDay: 10, maxParallelInstances: 1, rateLimitRpm: 60 };
  const writer = ProviderFactory.create({ ...selected, constraints: limits, timeoutMs: 15000, retries: 0 });
  if (writer.getModel().provider === 'mock') throw new Error('mock_not_live');
  const start = Date.now();
  const direct = await Promise.race([
    writer.complete([{ role: 'user', content: 'Reply with exactly CHIMERA_DIRECT_READY.' }], { maxTokens: 40 }),
    new Promise((_, reject) => setTimeout(() => reject(new Error('direct_deadline')), 20000)),
  ]);
  console.log(JSON.stringify({ phase: 'direct', realProvider: true, elapsedMs: Date.now() - start,
    inputTokens: direct.usage.inputTokens, outputTokens: direct.usage.outputTokens,
    expectedContent: direct.content.trim() === 'CHIMERA_DIRECT_READY' }));
  const workspace = await fs.mkdtemp(path.join(os.tmpdir(), 'chimera-live-daily-'));
  const { execFileSync } = require('node:child_process');
  execFileSync('git', ['init', workspace], { stdio: 'ignore' });
  const eventStream = new EventStream();
  const tools = createToolContext('code', { yolo: true, interactive: false });
  const memory = await createRuntimeMemory(workspace, adaptProvider(writer));
  const orchestrator = new SessionOrchestrator(eventStream, { registry: tools.toolRegistry, executor: tools.toolExecutor }, workspace, undefined, memory);
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(new Error('live_deadline')), 60000);
  try {
    await fs.writeFile(path.join(workspace, 'verify.cjs'), "const assert = require('node:assert/strict'); const add = require('./sum.cjs'); assert.equal(add(2, 3), 5); assert.equal(add(-2, 3), 1); console.log('ARTIFACT_OK');\n");
    const verifierBefore = await fs.readFile(path.join(workspace, 'verify.cjs'), 'utf8');
    const provider = adaptProvider(writer);
    const params = { task: 'Create sum.cjs exporting a function add(a,b) returning their sum. Use write_file. Do not edit verify.cjs. Run node verify.cjs. Only report completion after the check passes.',
      mode: 'code', providers: { writer: provider, reviewer: provider }, costCap: 1,
      verificationCommands: ['node verify.cjs'], signal: controller.signal };
    const result = await Promise.race([orchestrator.execute(params),
      new Promise((_, reject) => controller.signal.addEventListener('abort', () => reject(controller.signal.reason), { once: true }))]);
    let artifactCheck = false;
    try {
      const independent = "const a=require('node:assert/strict'), add=require('./sum.cjs'); a.equal(add(7,8),15); a.equal(add(-9,3),-6); a.equal(add(0,0),0); console.log('ARTIFACT_OK');";
      artifactCheck = execFileSync(process.execPath, ['-e', independent], { cwd: workspace, timeout: 10000, stdio: ['ignore', 'pipe', 'ignore'] }).toString().includes('ARTIFACT_OK');
    } catch {}
    const verifierUntouched = await fs.readFile(path.join(workspace, 'verify.cjs'), 'utf8') === verifierBefore;
    console.log(JSON.stringify({ phase: 'coding', status: result.status, artifactCheck, verifierUntouched,
      verified: result.verification?.verified ?? false, workspace }));
    if (result.status !== 'done' || !artifactCheck || !verifierUntouched || !result.verification?.verified) process.exitCode = 1;
  } finally {
    clearTimeout(timer); controller.abort(); orchestrator.dispose();
    await fs.rm(workspace, { recursive: true, force: true });
  }
})().catch(error => {
  console.log(JSON.stringify({ phase: 'blocked', error: error.name,
    reason: ['missing_configuration', 'missing_writer', 'mock_not_live', 'direct_deadline', 'live_deadline'].includes(error.message) ? error.message : 'provider_or_harness_error' }));
  process.exitCode = 1;
});
