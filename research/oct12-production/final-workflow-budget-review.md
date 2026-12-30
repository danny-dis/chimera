# Final workflow and checkpoint budget/lifecycle review

## Verdict

**PASS (static review; lifecycle caveat below)**

Scope: the supplied acceptance criteria for workflow execution, checkpoint budget retention, CLI resume, and root execution lifecycle. Read-only source/test inspection; the only write is this report. No builds, tests, mutation experiments, model calls, network access, or source changes were performed. Test assertions below describe inspected test code, not executed results.

## Exact HIGH blockers

None established in the inspected paths. This is not a claim that all repository behavior or runtime verification is passing.

## Acceptance criteria reviewed

| Criterion | Static assessment | Evidence |
|---|---|---|
| Required parallel branch failure cannot certify workflow success | Fixed on default and reviewer-dependent fan-out paths. Shared helper aggregates required failures; the enclosing required step aborts. Optional failures remain permitted. | `packages/chimera-core/src/workflow/runner.ts:179-185,400-426` |
| Canonical loop verifier and actual zero exit | Uses `run_shell_command` with the configured command and previous output environment; requires tool success and numeric `exitCode === 0`. When `until_bash` exists, a model completion string does not override its failed verification. | `packages/chimera-core/src/workflow/runner.ts:619-636` |
| Loop has a finite iteration bound | Rejects non-safe-integers and values outside 1–100; iteration exhaustion throws instead of returning success. | `packages/chimera-core/src/workflow/runner.ts:534,544-546,564,661-664` |
| Tool-enabled LLM workflows use canonical execution | Explicit `withTools`/`toolLoop` requires an execution-aware caller; unexecuted tool calls are rejected. CLI calls orchestrator and only accepts `done`. | `packages/chimera-core/src/workflow/runner.ts:281-285`; `packages/chimera-cli/src/workflow-runtime.ts:70-86` |
| Caller verification commands and outputs are not dropped | CLI validates provided arrays and forwards both into canonical execute. Checkpoint export retains both under `verificationContract`; CLI resume forwards the saved contract. | `packages/chimera-cli/src/workflow-runtime.ts:76-84`; `packages/chimera-core/src/session-orchestrator.ts:647`; `packages/chimera-cli/src/cli-router.ts:880-886` |
| Plain workflow calls have admission limits | Shared provider counter stops admission beyond 20 calls; shared tracker stops at $10; composed signal bounds workflow to five minutes. These are admission/abort limits, not a prepaid exact-dollar reservation for concurrent in-flight calls. | `packages/chimera-cli/src/workflow-runtime.ts:38-56,106` |
| Checkpoint preserves original cap, spend, baseline, and deadline | Export serializes task budget; restore validates its shape and spend; root execute reuses a matching restored task/mode budget and cannot raise the saved cap through a larger caller cap. | `packages/chimera-core/src/session-orchestrator.ts:635-675,749-754` |
| Expired root checkpoint is rejected before a model/tool call | Injected clock is used for root admission; remaining persisted deadline sets the inner signal; admission checks deadline before provider/tool side effects. | `packages/chimera-core/src/session-orchestrator.ts:448-480,807-825,840-843` |
| Repair does not grant a new allowance | Outer execute constructs the task budget once. Both initial and repair executeRun use its original cap/baseline/deadline. The computed repair `remaining` does not replace that persisted budget. | `packages/chimera-core/src/session-orchestrator.ts:752-768,789-791,807-818` |
| Legacy active checkpoints fail closed | Missing budget marks the original checkpoint task; admission refuses that continuation instead of granting it a fresh allowance. | `packages/chimera-core/src/session-orchestrator.ts:675,749-754,815` |
| CLI restores and executes the same instance | The resume path initializes once, restores that orchestrator, and calls that same variable's execute. The completed-session guard precedes initialization and does not replay actions. | `packages/chimera-cli/src/cli-router.ts:854-861,880-886` |

## Inspected regression coverage

- `packages/chimera-core/src/__tests__/checkpoint-budget-retention.test.ts:6-21`: parameterized $10/$9 and $2/$1.50 continuations reach the original cap, retain cap/baseline on export, then restore and refuse another provider call. This checks two cap cases, not a real process restart or live provider billing.
- `packages/chimera-core/src/__tests__/checkpoint-budget-retention.test.ts:23-31`: expired persisted deadline yields non-done and zero provider calls using the injected clock.
- `packages/chimera-cli/src/__tests__/workflow-runtime.test.ts:13-32`: explicit tool execution and read-only denial inspect actual temporary-file effects when run.
- `packages/chimera-cli/src/__tests__/workflow-runtime.test.ts:35-47`: canonical invocation forwards task, mode, preset, verification command, and generated-output path; `needs_user` maps to workflow error rather than success. Orchestrator itself is mocked in these cases.
- `packages/chimera-cli/src/__tests__/workflow-runtime.test.ts:50-55`: mock provider runs are rejected.
- `packages/chimera-cli/src/__tests__/resume-no-replay.test.ts:5-14`: completed CLI resume neither re-runs nor initializes orchestration.

## Lifecycle and accounting scope

- The deadline claim is specifically about **root canonical model/tool admission** via `executeRun.admit`; it is not a claim that every timer, event timestamp, or auxiliary subsystem uses the injected clock. Workflow runner timestamps still use `Date.now()` and default run IDs use randomness (`workflow/runner.ts:139-145`).
- Persisted budget is selected by exact task and mode. A deliberately new task creates a new budget; CLI checkpoint resume supplies the saved identifiers (`session-orchestrator.ts:749-754`, `cli-router.ts:880-883`).
- The provider guard accounts estimated usage independently from tracker spend and admission takes their maximum, rather than simply trusting returned aggregate cost (`session-orchestrator.ts:816-829`). This does not establish a hard pre-reserved cap across concurrently admitted providers.
- Budget integrity validation, no-replay, and root admission are separate guarantees. Restoring conversation history is not proof of exactly-once replay for unfinished non-idempotent tool calls. That stronger guarantee is outside the supplied fixed-budget criteria.

## Non-blocking review observations

- The reviewer-first path runs its reviewer and listed dependents, but does not run arbitrary additional branches not listed as dependents (`workflow/runner.ts:377-409`). Treat that as a supported configuration contract only if definitions restrict this shape; no in-scope usage proving a new HIGH was established.
- Invalid `config.tasks` is explicitly refused rather than silently ignored (`workflow/runner.ts:363`).
- Shared failure aggregation is a useful simplification. The session orchestrator remains a very large multi-responsibility module; this review does not block solely on existing file size.
- Regression gaps to prioritize: legacy active checkpoint denial, malformed budget payloads, root repair retention, actual active CLI-resume identity/cost retention, and late-provider lifecycle isolation. Existing new cap/deadline tests do not cover all of those.

## Verification limitations and handoff

No test/build status is asserted. Approval for production still requires execution evidence from the owner, including the named retention, workflow, and resume tests. The read helper truncated the initial large orchestrator read; follow-up paginated reads inspected the remaining source before finalizing. Initial discovery used a wrong core directory and an unsupported search expression; both were replaced by exact discovered paths and paginated reads. Only this report was created; no implementation or test file was modified.
