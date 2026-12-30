const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { runShellCommandTool } = require('../packages/chimera-tools/dist/tools/shell.js');
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-daily-driver-probe-'));
const workspace = path.join(scratch, 'repo');
const sibling = path.join(scratch, 'repo-extra');
fs.mkdirSync(workspace);
fs.mkdirSync(sibling);
const context = { workspaceRoot: workspace };
const params = (command, cwd) => ({ command, cwd, timeout: 5000, env: {} });
const results = {};
(async () => {
  try {
    assert.equal(process.platform, 'win32');
    const within = await runShellCommandTool.execute(params('cd'), context);
    assert.equal(within.exitCode, 0);
    results.requested_workspace_respected = path.resolve(within.stdout.trim()) === workspace;
    const direct = spawnSync(process.execPath, ['-e', 'process.stdout.write(process.cwd())'], { cwd: workspace, encoding: 'utf8' });
    const plainCmd = spawnSync('cmd.exe', ['/c', 'cd'], { cwd: workspace, encoding: 'utf8' });
    const noAutorun = spawnSync('cmd.exe', ['/d', '/c', 'cd'], { cwd: workspace, encoding: 'utf8' });
    results.direct_node_respects_workspace = direct.status === 0 && path.resolve(direct.stdout.trim()) === workspace;
    results.cmd_plain_respects_workspace = plainCmd.status === 0 && path.resolve(plainCmd.stdout.trim()) === workspace;
    results.cmd_disable_autorun_respects_workspace = noAutorun.status === 0 && path.resolve(noAutorun.stdout.trim()) === workspace;
    try {
      const outside = await runShellCommandTool.execute(params('cd', sibling), context);
      results.sibling_prefix_path_accepted = outside.exitCode === 0;
    } catch {
      results.sibling_prefix_path_accepted = false;
    }
    process.env.CHIMERA_RESEARCH_SENTINEL = 'HARMLESS_INHERITED_MARKER';
    const env = await runShellCommandTool.execute(params('set CHIMERA_RESEARCH_SENTINEL'), context);
    results.parent_environment_inherited = env.exitCode === 0 && env.stdout.includes('HARMLESS_INHERITED_MARKER');
    delete process.env.CHIMERA_RESEARCH_SENTINEL;
    const ac = new AbortController();
    ac.abort();
    const aborted = await runShellCommandTool.execute(params('echo CHIMERA_RESEARCH_ABORT_MARKER'), { ...context, signal: ac.signal });
    results.already_aborted_shell_still_runs = aborted.exitCode === 0 && aborted.stdout.includes('CHIMERA_RESEARCH_ABORT_MARKER');
    results.raw = { within, plainCmd: { code: plainCmd.status, stdout: plainCmd.stdout, stderr: plainCmd.stderr }, noAutorun: { code: noAutorun.status, stdout: noAutorun.stdout, stderr: noAutorun.stderr }, env, aborted };
    console.log(JSON.stringify(results, null, 2));
  } finally {
    delete process.env.CHIMERA_RESEARCH_SENTINEL;
    fs.rmSync(scratch, { recursive: true, force: true });
  }
})().catch(error => { console.error(error.message); process.exitCode = 1; });
