import { readFileSync, writeFileSync, mkdtempSync, mkdirSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import vm from 'node:vm';
import assert from 'node:assert/strict';

// Exercise the actual saved function, not a duplicate of its logic.
const source = readFileSync('research/acceptance-worker/corpus.mjs', 'utf8');
const start = source.indexOf('function spawnChild(');
const end = source.indexOf('// ---- case definitions', start);
assert.ok(start >= 0 && end > start);
const dir = mkdtempSync(join(tmpdir(), 'chimera-protocol-probe-'));
const ctx = { spawnSync, process, join, existsSync: (await import('node:fs')).existsSync, readFileSync, RUNS_DIR: dir, TIMEOUT_MS: -5_000 };
vm.createContext(ctx);
vm.runInContext(source.slice(start, end), ctx);
const child = join(dir, 'child.mjs');
writeFileSync(child, `import {writeFileSync,mkdirSync} from 'node:fs';
import {join} from 'node:path';
const [base,id,mode]=process.argv.slice(2);
mkdirSync(join(base,id),{recursive:true});
writeFileSync(join(base,id,'result.json'),JSON.stringify({runId:mode==='mismatch'?'other':id,status:'done',verification:{pass:true}}));
if(mode==='timeout') setInterval(()=>{},1000);
else process.exit(mode==='failure'?7:0);
`);
let failures = 0;
try {
  for (const mode of ['success', 'failure', 'mismatch', 'timeout']) {
    const rec = ctx.spawnChild(child, [dir, mode, mode], mode);
    const accepted = rec.status === 'done' && rec.verification?.pass === true;
    const expected = mode === 'success';
    console.log(JSON.stringify({ mode, accepted, expected, recordStatus: rec.status }));
    if (accepted !== expected) failures++;
  }
} finally { rmSync(dir, {recursive:true,force:true}); }
console.log(`PROTOCOL_FAILURES=${failures}`);
process.exitCode = failures ? 1 : 0;
