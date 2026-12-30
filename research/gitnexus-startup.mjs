import { registerHooks } from 'node:module';
import { pathToFileURL } from 'node:url';

const target = pathToFileURL('C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/core/ingestion/workers/worker-pool.js').href;
registerHooks({
  load(url, context, nextLoad) {
    const result = nextLoad(url, context);
    if (url !== target) return result;
    const source = String(result.source);
    const original = 'const WORKER_READY_TIMEOUT_MS = 5_000;';
    if (!source.includes(original)) throw new Error('GitNexus startup constant changed; refuse to patch');
    process.stderr.write('Repo-local GitNexus startup deadline: 120 seconds; installed source unchanged\n');
    return { ...result, source: source.replace(original, 'const WORKER_READY_TIMEOUT_MS = 120_000;') };
  },
});
