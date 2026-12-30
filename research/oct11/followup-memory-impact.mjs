import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
const backend = new LocalBackend();
await backend.init();
for (const target of ['LongTermMemory', 'loadFromDisk', 'createRuntimeMemory']) {
  console.log(target, JSON.stringify(await backend.callTool('impact', { target, direction: 'upstream', repo: 'chimera' })));
}
await backend.dispose();
