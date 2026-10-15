// Deliberately incorrect independently authored candidate: drops negative terms.
'use strict';
const { values } = JSON.parse(process.argv[2]);
console.log(JSON.stringify(values.filter(item => item > 0).reduce((sum, item) => sum + item, 0)));
