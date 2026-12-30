const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawnSync } = require('node:child_process');
const repo = path.resolve(__dirname, '../..');
const prefix = path.dirname(process.execPath);
const env = { ...process.env, PATH: `${prefix};${process.env.PATH}`, Path: `${prefix};${process.env.Path || process.env.PATH}` };
const driver = 'research/oct13-consolidation/run-pnpm.cjs';
function snapshot() {
  const hash = crypto.createHash('sha256');
  const visit = dir => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort((a,b) => a.name.localeCompare(b.name))) {
      if (['node_modules', 'dist', '.git', '.chimera', '.turbo'].includes(entry.name)) continue;
      const file = path.join(dir, entry.name);
      if (entry.isDirectory()) visit(file);
      else if (entry.isFile()) { hash.update(path.relative(repo,file)); hash.update(fs.readFileSync(file)); }
    }
  };
  for (const entry of fs.readdirSync(path.join(repo, 'packages'), { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    const dir = path.join(repo, 'packages', entry.name);
    if (fs.existsSync(path.join(dir, 'src'))) visit(path.join(dir, 'src'));
    for (const name of ['package.json','tsconfig.json','README.md']) if (fs.existsSync(path.join(dir,name))) { hash.update(path.relative(repo,path.join(dir,name))); hash.update(fs.readFileSync(path.join(dir,name))); }
  }
  return hash.digest('hex');
}
const stages = [
  ['workspace-static-build-protected', [driver, 'exec', 'turbo', 'run', 'build', 'typecheck', 'lint', '--concurrency=1', '--continue']],
  ['workspace-tests-protected', [driver, 'exec', 'turbo', 'run', 'test', '--concurrency=1', '--continue', '--', '--pool=forks', '--maxWorkers=1', '--minWorkers=1']],
  ['lazy-startup-protected', ['scripts/test-cli-lazy-startup.cjs']],
  ['offline-protected', ['research/oct12/json-offline-acceptance.cjs']],
  ['clean-consumer-protected', [driver, 'run', 'smoke:package']],
  ['public-live-protected', ['research/oct14-reliability/protected-cli-live.cjs']],
];
const before = snapshot();
const receipt = { sourceDigest: before, startedAt: new Date().toISOString(), stages: [], completed: false, passed: false };
const manifest = path.join(__dirname, 'protected-acceptance-receipts.json');
const save = () => fs.writeFileSync(manifest, JSON.stringify(receipt,null,2));
save();
for (const [name,args] of stages) {
  if (snapshot() !== before) { receipt.blocker = 'Source changed during acceptance'; break; }
  const log = path.join(__dirname, name+'.log');
  const fd = fs.openSync(log,'w');
  const started = Date.now();
  console.log(JSON.stringify({ stage: name, state: 'started' }));
  const result = spawnSync(process.execPath,args,{ cwd:repo,env,stdio:['ignore',fd,fd] });
  fs.closeSync(fd);
  receipt.stages.push({ name, command:[process.execPath,...args], exitCode:result.status, elapsedMs:Date.now()-started, log:path.relative(repo,log).replace(/\\/g,'/'), ...(result.error ? { error:result.error.message } : {}) });
  save();
  console.log(JSON.stringify({ stage:name,exitCode:result.status }));
  if (result.error || result.status !== 0) break;
}
receipt.finishedAt = new Date().toISOString();
receipt.sourceUnchanged = snapshot() === before;
receipt.completed = receipt.stages.length === stages.length;
receipt.passed = receipt.completed && receipt.sourceUnchanged && receipt.stages.every(stage => stage.exitCode === 0);
save();
console.log(JSON.stringify({ completed:receipt.completed,passed:receipt.passed,stages:receipt.stages.length,sourceUnchanged:receipt.sourceUnchanged }));
process.exitCode = receipt.passed ? 0 : 1;
