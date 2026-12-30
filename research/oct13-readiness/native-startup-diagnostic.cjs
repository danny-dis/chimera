const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera batch diagnostic '));
const host = path.resolve('packages/chimera-lsp/src/windows-owned-process-host.cjs');
const argument = 'literal & echo INJECTED > injected.txt';
fs.writeFileSync(path.join(root, 'server.cjs'), 'console.log(JSON.stringify({pid:process.pid,args:process.argv.slice(2)}));setInterval(()=>{},1000);');
fs.writeFileSync(path.join(root, 'server.cmd'), `@echo off\r\n"${process.execPath}" "%~dp0server.cjs" %*\r\n`);
const run = (command, args) => new Promise((resolve, reject) => {
  const start = performance.now();
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => key.toUpperCase() !== 'NODE_OPTIONS'));
  const child = spawn(process.execPath, [host, JSON.stringify({ command, args })], { cwd: root, env, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
  let stdout = '', stderr = '', readyMs;
  const timer = setTimeout(() => child.kill('SIGKILL'), 15000);
  child.stdout.on('data', data => { stdout += data; if (stdout.includes('\n')) { readyMs = performance.now() - start; child.kill('SIGKILL'); } });
  child.stderr.on('data', data => { stderr += data; });
  child.once('error', reject);
  child.once('close', code => { clearTimeout(timer); resolve({ command: path.extname(command), code, readyMs, durationMs: performance.now() - start, stdout, stderr, injected: fs.existsSync(path.join(root, 'injected.txt')) }); });
});
(async () => {
  const results = [];
  try {
    results.push(await run(process.execPath, [path.join(root, 'server.cjs'), argument]));
    results.push(await run(path.join(root, 'server.cmd'), [argument]));
    console.log(JSON.stringify(results, null, 2));
    process.exitCode = results.every(result => result.readyMs !== undefined && JSON.parse(result.stdout.trim()).args[0] === argument && !result.injected) ? 0 : 1;
  } finally { fs.rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 }); }
})().catch(error => { console.error(error.message); process.exitCode = 1; });
