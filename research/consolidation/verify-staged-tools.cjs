const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const ts = require('../../node_modules/typescript');
const repo = path.resolve(__dirname, '../..');
const file = path.join(repo, 'packages/chimera-tools/src/tools/shell.ts');
const staged = execFileSync('git', ['show', ':packages/chimera-tools/src/tools/shell.ts'], { cwd: repo, encoding: 'utf8' });
const configFile = path.join(repo, 'packages/chimera-tools/tsconfig.json');
const config = ts.readConfigFile(configFile, ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, '\n'));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, path.dirname(configFile));
const options = { ...parsed.options, noEmit: true };
const host = ts.createCompilerHost(options);
const read = host.readFile.bind(host);
host.readFile = name => path.resolve(name).toLowerCase() === file.toLowerCase() ? staged : read(name);
const program = ts.createProgram(parsed.fileNames, options, host);
const errors = ts.getPreEmitDiagnostics(program);
if (errors.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(errors, { getCanonicalFileName: name => name, getCurrentDirectory: () => repo, getNewLine: () => '\n' }));
  process.exitCode = 1;
} else {
  const output = path.join(repo, 'packages/chimera-tools/dist/tools/shell.staged-check.js');
  fs.writeFileSync(output, ts.transpileModule(staged, { compilerOptions: { ...parsed.options, module: ts.ModuleKind.CommonJS } }).outputText);
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-staged-shell-'));
  (async () => {
    try {
      const { runShellCommandTool } = require(output);
      const eager = Object.keys(require.cache).filter(name => /[\\/]execa[\\/]|[\\/]execa@/.test(name));
      assert.deepEqual(eager, []);
      fs.writeFileSync(path.join(root, 'check.cjs'), 'console.log("STAGED_SHELL_OK");');
      const result = await runShellCommandTool.execute({ command: 'node check.cjs', timeout: 15000 }, { workspaceRoot: root });
      assert.equal(result.exitCode, 0, result.stderr);
      assert.equal(result.stdout.trim(), 'STAGED_SHELL_OK');
      console.log(JSON.stringify({ stagedToolsTypecheck: true, stagedShellLazy: true, stagedShellExecution: true }));
    } finally {
      fs.rmSync(root, { recursive: true, force: true });
      fs.unlinkSync(output);
    }
  })().catch(error => { console.error(error.message); process.exitCode = 1; });
}
