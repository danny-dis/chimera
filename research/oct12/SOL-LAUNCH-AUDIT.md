# Sol — Chimera public-launch source audit

## Verdict and scope

NEEDS_REVISION for the inspected public coding/completion, parallel, budget, restart, and runtime-memory flows. This is a scoped source audit, not whole-system certification. Luna's independently assigned audit is not represented by this report.

Repository: `C:/Users/pc/Documents/projects/chimera`.
Observed branch: `feat/chimera-next-generation-coding-agent`.
Baseline: current dirty root source, preserved. `DOCS/DAILY_DRIVER_STATUS.md:7-67` was read first and its current integration section supersedes the historical checklist. No source/config/test edits, installation, builds, commits, pushes, live provider calls, or credential-file reads were performed. The only authored artifact is this report.

Evidence levels below:
- EXECUTED: existing offline test results observed in this audit.
- SOURCE-CONFIRMED: concrete reachable construction/call-path evidence; proposed reproduction scenarios were not executed against live providers.
- UNPROVEN: explicitly outside the observed evidence; not counted as a confirmed defect.

All repository-relative citations below resolve under the absolute repository path above.

## Executed checks

Workdir: `C:/Users/pc/Documents/projects/chimera`.

```text
node C:/Users/pc/Documents/projects/chimera/node_modules/vitest/vitest.mjs run --root C:/Users/pc/Documents/projects/chimera/packages/chimera-core src/__tests__/completion-evidence.test.ts src/memory/__tests__/runtime-memory.test.ts --pool=forks --maxWorkers=1 --minWorkers=1 --no-cache
```

Observed: exit 0; 2 test files passed; 8 tests passed; duration 10.08 seconds. Vite emitted its CJS Node API deprecation warning. Tests use controlled providers and temporary fixtures, not live inference. No build or root `dist` emission occurred.

Scoped PASS only:
- `completion-evidence.test.ts`: failed, denied, and missing-exit-status checks cannot verify completion; absent checks cannot turn COMPLETE prose into coding success; pre-aborted admission and abort during a tool batch refuse further work. The failed-check case observes a second check invocation, demonstrating bounded retry wiring, not a real model repairing an artifact.
- `runtime-memory.test.ts`: direct extraction through `createRuntimeMemory` persists facts, reopens them, and isolates stores/providers between workspaces. This does not prove the normal orchestrator supplies extraction with its actual transcript.

A local Python orchestration request and later inline inspection command were blocked by the session's approval mode; no output from those attempts is treated as evidence. Inspection continued through the authorized read tools. No LSP/Windows-tool failure was attributed to a model; those broader failures remain controller-owned and outside this scope.

## Reachable seams inspected

- Ordinary `code/debug/oal` actions: `packages/chimera-cli/src/cli-router.ts:728-770` -> `run`, `:472-543` -> `buildRunContext`, `:201-277` -> `SessionOrchestrator.execute`.
- Completion: `packages/chimera-core/src/session-orchestrator.ts:700-745` -> `executeRun` -> delegated/deliberation/inline result -> `completeResult`, `:2115-2132` -> `VerificationController.runCommandChecks`, `packages/chimera-core/src/services/verification-controller.ts:69-113`.
- Repair: `session-orchestrator.ts:726-736` makes one additional run when caller verification has a numeric nonzero exit, time/budget remain, and retries are enabled. This is present; it is not the historical unwired-repair condition.
- Parallel automatic delegation: `session-orchestrator.ts:1022-1051,1432-1443` -> coordinator -> decomposer -> spawner -> text aggregator.
- Explicit public parallel command: `cli-router.ts:772-777,1835-1860` constructs a separate coordinator without the normal context.
- Goal: `cli-router.ts:794-804,1911-1962` builds a normal coding context and executes a solo task with a shared 20-call ceiling and five-minute signal. It is not a persisted goal state machine.
- Resume: `cli-router.ts:825-875`; interactive session selection `:1317-1330`; REPL resume `packages/chimera-cli/src/commands/registry.ts:550-573`.

## Confirmed actionable issues

### SOL-01 — HIGH: ordinary coding commands cannot supply the evidence their completion gate requires, yet unsuccessful results exit successfully

Evidence: `packages/chimera-cli/src/cli-router.ts:728-770` registers `code/debug/oal` without `--verify`. `:535-543` calls `execute` without `verificationCommands`. `packages/chimera-core/src/session-orchestrator.ts:2115-2128` gates these modes through caller checks; `packages/chimera-core/src/services/verification-controller.ts:82` rejects an empty command list. Consequently even a candidate successful coding run cannot achieve independently verified completion through this ordinary path. Running tests as model tools does not populate the caller-owned command list.

