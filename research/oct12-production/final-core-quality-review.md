# Final core quality/security review

## Verdict

**NEEDS_REVISION — MED. No HIGH blocker established within this bounded static review.**

Scope: changed core verification, workflow, task-budget/checkpoint, completion-artifact preservation, and hive runtime contracts, plus their changed CLI integration. Baseline: `research/oct12-production/final-workflow-budget-review.md` (prior static spec PASS). This is a quality/security review, not a repeat of production acceptance testing.

## Findings

### MED — Provider accounting retains the run completion but not its task budget

**Evidence:** `packages/chimera-core/src/session-orchestrator.ts:821-831`, especially line 829. The wrapper captures `completion` and `executeSignal`, awaits the provider, then increments the current `this._taskBudget.providerSpend` before checking the old run's abort signal. New executions replace that field at `:749-754`; execution exclusivity is released at `:781-784`. Admission and completion consume that field at `:813-819,2144-2157`; checkpoint export serializes it at `:635-647`.

**Observed source behavior:** if an old wrapped provider call settles while a different task's budget is installed, the old response's estimated cost is added to the newer budget even though its result is immediately rejected as aborted. The pending tool-call update is after the abort checks, so this finding does **not** assert stale tool calls execute.

**Exact conditional counterexample (static ordering, not an executed reproduction):**

1. Task A admits wrapped provider call P; P ignores its abort signal and remains pending.
2. A's enclosing executor abandons P and returns. A's cleanup aborts its signal (`:1462-1467,781-784`).
3. Task B begins on the same orchestrator; `:752-753` installs B's fresh budget and baseline.
4. P resolves with positive estimated usage cost C. A's wrapper increments A's captured completion at `:828`, but increments **B's** budget at `:829`, then throws at `:830`.
5. B's admission/completion can now refuse work based on A's usage; exporting B includes the foreign spend.

**Severity boundary:** this source inspection establishes the wrong-state write, but did not inspect an enclosing executor's cancellation/race implementation to prove step 2 occurs in an unmodified production route. Directly awaited inline/conversational calls remain awaited (`:1180-1189,1516-1521`); a provider merely ignoring abort does not itself release `_executing`. Therefore **no HIGH claim** or production incident claim is made. The conditional counterexample must not be reported as an executed end-to-end failure.

**Smallest remedy:** capture the task-budget object alongside the run completion and charge that captured object, including retained accounting for an aborted call if desired. Do not redirect usage to a different task through the mutable orchestrator field. Add a deferred-provider regression proving that a replaced budget is unchanged by an old completion. This recommendation is about task attribution, not guaranteed real-provider billing cancellation or a prepaid concurrent-dollar ceiling.

### MED — Repair re-snapshots mutable caller verification arrays

**Evidence:** `packages/chimera-core/src/session-orchestrator.ts:724-743,755-768,808-809`; `packages/chimera-core/src/services/verification-controller.ts:98-100`.

**Observed source behavior:** initial `executeRun` copies verification commands/output paths, and `runCommandChecks` copies them again. Those are good per-run protections. However, root `execute` retains the original `params` arrays and passes them again through `{ ...params }` when starting repair. The second run therefore snapshots caller mutations made after initial execution began, rather than retaining the first run's contract. The task budget is retained across repair, but the verifier contract is not.

**Exact static counterexample:** call `execute` with `commands = ['node verify-original.cjs']`, positive remaining budget, and `maxRetries: 1`. While the initial provider/check awaits, mutate that same array to `['node verify-weaker.cjs']`. The first run still uses its copied original verifier. If it fails with a nonzero numeric exit code, `:757-760` selects repair; `:765-767` passes the mutated original array and `:809` snapshots the weaker command. The repair therefore does not rerun the same command promised by the repair instruction. Changing the shared output-path array likewise changes the generated-output exclusions between attempts.

**Smallest remedy:** snapshot both arrays once at root `execute` entry and pass those snapshots into both initial and repair runs. Keep the verification controller's local copies. Add one regression that mutates the original arrays after the first call is admitted and asserts identical command/output contracts across both attempts.

**Severity boundary:** this needs a caller that mutates its own supplied arrays; it does not establish that model output has access to those arrays, or an unauthenticated attacker can replace a verifier. No HIGH privilege-escalation claim is made.

## Positive assessments

- Verification is fail closed on missing caller commands, missing registered shell execution, denied/nonzero checks, abort, stale fingerprints, and unsupported symlinked inputs. Commands/output arrays are locally snapshotted, and the workspace is fingerprinted after **each** command, preventing one command's persistent mutation from being hidden by a later command's restoration (`services/verification-controller.ts:98-115,132-146`). Failed diagnostics are bounded/redacted and arbitrary exception text is not retained (`:117-124,137-141`). These checks do not prove continuous filesystem immutability between snapshots.
- Root checkpoint budget restoration validates finite/nonnegative budget fields and persisted spend, preserves cap/baseline/deadline across repairs, and refuses a matching legacy active checkpoint before provider/tool admission (`session-orchestrator.ts:658-675,749-768,789-843`). No new allowance is introduced merely by repair.
- The changed final prose-persistence condition refuses synthesis fallback after a tracked successful write/edit/search-replace or canonical shell action (`session-orchestrator.ts:849-853,1959-1994`). This is deliberately conservative; it does not prove coverage of every possible write-tool alias.
- Workflow changes reuse canonical tool-aware orchestration rather than add another coding loop; explicit tool-enabled calls require that integration and leftover tool calls are refused. Required parallel failures propagate through a shared helper, loop verification requires canonical shell success **and actual numeric exit zero**, absent gate evaluators fail closed, and loop iteration configuration is bounded (`workflow/runner.ts`, changed hunks at `:278-285,360-426,470-475,541-546,623-636`; `packages/chimera-cli/src/workflow-runtime.ts`, changed hunks at `:63-85`). Prior spec-review caveats still apply; no exact prepaid concurrent spending guarantee is inferred.
- Hive's changed implementation intersects subtask tools with the mode-appropriate allowlist, retains existing subtask context, appends scoped parent constraint data, and forwards mode/tool context into coordinator dependencies (`coordinator/deliberation/engine.ts`, changed hunks at `:456-494`; `coordinator/deliberation/types.ts:210-211`; `session-orchestrator.ts:1578-1605`). This assesses changed wiring, not a re-audit of the coordinator/spawner's permission enforcement.
- Removal of duplicate CLI built-in definitions and redundant model-only built-in stages reduces execution paths. No new dependency or generalized abstraction is needed for the recommended corrections.

## Verification and limits

Four source-read operations only:

1. Scoped `git diff` of the changed contracts, CLI wiring, and changed regression-test hunks.
2. `session-orchestrator.ts:400-1049`.
3. Entire `services/verification-controller.ts`.
4. `session-orchestrator.ts:1050-3049`.

Also read the prior review artifact and Git status/stat metadata. Hive/workflow implementations were assessed from changed diff hunks and the prior artifact, not additional whole-file reads. The final orchestrator read ended before unrelated tool-result-message helpers at line 3050; no claim depends on those unread lines. Newly untracked regression tests were not read or executed within this source-read budget. Existing modified regression hunks were inspected, not run.

No implementation/test edits, models, network calls, tests, builds, mutations, native-process inspection, or commits. Other workers' native/shell/release files were excluded from source review. No test/build success is asserted. Only this report was written. Owner follow-up: retain the root verification contract, bind provider accounting to the captured task budget, and run focused regressions including a real enclosing-executor late-result isolation case before asserting production lifecycle isolation.
