import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
import { writeFileSync } from 'node:fs';
const backend = new LocalBackend();
try {
  await backend.init();
  for (const [target, file_path] of [['run','packages/chimera-cli/src/cli-router.ts'], ['setupCommands','packages/chimera-cli/src/cli-router.ts'], ['main','packages/chimera-cli/src/index.ts'], ['workspaceFingerprint','packages/chimera-core/src/services/verification-controller.ts']]) {
    const result = await backend.callTool('impact', { target, file_path, direction:'upstream', repo:'chimera' });
    writeFileSync(new URL(`controller-${target}-impact.json`,import.meta.url),JSON.stringify(result,null,2));
    console.log(JSON.stringify({ target, risk:result.risk, summary:result.summary, callers: result.byDepth?.['1']?.map(x=>({name:x.name,filePath:x.filePath})), error:result.error }));
  }
} finally { await backend.dispose(); }
process.exit(0);
