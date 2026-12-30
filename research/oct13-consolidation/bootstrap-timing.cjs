const Module = require('node:module');
const original = Module._load;
Module._load = function (request, parent, isMain) {
  const start = Date.now();
  try { return original.apply(this, arguments); }
  finally {
    const durationMs = Date.now() - start;
    if (durationMs > 1000) process.stderr.write(`[bootstrap] ${JSON.stringify({ module: request, durationMs })}\n`);
  }
};
