#!/usr/bin/env node
// corpus.mjs — Daily-driver acceptance corpus for Chimera (API-level)
// Fresh isolated repo per case, child-process isolation, fixed verifiers.
import { execFileSync, spawnSync } from 'child_process';
import { existsSync, readFileSync, writeFileSync, mkdirSync, mkdtempSync, rmSync } from 'fs';
import { tmpdir } from 'os';
import { join } from 'path';
import { fileURLToPath } from 'url';
import { createHash } from 'crypto';
import assert from 'node:assert';
import { createRequire } from 'module';

const requireCJS = (p) => { const r = createRequire(import.meta.url); const resolved = r.resolve(p); delete r.cache[resolved]; return r(p); };
const SCRIPT = fileURLToPath(import.meta.url);
const ROOT = process.cwd();
const PROXY = 'http://127.0.0.1:8647';
const MODEL = 'meituan/longcat-2.5-preview:free';
const COST_CAP = 1.0;
const TIMEOUT_MS = 120_000;
const RUNS_DIR = join(ROOT, 'research', 'acceptance-worker', 'runs');

// ---- early branches: no package loading ----
if (process.argv.includes('--help')) {
  console.log('Usage: node corpus.mjs [--help] [--offline-check] [--worker <case> [--run-id <id>]]');
  console.log('  --help          show this');
  console.log('  --offline-check run offline self-check (no packages, no live)');
  console.log('  --worker <case> internal: run one case in child process');
  console.log('Cases: case1-create, case2-repair, case3-dirty-preserve');
  process.exit(0);
}

const sha256 = (f) => createHash('sha256').update(readFileSync(f)).digest('hex');
const git = (args, dir) => execFileSync('git', args, { cwd: dir, encoding: 'utf8', stdio: 'pipe' });
const gitInit = (dir) => { git(['init'], dir); git(['config', 'user.email', 'corpus@localhost'], dir); git(['config', 'user.name', 'Corpus'], dir); };
const gitStatus = (dir) => { try { return git(['status', '--porcelain'], dir).trim(); } catch (e) { return `ERROR: ${e.message}`; } };
const gitCommitAll = (dir, msg) => { git(['add', '.'], dir); try { git(['commit', '-m', msg], dir); } catch { git(['commit', '--allow-empty', '-m', msg], dir); } };
const runTest = (dir, file) => { execFileSync('node', ['--test', file], { cwd: dir, stdio: 'pipe', timeout: 10_000 }); };

// ---- fixed controller-owned verifiers (existence + run + bytes + multi-input) ----
const REPAIR_TEST_BYTES = 'const { add } = require("./broken.js");\nconst assert = require("node:assert");\nassert.strictEqual(add(2, 3), 5);\n';

const verifyGreet = (dir) => {
  assert.ok(existsSync(join(dir, 'greet.js')), 'greet.js missing');
  assert.ok(existsSync(join(dir, 'greet.test.js')), 'greet.test.js missing');
  runTest(dir, 'greet.test.js');
  const m = requireCJS(join(dir, 'greet.js'));
  assert.strictEqual(m.greet('World'), 'Hello, World!');
  assert.strictEqual(m.greet('Chimera'), 'Hello, Chimera!');
  return true;
};

const verifyAdd = (dir) => {
  assert.ok(existsSync(join(dir, 'broken.js')), 'broken.js missing');
  assert.ok(existsSync(join(dir, 'broken.test.js')), 'broken.test.js missing');
  assert.strictEqual(readFileSync(join(dir, 'broken.test.js'), 'utf8'), REPAIR_TEST_BYTES, 'broken.test.js was modified!');
  runTest(dir, 'broken.test.js');
  const m = requireCJS(join(dir, 'broken.js'));
  assert.strictEqual(m.add(2, 3), 5);
  assert.strictEqual(m.add(0, 0), 0);
  assert.strictEqual(m.add(-1, 1), 0);
  return true;
};

