import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
import { writeFileSync } from 'node:fs';
const backend = new LocalBackend();
try {
  await backend.init();
  for (const [target, file_path] of [
    ['execute','packages/chimera-core/src/session-orchestrator.ts'],
    ['createFallbackProvider','packages/chimera-cli/src/fallback-provider.ts'],
    ['parseArguments','packages/chimera-core/src/provider-adapter.ts'],
    ['adaptProvider','packages/chimera-core/src/provider-adapter.ts'],
    ['run','packages/chimera-cli/src/cli-router.ts'],
    ['workspaceFingerprint','packages/chimera-core/src/services/verification-controller.ts'],
  ]) {
    const result = await backend.callTool('impact', { target, file_path, direction:'upstream', repo:'chimera' });
    writeFileSync(new URL(`daily-${target}-impact.json`,import.meta.url),JSON.stringify(result,null,2));
    console.log(JSON.stringify({ target, risk:result.risk, summary:result.summary, callers:result.byDepth?.['1']?.map(x=>({name:x.name,filePath:x.filePath})), error:result.error }));
  }
} finally { await backend.dispose(); }
process.exit(0);
