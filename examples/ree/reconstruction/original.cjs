// Authored original: imperative implementation of the bounded-sum fixture.
'use strict';
const request = JSON.parse(process.argv[2]);
if (!Array.isArray(request.values) || request.values.length > 16 ||
    request.values.some(value => !Number.isSafeInteger(value) || Math.abs(value) > 1000)) {
  process.exit(2);
}
let total = 0;
for (let index = 0; index < request.values.length; index += 1) {
  total += request.values[index];
}
process.stdout.write(JSON.stringify(total));
