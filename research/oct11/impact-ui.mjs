import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
const backend = new LocalBackend();
await backend.init();
for (const target of ['TUI', 'runCommand', 'runSlashCommand']) {
  const result = await backend.callTool('impact', { target, direction: 'upstream', repo: 'chimera' });
  console.log(target, JSON.stringify({ risk: result.risk, count: result.impactedCount, summary: result.summary }));
}
await backend.dispose();
