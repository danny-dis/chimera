const assert = require('node:assert/strict');
const { hasUsefulPlan } = require('./test-live-mode-presets.cjs');

const plan = `## Implementation
package.json maps hello to bin/hello.js.
bin/hello.js contains console.log("hello").
## Verification
Run node bin/hello.js and assert stdout equals hello and exit code is zero.`;
assert.equal(hasUsefulPlan(plan), true, 'Concrete implementation and verification do not require an imperative verb');
assert.equal(hasUsefulPlan('Create package.json with a bin mapping from hello to bin/hello. Implement bin/hello with #!/usr/bin/env node and console.log("hello"). Verify by running node bin/hello and assert stdout equals hello and exit code zero.'), true, 'A Node entry point need not have a filename extension');
assert.equal(hasUsefulPlan('Implementation: hello.js contains console.log("hello"). Verification: run node --version to check Node is installed.'), false, 'Checking the runtime version does not verify the planned CLI');
assert.equal(hasUsefulPlan(plan + '\n```js\nconsole.log("unfinished'), false, 'A truncated code example must not pass planning acceptance');
for (const output of [
  'Create a hello project. Run npm test and verify it.',
  'Implementation: hello.py prints hello. Run node --version to verify Node is installed.',
  'Create hello.js that prints goodbye. Run node hello.js and verify the exit code.',
  'Implementation: hello.js contains console.log("hello"). Verification: run node hello.js and check its output.',
  'Create hello.js containing console.log("hello"). Verification will be described later.',
  'Review of draft: create hello.js to print hello. This needs a concrete verification command.',
  'Error: provider unavailable.\n' + plan,
]) assert.equal(hasUsefulPlan(output), false, output);
const reviewedCases = [
  [true, 'Create a CLI that prints hello in hello.js. Verify by running node hello.js and assert stdout equals hello.'],
  [true, 'Implementation: bin/hello.js contains console.log("hello").\nVerification:\n1. `node bin/hello.js` → prints `hello` and exits zero.'],
  [true, 'Implementation: hello.js contains console.log("hello").\n```sh\nnode hello.js\n```\nVerification: assert stdout equals hello.'],
  [true, 'Create bin/node containing console.log("hello"). Verify by running node bin/node and assert stdout equals hello.'],
  [true, 'Create node containing console.log("hello"). Verify by running node node and assert stdout equals hello.'],
  [true, 'Create src/hello.js containing console.log("hello"). Verify by running node bin/hello.js, then node src/hello.js and assert stdout equals hello.'],
  [true, 'Verify by running node hello.js and assert stdout equals hello. Implementation: create hello.js containing console.log("hello").'],
  [false, 'Create src/hello.js containing console.log("hello"). Verify by running node bin/hello.js and assert stdout equals hello.'],
  [false, 'Implementation: src/hello.js contains console.log("hello").\nVerification:\n1. `node bin/hello.js`\n2. `node bin/hello.js` → prints `hello` and exits zero.'],
  [false, 'Create src/hello.js containing console.log("hello"). Verify by running node bin/hello.js; if needed rerun node bin/hello.js and assert stdout equals hello.'],
  [false, plan + '\n~~~js\nconsole.log("unfinished'],
  [false, plan + '\n````js\nconsole.log("unfinished");\n```'],
  [true, plan + '\n~~~js\nconsole.log("hello");\n~~~'],
  [true, plan + '\n````js\nconsole.log("hello");\n````'],
];
for (const prefix of ['1.', '1)', '-', '*', '+']) reviewedCases.push([true,
  `Implementation:\n${prefix} node containing console.log("hello").\nVerification: run node node and assert stdout equals hello.`,
]);
for (const [expected, output] of reviewedCases) assert.equal(hasUsefulPlan(output), expected, output);
console.log(JSON.stringify({ planningContent: 'passed', positive: 2 + reviewedCases.filter(([expected]) => expected).length, negative: 9 + reviewedCases.filter(([expected]) => !expected).length }));
