# Operator-authored interval-union contract (interval-union-v1)

This is a separately operator-authored behavioral specification, not behavior
inferred from inspection observations. Source-module observations establish
identity/location only; they do not prove this behavior or general equivalence.
Only this approved contract and the single public.json input/expected sample
may be shown to the reconstruction model. original.cjs, scenarios.json and
protected test inputs/expectations must remain withheld. Passing authored checks
is a bounded result, not proof over all inputs.

Use the write tool to replace the whole main.cjs file, and no other file. Build a
deterministic dependency-free Node CommonJS CLI. It accepts exactly one JSON argv
argument after main.cjs, ignores stdin, and uses no filesystem, time, randomness,
network, subprocesses or other external I/O except its required stdout response.
Always exit 0, emit no stderr, and emit exactly one compact JSON object followed
by one LF, including for invalid argv/JSON/input. No extra output or properties.

Input: a JSON object (not null or an array) with required intervals and optional
query. Ignore other keys. Parse with ordinary JSON.parse semantics (duplicate
keys use the last value). intervals must be an array of at most 16 pairs. A pair
is an array of exactly two JSON numbers, each an integer in inclusive 0..100;
booleans, strings and null are invalid endpoints. Integral numeric spellings
such as 2.0 are valid. Treat -0 as 0. query, if the key exists, must also be a
valid pair; null is not equivalent to omission.

Normalize every valid pair [a,b] to [min(a,b),max(a,b)]. Intervals are half-open
[start,end). Remove empty intervals, sort by start then end ascending, and merge
both overlaps and touching intervals into the sorted maximal union. covered is
the sum of end-start over the merged intervals. Without query return exactly
{"ok":true,"merged":M,"covered":C} (M and C denote values, not literal tokens).

With query, normalize it similarly and additionally return intersections and
queryCovered: {"ok":true,"merged":M,"covered":C,"intersections":I,"queryCovered":Q}.
I is the positive-length intersection of each merged interval with the query,
in ascending order, dropping empty intersections. Q is the sum of their lengths.
An empty query or touching-only intersection yields I=[] and Q=0. The merged
union and covered never depend on query.

Validation precedence is mandatory and stops at the first error:
1. Wrong argument count: {"ok":false,"error":"ARGV"} (even if text is malformed).
2. JSON.parse failure: {"ok":false,"error":"JSON"}.
3. Wrong root type: {"ok":false,"error":"INPUT"}.
4. Missing/non-array intervals: {"ok":false,"error":"INTERVALS"}.
5. More than 16 intervals: {"ok":false,"error":"LIMIT"}, before pair checks.
6. First invalid interval pair, in input order:
   {"ok":false,"error":"INTERVAL","index":i}, with zero-based i.
7. Invalid present query: {"ok":false,"error":"QUERY"}.
Validate even pairs that would become empty; do not coerce or clamp endpoints.
Serialize object keys in the displayed order. All numeric outputs are integers.