Separately, `cli-router.ts:545-559` prints returned `needs_user/error` results without assigning a nonzero exit code; only thrown exceptions enter `process.exit(1)`. Compare the explicit non-done exit handling in `:1901-1907` for goal.

Reproduction by call path: let the ordinary `code` action receive an otherwise successful orchestrator candidate. Its caller command list is empty -> completion downgrades to `needs_user`; `run` prints it and returns normally. An orchestrator-returned error also returns normally. This was not exercised through a live CLI in this audit.

Smallest fix: expose/forward the existing repeatable verification argument on these actions and set exit status from the returned terminal status, reusing goal's existing convention. Do not weaken the core gate or count model prose/tool-test sightings as caller evidence.

### SOL-02 — HIGH: advertised resume/goal behavior is not durable execution recovery

Evidence: `packages/chimera-core/src/session-orchestrator.ts:628-647` exports messages, historical tool results, and `costSpend`; `:651-672` restores messages/history/events/complexity but never restores `costSpend`, a pending-work cursor, verification commands, or run identity/evidence. `packages/chimera-cli/src/cli-router.ts:838-840` explicitly reruns completed tasks. For unfinished tasks, `:860-870` filters to user/assistant messages, drops tool-result messages, and starts a new `execute` with the original task and without saved verification or spend.

The REPL `/resume` implementation only changes mode (`packages/chimera-cli/src/commands/registry.ts:568-573`); TUI session selection likewise changes mode and adds a notice (`cli-router.ts:1317-1330`), without restoring the orchestrator or conversation history. The comment claiming `restoreState` is absent is obsolete; the concrete problem is the missing call/recovery behavior.

Goal executes and disposes a fresh orchestrator (`cli-router.ts:1911-1962`) without saving a checkpoint. Ordinary one-shot `run` also has no save (`:534-560`); the inspected checkpoint save is after a completed REPL turn (`:1807-1809`), not during tool execution.

Exported capability is different: `packages/chimera-core/src/services/durable-execution.ts:64-85,107-114` constructs event-log/idempotency/recovery machinery and leases. Normal CLI construction (`cli-router.ts:264-277`) supplies no durable service container, and `session-orchestrator.ts:499-502` only wires services when explicitly injected.

Concrete failure scenario: interrupt a run after a successful append/write but before the turn checkpoint; resume cannot identify that operation as already completed. An older saved checkpoint can restart the original task with historical text and fresh accounting instead of continuing its pending operation. Duplicate execution is a risk, not an executed duplicate-write observation here.

Smallest launch fix: describe these surfaces honestly as saved-history loading/task rerun, not crash-safe continuation; make interactive resume actually restore history consistently. If durable restart is a launch requirement, connect the existing durable primitives to the shared runtime and preserve operation IDs, spend, verification input, and pending cursor before side effects. Do not add another persistence abstraction.

### SOL-03 — HIGH: public parallel paths do not share a safe coding execution contract

Evidence A — explicit `parallel` is text-only: `packages/chimera-cli/src/cli-router.ts:1848` constructs `CoordinatorEngine({ provider, eventStream })` without tools, executor, workspace, mode, signal, or budget wrapper. `packages/chimera-core/src/coordinator/coordinator-engine.ts:35-46,126-128` consequently has no supplied tools/context. Children can return prose successfully (`packages/chimera-core/src/coordinator/sub-agent-spawner.ts:227-231`), and `packages/chimera-core/src/coordinator/result-aggregator.ts:41-50,81` can mark such results resolved. `cli-router.ts:1853-1860` prints a success checkmark for resolved text, and catches errors without failing the process. This is not verified parallel coding completion.

Evidence B — automatic coding delegation has tools but no isolation: `session-orchestrator.ts:1437-1443` forwards the parent workspace/tools. `packages/chimera-core/src/coordinator/task-decomposer.ts:78-86` does not populate `isolated`, including from model output. The spawner only allocates a worktree when `task.isolated` is truthy (`sub-agent-spawner.ts:206-213`); otherwise children receive the same root. Default coordinator concurrency is four (`coordinator-engine.ts:9-12`). Hive likewise maps providers/tools but not isolation (`packages/chimera-core/src/coordinator/deliberation/engine.ts:443-487`). Aggregation merges text, not Git patches (`result-aggregator.ts:56-84`).

