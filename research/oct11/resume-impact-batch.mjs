import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
import { writeFileSync } from 'node:fs';
const backend = new LocalBackend();
try {
  await backend.init();
  for (const target of ['runAgentToolLoop', 'SoloExecutor', 'DuoExecutor', 'FusionExecutor', 'TrioExecutor', 'DeliberationEngine', 'runToolCalls', 'snapshotTarget', 'targetChanged', 'VerificationController', 'ResultAggregator', 'WorktreeIsolation', 'CliRouter', 'createFallbackProvider', 'startLspConnection', 'ChimeraLspService']) {
    const result = await backend.callTool('impact', { target, direction: 'upstream', repo: 'chimera' });
    writeFileSync(new URL(`resume-impact-${target}.json`, import.meta.url), JSON.stringify(result, null, 2));
    console.log(target, JSON.stringify({risk: result.risk, impactedCount: result.impactedCount, summary: result.summary, error: result.error}));
  }
} finally {
  await backend.dispose();
}
