const Module = require('node:module');
const { performance } = require('node:perf_hooks');
const { resolve } = require('node:path');
const started = performance.now();
const originalLoad = Module._load;
Module._load = function (request, parent, isMain) {
  const tracked = request.startsWith('@chimera/') || /onnxruntime|typescript|cli-router|dotenv|ink$/.test(request);
  const before = performance.now();
  if (tracked) console.error(`LOAD ${request} at ${Math.round(before - started)}ms`);
  try {
    return originalLoad.apply(this, arguments);
  } finally {
    if (tracked) console.error(`RETURN ${request} after ${Math.round(performance.now() - before)}ms`);
  }
};
const entry = resolve(__dirname, '../packages/chimera-cli/dist/index.js');
process.argv = [process.execPath, entry, '--help'];
console.error(`ENTRY ${entry}`);
require(entry);
console.error(`ENTRY_RETURNED ${Math.round(performance.now() - started)}ms`);