Concrete reproduction scenarios: ask explicit `parallel` to create a file: a resolved answer can occur with no executor capable of creating it. For automatic delegation, use two independent subtasks that edit the same file: both executor contexts name the parent workspace, so there is no branch-based conflict gate before their edits. Lost edits/conflicting contents are not an executed race observation here; shared-root dispatch itself is source-confirmed.

Smallest fix: route public parallel coding through the existing policy-enforced context and completion gate. Until isolated child work and an actual merge-back are connected, serialize write-capable child tasks; keep read-only analysis concurrent. Do not advertise text aggregation as patch merging or turn on worktrees without handling their resulting patches.

### SOL-04 — HIGH: orchestrator wrappers discard child cancellation signals; hive also omits the parent signal at coordinator construction

Evidence: `packages/chimera-core/src/coordinator/sub-agent-spawner.ts:194-199,219-225,235-241` creates a child controller/deadline and supplies its signal to provider/tool execution. But the reachable wrappers in `packages/chimera-core/src/session-orchestrator.ts:780-784,792-795` overwrite `options.signal` and `context.signal` with the parent `executeSignal`. The child timeout can therefore settle `executeOne` through its timeout race (`sub-agent-spawner.ts:260-268,309-315`) while the underlying provider/tool receives an un-aborted parent signal.

Hive construction additionally omits `signal` from `toolDeps` (`packages/chimera-core/src/coordinator/deliberation/engine.ts:478-485`), while `CoordinatorEngine` derives its signal only from that field (`coordinator-engine.ts:35-39`). Its orchestration waits therefore do not receive the parent cancellation channel even though role-provider wrappers may observe it separately.

Concrete source-level reproduction: supply a signal-aware provider/tool whose task lasts beyond the child's timeout while the parent remains active. Observe the child status settle but the signal passed to the underlying operation remain the parent signal, not the aborted child signal. No long-running child process was started in this audit.

Smallest fix: compose caller/child and parent signals in the shared wrappers rather than replacing the caller's signal; forward the engine signal into hive's coordinator dependencies. Preserve the existing post-await abort checks. A Promise race alone does not cancel its losing operation (`packages/chimera-core/src/utils/abort.ts:9`).

### SOL-05 — HIGH: dollar caps are retrospective stops, not admission limits for in-flight work

Evidence: `packages/chimera-core/src/session-orchestrator.ts:772-784` checks completed spend before calling a provider and adds its cost only after the response. It makes no reservation or estimated upper-bound admission. Multiple parallel children enter independently before any response updates spend (`packages/chimera-core/src/coordinator/sub-agent-spawner.ts:117-156`). The gate can prevent a later reviewer/check and refuse `done`, but it cannot prevent already admitted spend.

Concrete reproduction by controlled call path: hold several provider completions behind a barrier while remaining cap is positive. Each sees identical completed spend and enters; release expensive completions together. Their combined charges can exceed the cap. A single expensive request can also exceed remaining cap before the next admission check; the inspected existing regression at `packages/chimera-core/src/__tests__/completion-seam.test.ts:83-95` tests the subsequent refusal, not prospective admission (that file was read, not run).

Goal's call counter (`packages/chimera-cli/src/cli-router.ts:1923-1933`) is a real separate ceiling for its writer/reviewer requests, but it does not establish a dollar ceiling.

Smallest launch fix: label the dollar value as a post-response stop threshold unless hard admission is implemented. For hard budgets, reserve a bounded request cost atomically in the existing admission seam and reconcile actual spend; require an explicit unknown-price policy. Serializing requests alone does not bound one request's cost.

### SOL-06 — MEDIUM: valid verification commands that generate files are rejected as stale

Evidence: `packages/chimera-core/src/services/verification-controller.ts:17-32` fingerprints the whole workspace except a short fixed denylist; generated `dist`, coverage, caches, snapshots, and other ordinary check outputs are not excluded. `:85-103` captures before running all checks and demands identical workspace content afterward.

Concrete reproduction scenario: use a successful caller-owned build/coverage/check command that writes a generated file under the workspace. Even when `result.success` is true and `exitCode` is zero, the second fingerprint differs -> `Verification is stale: workspace changed during checks` -> coding result is not done (`session-orchestrator.ts:2128-2130`). No build was run here, as requested. The existing mutation-staleness test is at `packages/chimera-core/src/__tests__/completion-seam.test.ts:47-56`; it was inspected, not executed.

Smallest fix: distinguish declared check outputs from protected verification inputs in this existing fingerprint seam, using established project output paths. Keep verifier/source tampering detection; do not ignore arbitrary changed files or disable the staleness guard. Large-workspace synchronous hashing is a known ceiling, not separately established as a launch blocker in this audit.

