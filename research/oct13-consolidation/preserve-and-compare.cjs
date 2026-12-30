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
const show = (cwd, ref, file) => { try { return normalize(git(cwd, ['show', `${ref}:${file}`])); } catch { return null; } };
const current = file => { try { return normalize(fs.readFileSync(path.join(root, file), 'utf8')); } catch { return null; } };
const backup = path.join(root, '.git', 'chimera-consolidation', String(Date.now()));
fs.mkdirSync(backup, { recursive: true });
execFileSync('git', ['bundle', 'create', path.join(backup, 'before.bundle'), '--all'], { stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
const report = [];
for (const [i, tree] of inventory.entries()) {
  const files = [...new Set([
    ...git(tree.path, ['diff', '--name-only', 'HEAD', '--']).trim().split('\n'),
    ...git(tree.path, ['ls-files', '--others', '--exclude-standard', '--exclude=.worktrees/**', '--exclude=research/**', '-z']).split('\0'),
  ].filter(file => file && safe(file)))];
  const dir = path.join(backup, String(i)); fs.mkdirSync(dir);
  fs.writeFileSync(path.join(dir, 'tracked.patch'), git(tree.path, ['diff', '--binary', 'HEAD', '--', ...files]));
  const entries = [];
  for (const file of files) {
    const source = path.join(tree.path, file);
    const base = show(tree.path, 'HEAD', file);
    const head = show(root, 'HEAD', file);
    const working = current(file);
    let worker; try { worker = normalize(fs.readFileSync(source, 'utf8')); } catch { worker = null; }
    if (base === null && worker !== null) {
      const destination = path.join(dir, 'untracked', file); fs.mkdirSync(path.dirname(destination), { recursive: true }); fs.copyFileSync(source, destination);
    }
    if (base === worker) continue;
    const classification = i === 0 ? 'root-wip' : worker === working ? 'identical-current' : worker === head ? 'identical-committed' : head === base && working === base ? 'worker-only' : 'divergent-review';
    entries.push({ file, classification, workerHash: hash(worker), rootHash: hash(working), headHash: hash(head), deleted: worker === null });
  }
  report.push({ path: tree.path, branch: tree.branch, head: tree.head, backup: dir, entries });
}
fs.writeFileSync('research/oct13-consolidation/comparison.json', JSON.stringify({ backup, worktrees: report }, null, 2));
console.log(JSON.stringify({ backup, worktrees: report.length, summary: report.map(tree => ({ branch: tree.branch, counts: tree.entries.reduce((counts, entry) => { counts[entry.classification] = (counts[entry.classification] ?? 0) + 1; return counts; }, {}) })) }, null, 2));
