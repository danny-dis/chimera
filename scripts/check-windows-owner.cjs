const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const helper = path.resolve(__dirname, '../packages/chimera-lsp/dist/windows-owned-process.js');
const alive = pid => { try { process.kill(pid, 0); return true; } catch { return false; } };
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
(async () => {
  if (process.platform !== 'win32') { console.log('Windows-only ownership check'); return; }
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-native-owner-'));
  let caller, leaf;
  try {
    fs.writeFileSync(path.join(root, 'leaf.cjs'), "require('node:fs').writeFileSync('ready.json',JSON.stringify(process.pid));setInterval(()=>{},1000);");
    fs.writeFileSync(path.join(root, 'runner.cjs'), `const {spawn}=require('node:child_process');const {ownedWindowsProcess}=require(${JSON.stringify(helper)});const s=ownedWindowsProcess(process.execPath,['leaf.cjs']);spawn(s.command,s.args,{stdio:'ignore',windowsHide:true});setInterval(()=>{},1000);`);
    caller = spawn(process.execPath, ['runner.cjs'], { cwd: root, stdio: 'ignore', windowsHide: true });
    const ready = path.join(root, 'ready.json'), start = Date.now();
    while (!fs.existsSync(ready) && Date.now() - start < 10000) await pause(20);
    assert.ok(fs.existsSync(ready), 'Owned child must start within 10s');
    leaf = JSON.parse(fs.readFileSync(ready, 'utf8'));
    assert.ok(alive(leaf), 'Positive child startup');
    const closed = new Promise(resolve => caller.once('close', resolve));
    caller.kill('SIGKILL'); await closed;
    const stop = Date.now();
    while (alive(leaf) && Date.now() - stop < 1500) await pause(20);
    assert.equal(alive(leaf), false, 'Caller death must reap the exact owned child');
    console.log(JSON.stringify({ ownerDeath: 'passed', startupMs: stop - start, cleanupMs: Date.now() - stop }));
  } finally {
    if (caller && alive(caller.pid)) { try { execFileSync('taskkill.exe', ['/PID', String(caller.pid), '/T', '/F'], { stdio: 'ignore', timeout: 2000 }); } catch {} }
    if (leaf && alive(leaf)) { try { execFileSync('taskkill.exe', ['/PID', String(leaf), '/T', '/F'], { stdio: 'ignore', timeout: 2000 }); } catch {} }
    fs.rmSync(root, { recursive: true, force: true, maxRetries: 5 });
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
