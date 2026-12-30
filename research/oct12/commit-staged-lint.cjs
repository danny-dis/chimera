const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const root = path.resolve(__dirname, '../..');
const files = JSON.parse(fs.readFileSync(path.join(__dirname, 'commit-files.json'), 'utf8')).filter(file => /\.tsx?$/.test(file));
let exitCode = 0;
let output = '';
for (let start = 0; start < files.length; start += 30) {
  const result = spawnSync(process.execPath, ['node_modules/eslint/bin/eslint.js', ...files.slice(start, start + 30)], { cwd: root, encoding: 'utf8', windowsHide: true, timeout: 60000 });
  output += result.stdout ?? '';
  output += result.stderr ?? '';
  if (result.error || result.status !== 0) exitCode = 1;
}
fs.writeFileSync(path.join(__dirname, 'commit-staged-lint.log'), output);
console.log(JSON.stringify({ files: files.length, exitCode }));
process.exitCode = exitCode;