### SOL-07 — MEDIUM: runtime extraction is constructed but receives an empty/stale transcript on the primary CLI path

Evidence: `packages/chimera-cli/src/cli-router.ts:264-275` now calls `createRuntimeMemory`; `packages/chimera-core/src/memory/runtime-memory.ts:8-18` constructs extraction, recall, and dreaming. This corrects the historical blanket unwired-memory finding. Recall is actually invoked at `packages/chimera-core/src/session-orchestrator.ts:902-912`.

However `_writerMessages` begins empty (`session-orchestrator.ts:435`), and assignments found in this seam are checkpoint restoration (`:652-653`) and the inline fallback writer (`:1114-1141`, later inline compaction/appending). The normal registered CLI takes the deliberation branch and returns (`:1064-1084`) before those inline assignments. Its completion handler calls extraction with `_writerMessages` (`:1980-1987`) without synchronizing the deliberation conversation. Delegation returns even earlier (`:1043-1051`). `packages/chimera-core/src/memory/auto-extract.ts:90-95` immediately skips an empty/already-consumed list.

Concrete reproduction scenario: a fresh registered CLI context completes a non-delegated primary deliberation task containing a durable user preference; the extraction service receives an empty list and makes no extraction request. Reusing an orchestrator after inline fallback can instead provide old messages. The executed memory test supplies messages directly and therefore does not cover this integration defect.

Smallest fix: feed the actual turn transcript, or at minimum the current user turn and unified response, to the existing extraction service from the common terminal seam; ensure its cursor corresponds to that transcript. No new memory subsystem is needed. Dream scheduling is constructed but sustained consolidation behavior was not certified here.

### SOL-08 — MEDIUM: a failure can fabricate a successful-write narrative from pre-existing source files

Evidence: `packages/chimera-core/src/session-orchestrator.ts:1402-1409` uses task write keywords plus `countSourceFiles(workspaceRoot) > 0` to select the message `File(s) written but final synthesis/aggregation failed ...`. This is a repo-wide pre-existing-file count, not evidence that this run wrote anything. It returns `needs_user`, not `done`, so this is false action reporting rather than a false terminal-success status.

Concrete reproduction scenario: start a create/implement task in any populated source workspace and make its provider fail before the first write. The catch path can announce files written merely because older source files exist. No live failure injection was performed here.

Smallest fix: reuse current-run mutation evidence or a before/after target snapshot already present at `session-orchestrator.ts:756`; otherwise report the actual failure without asserting any write. Keep the honest non-done terminal status.

## Failure/done answer and acceptance limits

The inspected coding completion gate does not accept reviewer PASS, COMPLETE prose, missing checks, denied checks, or numeric failed checks as independently verified `done`. The executed narrow tests support that claim. Result cost is reconciled with observed wrapper spend and the outer seam emits a final response (`session-orchestrator.ts:725,738-741`).

Nevertheless a returned failure can look successful to shell automation through the ordinary CLI exit status (SOL-01); explicit parallel can label text-only work resolved without artifact evidence (SOL-03); and the catch path can falsely narrate completed writes (SOL-08). A green arbitrary command is not proof that all requested requirements are satisfied: the caller remains responsible for choosing meaningful checks. No live false-done artifact was reproduced in this audit.

DurableExecution is an exported library capability, not proof that normal CLI runs or goals use crash recovery. Direct persistent memory is working in the offline test, but extraction integration has the separate transcript defect above. Current-source repair exists, but live failed-check recovery, provider transport cancellation, sustained concurrency, idempotent restart, all presets, daemon execution, LSP ownership, and Windows process cleanup were not certified.

Package manifests point consumers at built `dist` (`packages/chimera-core/package.json:5-6`; `packages/chimera-cli/package.json:21-25`). The tests exercised current local TypeScript paths and existing dependency resolution, not a freshly built public package. This audit intentionally did not rebuild or assert root `dist` matches source.

## Minimal launch gates

1. Forward caller verification and truthful exit status through ordinary coding entry points.
2. Keep parallel coding under the shared permissions/completion contract; serialize shared-root writers until actual isolation and merge are connected.
3. Preserve child cancellation and define dollar-budget behavior honestly or implement bounded admission in the existing seam.
4. Fix generated-output verification and current-turn extraction inputs without weakening protected-input evidence.
5. Either demonstrate durable continuation with the existing primitives or explicitly narrow launch language to history loading/task rerun and bounded non-durable goals.
6. Remove unsupported successful-action claims from error paths.

No fixes were applied. The passing checks above are scoped positives, not a public-launch approval.