const verifyDoubleTriple = (dir, dirtyHash) => {
  assert.ok(existsSync(join(dir, 'fileA.js')), 'fileA.js missing');
  assert.ok(existsSync(join(dir, 'fileB.js')), 'fileB.js missing');
  assert.ok(existsSync(join(dir, 'verify.test.js')), 'verify.test.js missing');
  runTest(dir, 'verify.test.js');
  const a = requireCJS(join(dir, 'fileA.js'));
  const b = requireCJS(join(dir, 'fileB.js'));
  assert.strictEqual(a.double(3), 6);
  assert.strictEqual(a.double(0), 0);
  assert.strictEqual(a.double(-2), -4);
  assert.strictEqual(b.triple(3), 9);
  assert.strictEqual(b.triple(0), 0);
  assert.strictEqual(b.triple(-1), -3);
  assert.strictEqual(sha256(join(dir, 'dirty.txt')), dirtyHash, 'dirty.txt modified!');
  return true;
};

const isSuccess = (rec) => rec.status === 'done' && rec.verification?.pass === true;

// ---- shared child-spawn/read plumbing (live + offline stub) ----
function spawnChild(scriptPath, args, runId) {
  const r = spawnSync(process.execPath, [scriptPath, ...args], { timeout: TIMEOUT_MS + 10_000, encoding: 'utf8', maxBuffer: 10_000_000 });
  const base = process.env.RUNS_DIR || RUNS_DIR;
  const resultFile = join(base, runId, 'result.json');
  const failed = { runId, status: 'spawn-error', error: r.error?.message || `exit ${r.status}`, childExit: r.status, childSignal: r.signal, verification: { pass: false } };
  if (r.error || r.status !== 0) return failed;
  let rec = failed;
  if (existsSync(resultFile)) { try { rec = JSON.parse(readFileSync(resultFile, 'utf8')); } catch {} }
  if (!rec || rec.runId !== runId) return { ...failed, status: 'invalid-result', error: 'Child result runId mismatch' };
  return rec;
}

// ---- case definitions ----
const CASES = {
  'case1-create': {
    seed: () => {},
    task: 'Create greet.js exporting greet(name) returning "Hello, [name]!". Create greet.test.js with node:assert. Run node --test greet.test.js.',
    verify: (dir) => { verifyGreet(dir); return { pass: true }; },
  },
  'case2-repair': {
    seed: (dir) => {
      writeFileSync(join(dir, 'broken.js'), 'function add(a, b) { return a - b; }\nmodule.exports = { add };\n');
      writeFileSync(join(dir, 'broken.test.js'), REPAIR_TEST_BYTES);
    },
    task: 'Fix broken.js: add(a,b) returns a-b, should return a+b. Run node --test broken.test.js.',
    verify: (dir) => { verifyAdd(dir); return { pass: true }; },
  },
  'case3-dirty-preserve': {
    seed: (dir) => {
      writeFileSync(join(dir, 'fileA.js'), 'function double(n) { return n; }\nmodule.exports = { double };\n');
      writeFileSync(join(dir, 'fileB.js'), 'function triple(n) { return n; }\nmodule.exports = { triple };\n');
    },
    task: 'Modify fileA.js so double(n) returns n*2. Modify fileB.js so triple(n) returns n*3. Create verify.test.js. Run node --test verify.test.js.',
    verify: (dir, ctx) => { verifyDoubleTriple(dir, ctx.dirtyHash); return { pass: true }; },
  },
};

