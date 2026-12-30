const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const root = process.cwd();
const data = JSON.parse(fs.readFileSync('research/oct13-consolidation/comparison.json', 'utf8'));
const entries = data.worktrees.slice(1).flatMap(tree => tree.entries.filter(e => e.classification === 'divergent-review').map(e => ({ ...e, tree })));
const queries = [...new Set(entries.map(e => `${e.tree.head}:${e.file}`))];
if (queries.some(q => /[\r\n]/.test(q))) throw new Error('Unsafe batch query');
const output = execFileSync('git', ['cat-file', '--batch'], { cwd: root, input: queries.join('\n') + '\n', maxBuffer: 64 * 1024 * 1024 });
const blobs = new Map(); let offset = 0;
for (const query of queries) {
  const end = output.indexOf(10, offset);
  const header = output.subarray(offset, end).toString(); offset = end + 1;
  if (header.endsWith(' missing')) { blobs.set(query, ''); continue; }
  const size = Number(header.split(' ').at(-1));
  if (!Number.isSafeInteger(size) || size < 0) throw new Error('Invalid blob');
  blobs.set(query, output.subarray(offset, offset + size).toString()); offset += size + 1;
}
const normalize = text => text.replace(/\r\n/g, '\n');
const scratch = path.join(data.backup, 'three-way'); fs.mkdirSync(scratch, { recursive: true });
const results = [];
for (const [index, entry] of entries.entries()) {
  const currentPath = path.join(root, entry.file);
  const ours = fs.existsSync(currentPath) ? normalize(fs.readFileSync(currentPath, 'utf8')) : '';
  const theirs = normalize(fs.readFileSync(path.join(entry.tree.path, entry.file), 'utf8'));
  const base = normalize(blobs.get(`${entry.tree.head}:${entry.file}`));
  const dir = path.join(scratch, String(index)); fs.mkdirSync(dir, { recursive: true });
  for (const [name, text] of Object.entries({ ours, base, theirs })) fs.writeFileSync(path.join(dir, name), text);
  let merged = ''; let status = 0;
  try { merged = execFileSync('git', ['merge-file', '-p', path.join(dir, 'ours'), path.join(dir, 'base'), path.join(dir, 'theirs')], { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 }); }
  catch (error) { status = error.status ?? 128; merged = String(error.stdout ?? ''); }
  const result = { branch: entry.tree.branch, file: entry.file, status,
    resolution: status === 0 ? (normalize(merged) === ours ? 'already-contained' : 'clean-addition-needs-review') : (status < 128 ? 'conflict-needs-review' : 'merge-error'), directory: dir };
  fs.writeFileSync(path.join(dir, 'merged'), merged);
  results.push(result);
}
fs.writeFileSync('research/oct13-consolidation/three-way.json', JSON.stringify(results, null, 2));
console.log(JSON.stringify({ total: results.length, counts: results.reduce((a,r) => { a[r.resolution]=(a[r.resolution]??0)+1;return a; }, {}), actionable: results.filter(r => r.resolution !== 'already-contained') }, null, 2));
