# Authored reconstruction expansion and bounded seeded repair

## Scope

This continuation starts at local commit `8723af1` on `feat/reverse-engineering-engine`.
It extends the Python qualification lane, not the Rust service API or REA provider surface.

Two known fixture profiles share the existing real REA inspection, Ghost custom-worker,
protected-comparison and independent exact-trace verification paths:

- `--fixture inventory` (default): the existing 30-case inventory contract, starting from a blank candidate.
- `--fixture intervals`: a separately authored interval-union/query contract with 36 cases.
  Reverse endpoints are normalized; empty ranges disappear; overlaps/touching ranges merge;
  queries intersect the union; invalid shapes, limits and error precedence are explicit.

The interval fixture has **35 inputs not shown to the model**, including **24 cases labelled
`holdout-`**. One of the 36 cases is the separately published example. The reference program
and all other scenario inputs/expectations are withheld. Expectations were authored separately
from the reference implementation, then the original was checked against them.

`--fixture intervals --repair-seeded-candidate` additionally exercises one bounded repair:

1. Seed `main.cjs` with a deliberately wrong constant-output implementation.
2. Execute the separately published example on original and seed. Fail closed if the
   original does not match its authored public expectation or the seed does not fail it.
3. Independently reject the seed on the protected comparison before invoking the model.
   Check its full ordered case inventory, exact run paths and persisted receipt, not just its failed label.
4. Approve the authored behavior plus **only the public example's input, expected and actual output**.
5. Give one AI invocation the faulty candidate and approved instructions to replace `main.cjs`.
6. Bind actual model writes to candidate bytes and independently compare all 36 cases.
   Original/protected files, faulty seed and candidate repository baseline must remain unchanged.

The accepted real runs demonstrate repair from a deliberately introduced fault. This does
**not** establish an autonomous retry loop, recovery from a model's own failed first implementation,
automatically inferred requirements, or arbitrary-program reconstruction. No hidden failure details
are added to the repair prompt. Candidate failure stops qualification; there is no unbounded retry,
model fallback, evaluator change or automatic promotion.

## Review follow-ups

Persisted comparison JSON is now compared with type-preserving canonical serialization:
`true` cannot be substituted with `1`, `false` with `0`, or `1.0` with `1`.
Key ordering and whitespace remain irrelevant. Tests reproduced the old substitutions before
repair and now reject them. The same precise scenario/value and filesystem identity bindings remain.

Additional offline environment tests cover credential/config exclusion, unchanged parent environment
and configuration, equal/nested path rejection before mkdir/write, mkdir failure propagation and a
real directory/file collision. These test existing fail-closed behavior; no sandbox claim is made.

The earlier full review passed with two optional suggestions, both now implemented: complete seed
receipt binding before model invocation and orchestration tests that block the call on malformed
count, target identity, equivalence, scenario content or persisted JSON type. New synthetic worker
tests ensure both policy layers deny `glob`/`grep`: these were previously advertised despite being
outside the independently qualified read/write trace surface. Acceptance rules were not broadened.

## Invocation

Use the same explicit source-bound build receipt, native OpenCode/Node paths and pinned REA dispatcher
as [the existing lane](REE-AI-RECONSTRUCTION.md), adding:

```bash
--fixture intervals --repair-seeded-candidate
```

Select each catalog-available model explicitly. Each model/fixture run needs a fresh output under
an existing ignored `.agent-work/ree` parent. `--allow-authored-external-model` and
`--trusted-local-execution` are still required. No original private code, toolchain installation,
paid model, global config, device access, push or merge is authorized by this lane.
Model names identify the selected catalog entries; they do not independently pin or attest remote weights.

## Execution status

Final focused offline checks passed **85 tests and 137 subtests**, including existing AI-lane regressions,
new profile/receipt/environment/public-feedback guards, model-call ordering, tool policy and interval-original
tests. These are not live-provider/model evidence.

Fresh serial live qualification and the complete Python regression **passed** under
`.agent-work/ree/ai-expansion-8723af1/gates-002/`:

- Space Bunny (`opencode/space-bunny-free`) and Muse Spark (`opencode/muse-spark-1.3-contributor-free`)
  each repaired the faulty interval seed in one invocation and passed all **36** scenarios, including
  **24** labelled holdouts. The same faulty seed was independently rejected on **34** scenarios.
- Default inventory reconstruction was rerun with Muse Spark: all **30** scenarios passed;
  the wrong implementation was rejected on **29**.
- Separate exact-stdout/exit/stderr checks passed **92 executions per interval run** across original
  and candidate, including malformed JSON, argument-count precedence, numeric spellings and duplicate keys.
- The complete Python suite passed **298 tests and 339 subtests**, exit 0, in **176.08 seconds**
  (`gates-002/python-regression.stdout`). No Rust/Cargo inputs changed; **434 Rust tests** remain the
  historical checkpoint, not a new Rust test run.
- Independent full review and the narrow final follow-up passed at their recorded hashes. Both earlier
  suggestions were implemented; the follow-up returned no remaining findings or suggestions.
- `final-audit.json` independently rechecked **55** frozen script/test/fixture inputs, **14** reviewed
  file hashes, the source-bound binary build receipt, exact model streams/writes and persisted comparisons.
  Original/protected files and faulty seed baselines stayed unchanged. Evidence remains local and ignored.

The gate's `start.json` and `gates.json` retain source fingerprints, return codes, timings and output hashes.
The final read-back is `.agent-work/ree/ai-expansion-8723af1/final-audit.json`; review reports are retained
alongside it in `independent-review.json`. Local commit identity is recorded separately in `commit-result.json`.

Model wall time, token/cost fields and sampled summed process-tree RSS are retained. Measurements
are observations, not matched-input speedup, exact peak-RSS or representative capacity claims.
Space Bunny interval generation took **64.828 seconds**, with **657,592,320 bytes (627.1 MiB)**
sampled summed process-tree RSS; Muse interval generation took **122.297 seconds**, with
**702,361,600 bytes (669.8 MiB)**. Inventory generation took **116.390 seconds**, with
**716,832,768 bytes**. All three invocations reported **$0.00 model cost**.

Earlier `gates-001` ran Muse interval repair (36 passed, seed rejected on 34) and inventory reconstruction
(30 passed, negative rejected on 29). Space Bunny was **rejected** because it used `glob`; a successful
worker exit was not promoted to acceptance. Those records predate the stricter policy/early-binding
repair and are not current-source qualification. A separate exact-byte follow-up passed 92 checks
on the earlier Muse interval original/candidate. Its first harness attempt mistakenly used Rust receipt
key order instead of the authored output order; that failed harness record remains preserved, separately
from the corrected passing run. No product failure or relaxed stdout requirement is inferred from it.

## Remaining work

- More independent features/corpora, genuine self-generated failure recovery and additional explicit model/version qualifications.
- Proposed behavioral requirements from stronger evidence, with observations/inferences/unknowns separated and independent operator approval.
- Browser/native/managed/mobile/firmware workflows, each separately implemented and qualified.
- Real authorized APK/tool/device execution. The passive Android check still reports no Android prerequisite tools on PATH;
  this is not proof they are absent elsewhere. Pinned knowledge-pack integrity passes, but no Android operation/device was run.
- Hostile-code confinement, stronger semantic evidence authentication, crash/power-loss guarantees.
- Representative matched-input resource baselines/optimization, safe upstream upgrades and governed per-operation internalization.