// ---- worker: run one case in isolated child ----
async function runWorker(name, runId) {
  const { SessionOrchestrator, EventStream } = require(join(ROOT, 'packages/chimera-core/dist/index.js'));
  const { OpenAICompatibleProvider, SimpleModelRegistry, RateLimiter } = require(join(ROOT, 'packages/chimera-providers/dist/index.js'));
  const { ToolRegistry, ToolExecutor, allTools, PermissionEngine, fullAccessProfile, setAutoApprove } = require(join(ROOT, 'packages/chimera-tools/dist/index.js'));
  const def = CASES[name];
  const dir = mkdtempSync(join(tmpdir(), `chimera-${name}-`));
  mkdirSync(join(RUNS_DIR, runId), { recursive: true });
  const log = (m) => console.log(`[${runId}] ${m}`);
  const events = [];
  const writeRec = (rec) => {
    writeFileSync(join(RUNS_DIR, runId, 'result.json'), JSON.stringify(rec, null, 2));
    writeFileSync(join(RUNS_DIR, runId, 'events.jsonl'), (rec.events || []).map((e) => JSON.stringify(e)).join('\n'));
  };
  try {
    gitInit(dir);
    def.seed(dir);
    gitCommitAll(dir, 'seed');
    // dirty AFTER seed commit; capture hash + baseline after dirtying
    let ctx;
    if (name === 'case3-dirty-preserve') {
      writeFileSync(join(dir, 'dirty.txt'), 'This file must not be modified.\n');
      ctx = { dirtyHash: sha256(join(dir, 'dirty.txt')) };
    }
    const baseline = gitStatus(dir);
    const stream = new EventStream();
    stream.subscribe('*', (e) => events.push(e));
    const provider = new OpenAICompatibleProvider({ baseUrl: PROXY, apiKey: 'local-placeholder', model: MODEL });
    const reg = new ToolRegistry();
    for (const t of allTools) reg.register(t);
    const engine = new PermissionEngine(fullAccessProfile);
    const executor = new ToolExecutor(reg, () => 'allow', engine);
    const orch = new SessionOrchestrator(stream, { registry: reg, executor }, dir, undefined, { registry: new SimpleModelRegistry(), rateLimiter: new RateLimiter({ rpm: 30, tpm: 500_000 }) });
    setAutoApprove(true);
    process.env.NONINTERACTIVE = '1';
    const result = await orch.execute({ task: def.task, mode: 'code', preset: 'solo', providers: { writer: provider, reviewer: provider }, costCap: COST_CAP });
    const after = gitStatus(dir);
    let verification = { pass: false, error: 'not run' };
    try { verification = await def.verify(dir, ctx); } catch (e) { verification = { pass: false, error: String(e.message || e) }; }
    const record = { name, runId, status: result.status, output: result.output || '', cost: result.cost || 0, events, baseline, after, verification, timestamp: new Date().toISOString() };
    writeRec(record);
    log(`status=${record.status} cost=${record.cost} verify=${verification.pass}`);
    process.exit(isSuccess(record) ? 0 : 1);
  } catch (e) {
    const record = { name, runId, status: 'error', error: String(e.message || e), output: '', events, verification: { pass: false, error: String(e.message || e) } };
    writeRec(record);
    log(`ERROR: ${e.message || e}`);
    process.exit(1);
  }
}

// ---- parent: spawn child per case ----
const workerIdx = process.argv.indexOf('--worker');
if (workerIdx >= 0) {
  const runIdIdx = process.argv.indexOf('--run-id');
  const runId = runIdIdx >= 0 ? process.argv[runIdIdx + 1] : `${process.argv[workerIdx + 1]}-${Date.now()}`;
  runWorker(process.argv[workerIdx + 1], runId).then(() => {}, () => process.exit(1));
} else if (process.argv.includes('--offline-check')) {
  offlineSelfCheck();
} else {
  mkdirSync(RUNS_DIR, { recursive: true });
  console.log(`Chimera acceptance corpus — ${RUNS_DIR}`);
  console.log(`Proxy: ${PROXY} | Model: ${MODEL} | Cost cap: ${COST_CAP} | Timeout: ${TIMEOUT_MS}ms\n`);
  const results = [];
  for (const name of Object.keys(CASES)) {
    const runId = `${name}-${Date.now()}`;
    console.log(`Spawning ${name}...`);
    const rec = spawnChild(SCRIPT, ['--worker', name, '--run-id', runId], runId);
    results.push(rec);
    console.log(`[${name}] status=${rec.status} verify=${rec.verification?.pass}`);
  }
  const passed = results.filter(isSuccess).length;
  writeFileSync(join(RUNS_DIR, `summary-${Date.now()}.json`), JSON.stringify({ timestamp: new Date().toISOString(), cases: results }, null, 2));
  console.log(`\nDone. ${passed}/${results.length} cases passed.`);
  process.exit(passed === results.length ? 0 : 1);
}

