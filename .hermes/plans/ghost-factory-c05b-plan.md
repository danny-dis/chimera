# C05b — frozen task-app acceptance through native final_command

Status: implementation authorized by the user's “Start working”; base 27c3340 on feat/autonomy-research-ree. No commits/push/merge/deployment or model inference authorized.

## Bounded deliverable

Use the existing clean-export final_command helper to run the C05a task-tracker-stdlib-v1 grader with a frozen, explicit Python/SDK/browser/checker runtime. Native scheduling, lifecycle, ownership, attempts and repair budgets remain unchanged. This is an opt-in acceptance profile for trusted-local authored task apps, not general autonomous delivery or hostile-code isolation.

## Discovery and design

- Existing acceptance schema v1 stays supported. Add v2 checks with a mandatory pinned task-app runtime manifest and exact supported isolated launcher command; refuse incomplete/opaque configuration.
- Freeze complete declared trees: native Python installation (stdlib/DLLs), isolated verifier environment (all transitive installed SDK dependencies/driver), matching browser distribution. Bind exact checker/helper files and effective launch paths, nonce and operator SQLite mapping via pinned configuration.
- Tree inventories include all ordinary entries, refuse links/reparse/special paths, reject missing/added/changed files and use bounded count/bytes. Verify before output/export, before expensive dispatch, after checks and during non-executing readback.
- Invoke the controller with -I -S -B and explicitly add only the frozen site-packages location. Do not process .pth files or inherit a module/Node override. App startup remains the reviewed -S -E -B stdlib protocol.
- Runtime trees are outside candidate/output authority by cooperative ownership only. The OS/kernel/system libraries and external host services remain declared unfrozen platform prerequisites; do not claim hermetic execution, complete OS closure or adversarial tamper prevention.
- Reuse existing bounded capture, export identity and evidence utilities. Grader failures keep application/infrastructure/unknown classifications; nonzero final hooks never automatically retry a workflow.

## Sequence and acceptance

1. Discover live prerequisites and parse retained source-bound evidence. Preserve existing evidence. Required runtime assets may have been pruned.
2. Add RED tests for absent v2 admission, incomplete manifest, missing/changed/extra dependency, omitted/edited checker and candidate-owned runtime. Include correctly pinned nonobject manifests and actual CLI refusal before output.
3. Implement small runtime inventory/manifest and isolated launcher modules; extend only the existing acceptance hook. Produce a hash-locked grader requirements file and a fresh isolated controller environment with no global changes.
4. Require both valid fixtures and all eight broken fixtures through clean export and final_command; exact application failure must match for negative credit. Check physical SQLite, trace/screenshots, source/export identity and retained process streams.
5. Exercise actual native workflow final acceptance, rejection and accepted resume without worker replay using authored fixtures and a source-bound binary. If unchanged native source cannot reuse the retained binary, rebuild once via the owning warm cache. No AI generation claim.
6. Review exact source/test identities before the final consuming run. Run C05 tests plus existing final-acceptance, admission and export consumers on Python 3.11; independently reconcile JUnit and source identities. Preserve infrastructure failures; do not weaken product/test deadlines.
7. Update current handoff/execution documentation with implemented/verified/pending boundaries and exact receipt locations. Leave uncommitted unless separately authorized.

## Scope and blast radius

Parent owns new scripts/frozen_check_runtime.py, scripts/task_app_frozen.py, scripts/verify_task_app_final.py, scripts/factory_artifact_acceptance.py, new C05b tests, requirements-grader.lock and scoped docs/plan. Existing grader semantics, native Rust and sibling Research/REE remain unchanged unless a reproduced blocker requires a separately declared scope decision.

Worktree-correct GitNexus impact attempted for acceptance run/validate/verify; repository unregistered or call timed out. Coverage is UNKNOWN, not LOW. Manual consumers: CLI run/verify; tests/python/test_factory_artifact_acceptance.py; test_factory_checker_admission.py; scripts/verify_factory_autonomy.py; scripts/verify_parallel_factory_autonomy.py if present. Preserve v1 compatibility and execute existing consumers.

## Required versus wider gates

Required: focused RED/GREEN, exact-source review, scoped Python 3.11 consuming tests, actual browser/export challenge matrix, native-hook success/failure/no-replay, independent evidence readback.

Wider and not silently claimed: full workspace/hosted CI, generic clean dependency installation for framework apps, real model generation, automatic final-app repair, OS image freezing and hostile-code containment. Known baseline formatting and graph gaps stay explicit.
