'use strict';

// Independently authored oracle, not an inference from static observations.
// Protected from the reconstruction model; only CONTRACT.md/public.json leave
// the evaluator. No dependencies, stdin, filesystem, clocks or network access.
function validPair(value) {
  return Array.isArray(value) && value.length === 2 &&
    value.every(endpoint => typeof endpoint === 'number' &&
      Number.isInteger(endpoint) && endpoint >= 0 && endpoint <= 100);
}

function normalize(pair) {
  // Adding zero canonicalizes -0 without changing any bounded integer.
  return [Math.min(pair[0], pair[1]) + 0, Math.max(pair[0], pair[1]) + 0];
}

function evaluate(input) {
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    return {ok: false, error: 'INPUT'};
  }
  if (!Array.isArray(input.intervals)) {
    return {ok: false, error: 'INTERVALS'};
  }
  if (input.intervals.length > 16) {
    return {ok: false, error: 'LIMIT'};
  }
  for (let index = 0; index < input.intervals.length; index += 1) {
    if (!validPair(input.intervals[index])) {
      return {ok: false, error: 'INTERVAL', index};
    }
  }
  const hasQuery = Object.prototype.hasOwnProperty.call(input, 'query');
  if (hasQuery && !validPair(input.query)) {
    return {ok: false, error: 'QUERY'};
  }

  const sorted = input.intervals.map(normalize)
    .filter(pair => pair[0] < pair[1])
    .sort((left, right) => left[0] - right[0] || left[1] - right[1]);
  const merged = [];
  for (const pair of sorted) {
    const last = merged[merged.length - 1];
    if (last && pair[0] <= last[1]) {
      last[1] = Math.max(last[1], pair[1]);
    } else {
      merged.push(pair);
    }
  }
  const covered = merged.reduce((sum, pair) => sum + pair[1] - pair[0], 0);
  const result = {ok: true, merged, covered};
  if (hasQuery) {
    const query = normalize(input.query);
    const intersections = merged.map(pair =>
      [Math.max(pair[0], query[0]), Math.min(pair[1], query[1])])
      .filter(pair => pair[0] < pair[1]);
    result.intersections = intersections;
    result.queryCovered = intersections.reduce((sum, pair) => sum + pair[1] - pair[0], 0);
  }
  return result;
}

function main(argv) {
  if (argv.length !== 1) {
    return {ok: false, error: 'ARGV'};
  }
  let input;
  try {
    input = JSON.parse(argv[0]);
  } catch {
    return {ok: false, error: 'JSON'};
  }
  return evaluate(input);
}

process.stdout.write(JSON.stringify(main(process.argv.slice(2))) + '\n');