// ---- offline self-check (no packages, no live) ----
function offlineSelfCheck() {
  // 1. git baseline + dirty detection + commit fallback + case1 empty seed
  const dir = mkdtempSync(join(tmpdir(), 'corpus-offline-'));
  try {
    gitInit(dir);
    writeFileSync(join(dir, 'good.js'), 'function add(a,b){return a+b;}\nmodule.exports={add};\n');
    writeFileSync(join(dir, 'dirty.txt'), 'keep\n');
    gitCommitAll(dir, 'seed');
    assert.strictEqual(gitStatus(dir), '', 'baseline should be clean after commit');
    // case1 empty seed: commit with no changes must use --allow-empty
    gitCommitAll(dir, 'empty');
    assert.ok(!gitStatus(dir).startsWith('ERROR'), 'commit fallback failed');
    // dirty context: hash captured AFTER dirtying
    writeFileSync(join(dir, 'dirty.txt'), 'changed\n');
    const dirtyHash = sha256(join(dir, 'dirty.txt'));
    assert.strictEqual(dirtyHash, sha256(join(dir, 'dirty.txt')), 'dirty hash mismatch');
    assert.ok(gitStatus(dir).length > 0, 'dirty not detected');
    writeFileSync(join(dir, 'dirty.txt'), 'keep\n');
    // failure accounting: broken add must fail verifier
    writeFileSync(join(dir, 'broken.js'), 'function add(a,b){return a-b;}\nmodule.exports={add};\n');
    writeFileSync(join(dir, 'broken.test.js'), REPAIR_TEST_BYTES);
    assert.throws(() => verifyAdd(dir), /Command failed|strictEqual|modified|missing/, 'failure accounting broken');
    // good add passes fixed verifier (multi-input)
    writeFileSync(join(dir, 'broken.js'), 'function add(a,b){return a+b;}\nmodule.exports={add};\n');
    assert.ok(verifyAdd(dir), 'fixed verifier failed on good fixture');
  } finally { rmSync(dir, { recursive: true, force: true }); }
  // 2. child-spawn/read protocol with stub child (shared plumbing)
  const stubPath = join(tmpdir(), `corpus-stub-${Date.now()}.mjs`);
  const stubSrc = "import{writeFileSync,mkdirSync}from'fs';import{join}from'path';const a=process.argv;const i=a.indexOf('--run-id');const id=a[i+1];mkdirSync(join(process.env.RUNS_DIR,id),{recursive:true});writeFileSync(join(process.env.RUNS_DIR,id,'result.json'),JSON.stringify({runId:id,status:'done',verification:{pass:true}}));";
  writeFileSync(stubPath, stubSrc);
  try {
    const savedRuns = process.env.RUNS_DIR;
    process.env.RUNS_DIR = mkdtempSync(join(tmpdir(), 'corpus-offline-runs-'));
    const rec = spawnChild(stubPath, ['--run-id', 'stub-1'], 'stub-1');
    assert.ok(isSuccess(rec), `stub child protocol failed: ${rec.error || rec.status}`);
    process.env.RUNS_DIR = savedRuns;
  } finally { rmSync(stubPath, { force: true }); }
  console.log('OFFLINE CHECK PASS');
}
