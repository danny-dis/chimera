# Final workflow/restart review

Verdict: FAIL (NEEDS_REVISION)
Scope: remaining HIGH issues only; required parallel-branch propagation excluded (parent-owned).
Method: bounded source review; no source edits, test mutations, or live model calls.

## HIGH 1 — Resuming an unfinished task renews its budget instead of retaining it
Evidence:
- `packages/chimera-core/src/session-orchestrator.ts:629-648` exports provider spend, but not the task's original cost cap, spend baseline, consumed call budget, or deadline.
- `packages/chimera-core/src/session-orchestrator.ts:651-679` restores spend totals and state, not the remaining task budget.
- `packages/chimera-cli/src/cli-router.ts:880-887` continues the checkpoint task without a retained `costCap`.
- `packages/chimera-core/src/session-orchestrator.ts:763-766` defaults that execution to $10 and resets `_spendBaseline` to the already-restored total.
- `packages/chimera-core/src/session-orchestrator.ts:788-793` admits work against spend *since that new baseline*, not spend already consumed by the resumed task.
Observed consequence: a task interrupted after spending $9 receives another $10 on resume; an original custom cap is also lost. Repeated restart/continue cycles can defeat the task cap even though displayed cumulative spend is restored.
Minimum remedy: checkpoint and restore a task-owned budget contract; resume with the original task baseline/cap or explicitly computed remaining allowance. Preserve any task-wide call/deadline limits rather than creating a new allowance for the same unfinished task.
Regression check: checkpoint an active task with $9 consumed under a $10 cap, restore, then prove admission stops once its remaining $1 is consumed; also cover a nondefault cap and repeated resume.

## HIGH 2 — Workflow coding steps drop the caller's generated-output verifier
Evidence:
- `packages/chimera-cli/src/workflow-runtime.ts:74-84` extracts and validates only `ctx.inputs.verificationCommands`; the canonical `orchestrator.execute` call forwards commands but no `verificationOutputs`.
- `packages/chimera-core/src/session-orchestrator.ts:723-724` exposes both verification inputs as the execution contract.
- `packages/chimera-core/src/session-orchestrator.ts:783-785` creates `generatedOutputs` from `params.verificationOutputs`, defaulting to an empty list when omitted.
- `packages/chimera-cli/src/cli-router.ts:545-546,885-886` forwards both inputs on ordinary execution and checkpoint continuation, demonstrating the workflow path's asymmetry.
Observed consequence: a tool-enabled workflow invoked with a caller-owned output list in its inputs can complete without checking those required outputs, because the coding runner receives an empty output contract. Passing commands alone does not retain required generated-file/export checks.
Minimum remedy: validate and forward the workflow's caller-owned `verificationOutputs` alongside commands; reject malformed contracts rather than silently discarding them.
Regression check: invoke a tool-enabled workflow with a required generated output that is missing, while commands otherwise pass; completion must fail. Assert the execution seam receives both lists unchanged.

## Reviewed concerns not elevated to HIGH
- Provider failures in loops are no longer swallowed: `packages/chimera-core/src/workflow/runner.ts:589-611` emits failure and rethrows; `:665-668` throws on iteration exhaustion; `:179-185` fails required top-level steps.
- Workflow provider admission and abort wrapping are present: `packages/chimera-cli/src/workflow-runtime.ts:38-55,88-104` applies the shared call/time/spend checks and abort wrapper. This does not fix restart budget retention above.
- Checkpoint continuation explicitly forwards saved command/output verification lists at `packages/chimera-cli/src/cli-router.ts:885-886`; do not report that repaired path as dropping its verification contract.
- `restoreState` itself has no resume-hook dispatch (`packages/chimera-core/src/session-orchestrator.ts:651-679`). Hook behavior across all callers was not established within the bounded review, so no separate HIGH hook finding is claimed.

## Verification and limits
- Findings are source-grounded control-flow defects, not live-provider reproductions.
- No tests were executed; no claim is made that the existing suite passes or reproduces these cases.
- Four source-inspection batches were used; the first encountered abbreviated package paths and subsequent inspection resolved the actual `chimera-*` paths.
- Only this report was written. Excluded parallel-branch handling requires the parent's independent acceptance decision.
