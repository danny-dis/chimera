const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawn, execFileSync } = require('node:child_process');
const root = path.resolve(__dirname, '../..');
const out = path.join(__dirname, 'verification');
fs.mkdirSync(out, { recursive: true });
const node = process.execPath;
const env = { ...process.env, PATH: path.dirname(node) + path.delimiter + (process.env.PATH ?? process.env.Path ?? '') };
env.Path = env.PATH;
const git = args => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
const sources = [...new Set([
  ...git(['diff', '--name-only']).split(/\r?\n/),
  ...git(['ls-files', '--others', '--exclude-standard', 'packages']).split(/\r?\n/),
].filter(file => file && /\.(?:ts|cjs|mjs|json)$/.test(file) && !file.includes('.hermes-tmp') && !file.includes('/evidence/') && !/windows-job-(?:host|native)\.cjs$/.test(file)))].sort();
const digest = () => crypto.createHash('sha256').update(sources.map(file => file + '\0' + fs.readFileSync(path.join(root, file))).join('\0')).digest('hex');
const steps = [
  ['workspace-build-static', ['node_modules/turbo/bin/turbo', 'run', 'build', 'typecheck', 'lint', '--force', '--concurrency=1', '--continue']],
  ['workspace-tests', ['node_modules/turbo/bin/turbo', 'run', 'test', '--force', '--concurrency=1', '--continue', '--', '--pool=forks', '--maxWorkers=1', '--minWorkers=1']],
  ['clean-consumer', ['node_modules/pnpm/bin/pnpm.cjs', 'smoke:package']],
  ['offline-json', ['research/oct12/json-offline-acceptance.cjs']],
  ['fault-resume', ['research/oct12-production/fault-and-resume-acceptance.cjs']],
  ...['code', 'debug', 'parallel', 'goal', 'workflow'].map(mode => ['live-' + mode, ['research/oct12-production/live-boundaries.cjs', mode]]),
];
(async () => {
  // Use the installed pnpm CLI location rather than assuming it is a root dependency.
  const pnpm = execFileSync('where.exe', ['pnpm'], { encoding: 'utf8' }).trim().split(/\r?\n/).find(file => /pnpm(?:\.cmd)?$/i.test(file));
  if (!pnpm) throw new Error('Installed pnpm not found');
  const pnpmCli = path.join(path.dirname(pnpm), 'node_modules/pnpm/bin/pnpm.cjs');
  if (!fs.existsSync(pnpmCli)) throw new Error('Installed pnpm CLI not found');
  steps.find(([name]) => name === 'clean-consumer')[1][0] = pnpmCli;
  const receipts = { started: new Date().toISOString(), runtime: process.version, revision: git(['rev-parse', 'HEAD']), sourceDigest: digest(), sources, results: [] };
  const save = () => fs.writeFileSync(path.join(out, 'receipts.json'), JSON.stringify(receipts, null, 2));
  save();
  for (const [name, args] of steps) {
    const log = path.join(out, name + '.log');
    const stream = fs.createWriteStream(log);
    const started = Date.now();
    const result = await new Promise(resolve => {
      const child = spawn(node, args, { cwd: root, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      child.stdout.pipe(stream, { end: false }); child.stderr.pipe(stream, { end: false });
      let error;
      child.once('error', value => { error = value.code ?? value.name; });
      child.once('close', (code, signal) => stream.end(() => resolve({ code, signal, error })));
    });
    receipts.results.push({ name, command: [node, ...args], ...result, elapsedMs: Date.now() - started, log });
    save();
    console.log(JSON.stringify(receipts.results.at(-1)));
    if (result.code !== 0 && name === 'workspace-build-static') break;
  }
  receipts.completed = new Date().toISOString();
  receipts.finalSourceDigest = digest();
  receipts.unchanged = receipts.sourceDigest === receipts.finalSourceDigest;
  receipts.complete = receipts.results.length === steps.length;
  receipts.passed = receipts.complete && receipts.unchanged && receipts.results.every(result => result.code === 0 && !result.signal && !result.error);
  save();
  process.exitCode = receipts.passed ? 0 : 1;
})().catch(error => { console.error(error.code ?? error.name); process.exitCode = 1; });
