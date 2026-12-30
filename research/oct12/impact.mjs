import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
import { writeFileSync } from 'node:fs';
const backend = new LocalBackend();
try {
  await backend.init();
  for (const target of process.argv.slice(2)) {
    const result = await backend.callTool('impact', { target, direction: 'upstream', repo: 'chimera' });
    writeFileSync(new URL(`impact-${target.replace(/[^a-zA-Z0-9-]/g,'_')}.json`, import.meta.url), JSON.stringify(result, null, 2));
    console.log(JSON.stringify({ target, risk: result.risk, impactedCount: result.impactedCount, summary: result.summary, direct: result.byDepth?.['1'], error: result.error }));
  }
} finally { await backend.dispose(); }
process.exit(0);
