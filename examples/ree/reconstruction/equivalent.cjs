// Independently authored candidate from the bounded-sum obligation, not an original copy.
'use strict';
const { values } = JSON.parse(process.argv[2]);
const allowed = Array.isArray(values) && values.length <= 16 && values.every(
  item => Number.isInteger(item) && item >= -1000 && item <= 1000
);
if (!allowed) process.exit(2);
console.log(JSON.stringify(values.reduce((accumulator, item) => accumulator + item, 0)));
