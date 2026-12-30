const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { runShellCommandTool } = require('../../packages/chimera-tools/dist/index.js');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'chimera-env-positive-'));
(async () => {
  try {
    const context = { workspaceRoot: root, sessionId: 'env-positive', eventStream: { append() {} } };
    for (const command of ['node -e "process.stdout.write(process.env.MY_VAR || \'\')"', 'node check.cjs']) {
      fs.writeFileSync(path.join(root, 'check.cjs'), 'process.stdout.write(process.env.MY_VAR || "")');
      const result = await runShellCommandTool.execute({command, timeout:10000, env:{MY_VAR:'explicit_value'}}, context);
      console.log(JSON.stringify({command,result}));
    }
  } finally { fs.rmSync(root, {recursive:true,force:true}); }
})().catch(e=>{console.error(e);process.exitCode=1;});
