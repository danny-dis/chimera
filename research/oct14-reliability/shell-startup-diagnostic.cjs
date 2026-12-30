const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { performance } = require('node:perf_hooks');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-shell-phases-'));
const start = performance.now();
const mark = phase => process.stderr.write(JSON.stringify({ phase, elapsedMs: Math.round(performance.now() - start) }) + '\n');
const { runShellCommandTool } = require('../../packages/chimera-tools/dist/index.js');
mark('registry-loaded');
fs.writeFileSync(path.join(root, 'child.cjs'), "require('node:fs').writeFileSync('ready.json',String(process.pid));console.log('CHILD_READY');");
const before = performance.now();
const controller = new AbortController();
const pending = runShellCommandTool.execute({ command: `"${process.execPath}" child.cjs`, timeout: 10000 }, { workspaceRoot: root, signal: controller.signal });
mark('execute-returned-promise');
pending.then(result => {
  mark('child-settled');
  console.log(JSON.stringify({ callStartupMs: Math.round(performance.now() - before), ready: fs.existsSync(path.join(root, 'ready.json')), exitCode: result.exitCode, stdout: result.stdout, stderr: result.stderr }));
  process.exitCode = result.exitCode === 0 && result.stdout.trim() === 'CHILD_READY' ? 0 : 1;
}).finally(() => { controller.abort(); fs.rmSync(root, { recursive: true, force: true }); });
