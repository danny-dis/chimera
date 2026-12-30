const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { performance } = require('node:perf_hooks');
const { spawn } = require('node:child_process');
const { runShellCommandTool } = require('../../packages/chimera-tools/dist/index.js');
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-shell-cold-'));
  const controller = new AbortController();
  const sentinel = spawn(process.execPath, ['-e', 'setTimeout(()=>{},15000)'], { stdio: 'ignore', windowsHide: true });
  const sentinelClosed = new Promise(resolve => sentinel.once('close', resolve));
  let pending;
  try {
    fs.writeFileSync(path.join(root, 'leaf.cjs'), "require('node:fs').writeFileSync('ready.json',JSON.stringify(process.pid));setTimeout(()=>process.exit(0),12000);");
    fs.writeFileSync(path.join(root, 'parent.cjs'), "require('node:child_process').spawn(process.execPath,['leaf.cjs'],{detached:true,stdio:'ignore'}).unref();const t=setInterval(()=>{if(require('node:fs').existsSync('ready.json')){clearInterval(t);setTimeout(()=>process.exit(0),200)}},10);");
    const start = performance.now();
    pending = runShellCommandTool.execute({ command: `"${process.execPath}" parent.cjs`, timeout: 8000 }, { workspaceRoot: root, signal: controller.signal });
    const returnedMs = Math.round(performance.now() - start);
    let settled;
    pending.then(result => { settled = result; });
    while (!fs.existsSync(path.join(root, 'ready.json')) && performance.now() - start < 5000 && !settled) await new Promise(resolve => setTimeout(resolve, 20));
    const ready = fs.existsSync(path.join(root, 'ready.json'));
    const readyMs = Math.round(performance.now() - start);
    const result = await pending;
    console.log(JSON.stringify({ returnedMs, ready, readyMs, settledMs: Math.round(performance.now() - start), result }));
    process.exitCode = ready && result.exitCode === 0 ? 0 : 1;
  } finally {
    controller.abort();
    await pending?.catch(() => {});
    sentinel.kill();
    await sentinelClosed;
    fs.rmSync(root, { recursive: true, force: true });
  }
})().catch(error => { console.error(error.message); process.exitCode = 1; });
