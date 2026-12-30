import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
import { writeFileSync } from 'node:fs';
const backend = new LocalBackend();
try {
  await backend.init();
  const result = await backend.callTool('detect_changes', { repo: 'chimera', scope: 'staged' });
  writeFileSync(new URL('commit-detect-changes.json', import.meta.url), JSON.stringify(result, null, 2));
  console.log(JSON.stringify(result));
} finally { await backend.dispose(); }
process.exit(0);
