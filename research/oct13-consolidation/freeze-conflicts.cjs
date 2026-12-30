const fs = require('node:fs');
const crypto = require('node:crypto');
const rows = JSON.parse(fs.readFileSync('research/oct13-consolidation/three-way.json', 'utf8'));
const groups = { cli: [], core: [], native: [], release: [] };
const seen = new Map();
for (const row of rows.filter(row => row.resolution === 'conflict-needs-review')) {
  const merged = fs.readFileSync(`${row.directory}/merged`, 'utf8');
  const conflicts = [...merged.matchAll(/^<<<<<<<[^\n]*\n([\s\S]*?)^=======\n([\s\S]*?)^>>>>>>>[^\n]*\n/gm)].map((match, index) => ({ index, current: match[1], worker: match[2] }));
  if (!conflicts.length) throw new Error(`Unparsed conflict: ${row.file}`);
  const key = crypto.createHash('sha256').update(JSON.stringify({ file: row.file, conflicts })).digest('hex');
  if (seen.has(key)) { seen.get(key).branches.push(row.branch); continue; }
  const entry = { key, file: row.file, branches: [row.branch], conflicts };
  seen.set(key, entry);
  const group = row.file.startsWith('packages/chimera-cli/src/') ? 'cli'
    : row.file.startsWith('packages/chimera-core/src/') ? 'core'
    : /^packages\/chimera-(lsp|tools)\/src\//.test(row.file) ? 'native' : 'release';
  groups[group].push(entry);
}
for (const [group, entries] of Object.entries(groups)) fs.writeFileSync(`research/oct13-consolidation/conflicts-${group}.json`, JSON.stringify(entries, null, 2));
console.log(JSON.stringify(Object.fromEntries(Object.entries(groups).map(([key, entries]) => [key, { uniqueFiles: entries.length, conflicts: entries.reduce((sum, entry) => sum + entry.conflicts.length, 0), bytes: Buffer.byteLength(JSON.stringify(entries)) }]))));
