const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { execFileSync } = require('node:child_process');
const root = process.cwd();
const inventory = JSON.parse(fs.readFileSync('research/oct13-consolidation/inventory.json', 'utf8'));
const git = (cwd, args) => execFileSync('git', ['-C', cwd, ...args], { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024, windowsHide: true });
const safe = file => /^(packages\/chimera-[^/]+\/|scripts\/|DOCS\/|\.github\/|README\.md$|AGENTS\.md$|CLAUDE\.md$|package\.json$|pnpm-lock\.yaml$|pnpm-workspace\.yaml$|turbo\.json$)/.test(file)
  && !/(?:^|\/)(?:dist|node_modules|evidence|research|\.chimera)(?:\/|$)|\.hermes-tmp\.|(?:^|\/)\.env(?:\.|$)|\.(?:pem|key)$/.test(file);
const normalize = text => text.replaceAll('\r\n', '\n');
const hash = text => crypto.createHash('sha256').update(text ?? '').digest('hex');
const current = file => { try { return normalize(fs.readFileSync(path.join(root, file), 'utf8')); } catch { return null; } };
const collected = inventory.map(tree => ({ ...tree, files: [...new Set([
  ...git(tree.path, ['diff', '--name-only', 'HEAD', '--']).trim().split('\n'),
  ...git(tree.path, ['ls-files', '--others', '--exclude-standard', '--exclude=.worktrees/**', '--exclude=research/**', '-z']).split('\0'),
].filter(file => file && safe(file)))] }));
const specs = [...new Set(collected.flatMap(tree => tree.files.flatMap(file => [`${tree.head}:${file}`, `HEAD:${file}`])))];
const data = execFileSync('git', ['cat-file', '--batch'], { input: specs.join('\n') + '\n', maxBuffer: 64 * 1024 * 1024, windowsHide: true });
const blobs = new Map();
let offset = 0;
for (const spec of specs) {
  const end = data.indexOf(10, offset);
  if (end < 0) throw new Error('Truncated Git batch header');
  const header = data.subarray(offset, end).toString(); offset = end + 1;
  if (header.endsWith(' missing')) { blobs.set(spec, null); continue; }
  const match = header.match(/^[a-f0-9]+ blob (\d+)$/);
  if (!match) throw new Error('Invalid Git batch record');
  const length = Number(match[1]);
  if (offset + length >= data.length) throw new Error('Truncated Git batch body');
  blobs.set(spec, normalize(data.subarray(offset, offset + length).toString('utf8')));
  offset += length + 1;
}
const backupBase = path.join(root, '.git', 'chimera-consolidation');
const previous = fs.existsSync(backupBase) ? fs.readdirSync(backupBase).sort().at(-1) : undefined;
const backup = path.join(backupBase, previous ?? String(Date.now()));
fs.mkdirSync(backup, { recursive: true });
const bundle = path.join(backup, 'before.bundle');
if (!fs.existsSync(bundle)) execFileSync('git', ['bundle', 'create', bundle, '--all'], { stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
const report = [];
for (const [i, tree] of collected.entries()) {
  const dir = path.join(backup, String(i)); fs.mkdirSync(dir, { recursive: true });
  const patch = path.join(dir, 'tracked.patch');
  if (!fs.existsSync(patch)) fs.writeFileSync(patch, git(tree.path, ['diff', '--binary', 'HEAD', '--', ...tree.files]));
  const entries = [];
  for (const file of tree.files) {
    const source = path.join(tree.path, file);
    const base = blobs.get(`${tree.head}:${file}`);
    const head = blobs.get(`HEAD:${file}`);
    const working = current(file);
    let worker; try { worker = normalize(fs.readFileSync(source, 'utf8')); } catch { worker = null; }
    if (base === null && worker !== null) {
      const destination = path.join(dir, 'untracked', file);
      if (!fs.existsSync(destination)) { fs.mkdirSync(path.dirname(destination), { recursive: true }); fs.copyFileSync(source, destination); }
    }
    if (base === worker) continue;
    const classification = i === 0 ? 'root-wip' : worker === working ? 'identical-current' : worker === head ? 'identical-committed' : head === base && working === base ? 'worker-only' : 'divergent-review';
    entries.push({ file, classification, workerHash: hash(worker), rootHash: hash(working), headHash: hash(head), deleted: worker === null });
  }
  report.push({ path: tree.path, branch: tree.branch, head: tree.head, backup: dir, entries });
}
fs.writeFileSync('research/oct13-consolidation/comparison.json', JSON.stringify({ backup, worktrees: report }, null, 2));
console.log(JSON.stringify({ backup, worktrees: report.length, summary: report.map(tree => ({ branch: tree.branch, counts: tree.entries.reduce((counts, entry) => { counts[entry.classification] = (counts[entry.classification] ?? 0) + 1; return counts; }, {}) })) }, null, 2));
