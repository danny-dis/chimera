# SOL — reliable coding loop research (research only)

Retrieved/audited: 2026-10-11, local UTC+03:00. Main HEAD independently confirmed: 0624d6b6869f2f77602db2b18fb6dc097ff17352, branch feat/chimera-next-generation-coding-agent.
Scope: shared tool loop, actual orchestrator/executor callers, completion evidence, cancellation/deadline/budget admission, compaction, retries, bounded repair, recovery. No agents spawned; no implementation, installs, commits, branch changes, secret reads, or profile edits. Only this report intentionally written.
Paths without a worktree prefix refer to main HEAD source. WIP means .worktrees/daily-core unless otherwise stated. WIP is not integrated and can change after this audit.

## Decision

Harden the existing production path. Do not introduce another coding-loop framework or attach every exported service.
The current daily-core WIP corrects several first-controller blockers, but still demonstrably reports done without executed acceptance checks. It is not ready to integrate as a daily-driver reliability claim.
The shortest holding solution is one admission policy at the existing provider boundary, one truthful completion gate across all return paths, and protocol-safe shared tool execution. Preserve read-only and legitimately unchanged outcomes.

## Evidence actually exercised

- Read research/CHIMERA-DAILY-DRIVER-RESEARCH.md and research/CORE-CONTROLLER-REVIEW.md before lane discovery.
- git status/branch/rev-parse confirmed main HEAD and existing modified AGENTS.md/CLAUDE.md; those were not touched.
- Inspected daily-core tracked diff and untracked regression tests/parser; also compared daily-cli/daily-tools diffs and their relevant WIP source.
- Executed existing WIP tests against production functions with deterministic injected providers/tools, not live APIs:
  node node_modules/vitest/vitest.mjs run --root .worktrees/daily-core/packages/chimera-core src/__tests__/controller-core-boundaries.test.ts src/__tests__/controller-core-fresh-spec.test.ts --pool forks --maxWorkers 1 --minWorkers 1
  Exit 1: 11 passed, 2 failed; one test file passed and one failed. Runtime reported Vitest 2.1.9 and duration 42.61s.
- All five controller-core-boundaries tests passed: pre-abort prevents initial tools; owned signal forwarded to ordinary loop provider/tools; cancellation during actual backoff prevents retry; recorded inline writer spend closes reviewer admission; zero-cost conversational admission refuses a call.
- Both failures are remaining false-success defects: inline coding with no artifact/check returned done (fresh-spec.test.ts:27–34); broken app.py passed through the completion mapper without a check and returned done (:37–49).
- The other six fresh-spec cases passed, covering four malformed reviewer records, one valid record, and Trio normalization escalation preservation.
- Earlier focused invocation through .worktrees/daily-core/node_modules/vitest/vitest.mjs timed out at 120s without usable results; the successful root runner invocation above is the evidence, not that timeout.
- GitNexus query cancellation completed but returned mostly workflow schema definitions, not a useful loop call graph. A multi-word query failed argument parsing; context runAgentToolLoop timed out at 90s. No successful fresh impact-size claim is made. Source caller searches supplied the reachability evidence instead.
- A proposed inline source-transpilation compaction probe was blocked by terminal approval policy. No runtime compaction result is claimed; findings below are source-only.
- No whole suite, build, clean install, live model coding task, actual session interruption/resume, or subprocess-tree acceptance test was run by this specialist.

## Reached production paths, not just exports

1. CLI buildRunContext constructs SessionOrchestrator with tools and registry (packages/chimera-cli/src/cli-router.ts:337–429). Registry presence normally selects deliberation before inline fallback (packages/chimera-core/src/session-orchestrator.ts:995–1022).
2. execute also has independent conversational (:949–951) and delegated (:967–983) exits. These must obey the same terminal-state/admission policy; fixing inline alone misses normal paths.
3. Solo, Duo, Trio, Fusion reach runAgentToolLoop at coordinator/solo-executor.ts:209, duo-executor.ts:283, trio-executor.ts:214, fusion-executor.ts:218. DeliberationEngine receives the shared tools/root at session-orchestrator.ts:1473–1503.
4. SubAgentSpawner does NOT currently reuse runAgentToolLoop despite the loop header claiming it was extracted from the spawner. It has another bounded loop at coordinator/sub-agent-spawner.ts:225–271, calls runToolCalls at :251, and returns success at :293–296 regardless of failed tool results. Follow actual code, not the extraction comment.
5. Inline fallback still owns separate executeToolCalls/buildToolResultMessages (session-orchestrator.ts:2828–2990). Its tool-output guard/lint/LSP hooks are not automatically present in the deliberation shared helper.
6. packages/chimera-core/src/index.ts:109 exports DurableExecution; services/service-container.ts:19,34 describes it by type. Constructor searches across packages found only tests for DurableExecution, CodingLoop, EvidenceCollector, RepairLoop. These are not evidence of daily-path adoption.
7. EvidenceCollector records caller-supplied verdicts and checks every supplied item (:35–42,87–90); it neither executes checks nor binds them to current content. CodingLoop is phase bookkeeping with isSuccessful based on deliver/errors (:129–171), not an acceptance-command driver. RepairLoop offers decisions/bounds (:239–291), not executed repair. Wiring them alone cannot fix completion.
8. Existing dependencies suffice: core/package.json:14–23 has workspace context/domain/providers, Zod, and Node typings/Vitest. Use these and Node hashing/timers/signals, not a new harness dependency.

## WIP: corrections worth retaining, and limits

- Main completeWithRetry retries all thrown failures and sleeps without cancellation (coordinator/agent-tool-loop.ts:243–268). WIP forwards owned signal to provider.complete, refuses AbortError, and makes backoff abortable (:250–284).
- WIP adds pre-abort rejection before initial tool execution (:330–333), ordinary runToolCalls signal propagation (:390–400), and orchestrator → deliberation → four executor loop signal plumbing. Five boundary tests now pass. This supersedes CORE-CONTROLLER-REVIEW.md:12–15 for those specific boundaries; it does not prove end-to-end cancellation.
- WIP parseReviewVerdict validates the whole enum/confidence/findings record and fails closed (coordinator/review-verdict.ts:38–85), reused in orchestrator review paths and Trio. It accepts the legacy issues field as a findings alias. Parser/fresh-spec cases establish invalid records cannot PASS.
- WIP Trio uses explicit reviewer verdicts rather than absent-issues PASS; engine normalization now preserves needsUserEscalation/escalationReason (tracked diff at deliberation/engine.ts). This repairs propagation into DeliberationResult, not necessarily enforcement by its final mapper.
- WIP finalize no longer lets file presence suppress synthesis escalation (session-orchestrator tracked diff, main :1998–2011). Keep this correction.
- WIP snapshotTarget/targetChanged hashes the one task-extracted target using Node SHA-256 (coordinator/path-from-task.ts:66–103). This improves same-size/mtime and identical-content detection, not verification or multi-file change coverage. Unreadable hashes still fall back to stat comparisons.
- WIP initializes cap and recorded-spend baseline per execute and checks actual CostTracker spend before inline calls and conversational calls (session-orchestrator.ts:715–716,1405–1411,2477–2492). Boundary probes pass. This is a stop-after-spend check, not reservation or a hard ceiling; regular executor calls and loop retries do not call this gate.
- Daily-cli WIP extracts adaptProvider into provider-adapter.ts and improves shared policy construction. Its adapter retains important defects below. Daily-tools WIP shell adds pre-abort rejection, explicit env, containment, owned PID tree cancellation/deadline handling (tools/shell.ts:94–124,153–235); source reviewed, tree behavior not independently tested here.

## Remaining blockers and smallest fixes

### P0 — completion is mutation/review, not current-artifact verification

Main mapper converts changed file to done even for degraded or low-confidence deliberation (session-orchestrator.ts:1777–1805). WIP preserves this logic at :1792–1820. The broken-app mapper test fails on current WIP.
Main inline returns done after reviewer output (:1209–1211,1319); WIP's stricter verdict does not make PASS a test execution. The no-artifact inline production test still fails.
Main final prose recovery writes after deliberation/review and then unconditionally sets done (:1864–1890); this block is unchanged in the inspected WIP diff. Any check conducted before that write would be stale. Additional late writes exist in executor prose fallbacks and shared loop path correction.
WIP carries explicit escalation through normalization, but the unchanged mapper status logic does not consult delib.needsUserEscalation. Preserving a flag without enforcing it cannot prevent a changed-file PASS override.

Minimum fix:
- Separate reviewer opinion from check evidence; keep review events compatible but never interpret them as executed verification.
- One completion predicate must apply to inline, deliberation, delegated, conversational/read-only results as appropriate, and late prose recovery. Failed/degraded/escalated or unresolved-tool states cannot be promoted by mutation.
- For coding tasks requiring checks, record run ID, acceptance criterion/check ID, command, cwd, exit code, bounded output/reference, timing, and content revision. Evidence must come from actual tool execution, not JSON authored by a model.
- Bind successful checks to exact artifact content including relevant changed/new/deleted files and check dependencies (tests/config/lockfiles). HEAD alone misses dirty and untracked changes. The existing single-target snapshot is insufficient.
- Small initial conservative rule: invalidate all task check evidence after any filesystem/shell mutation, then recheck after the final write/merge. Detect external changes with content fingerprints; treating every shell invocation as potentially mutating is acceptable until explicit safe classification exists.
- Capture pre/post verification fingerprints too: a test which rewrites a snapshot/source can stale itself. If relevant content changes during the check, recompute and rerun or report unverified.
- Never finalize done because hallucinated_paths_corrected was emitted; main loop :595–603 emits it upon calling a correction tool, without checking success or rereading the report.

No-op/read-only distinctions:
- An already-correct patch request can legitimately finish unchanged only after its acceptance checks establish the requested behavior; no diff is not itself success or failure.
- Read-only explain/review tasks finish from grounded observations with no write requirement and without falsely claiming test execution. Do not require a source diff or arbitrary npm test for them.
- Deletion/multi-file/command-only tasks need task outcomes, not one filename parsed from prose. Mapper currently treats every code/debug task as expecting that file (:1786,1805).
- Shared loop sends FILE_NUDGE whenever wroteFileCount is zero, without testing wantsFiles (agent-tool-loop.ts:411–414). Thus a read-only read can be nudged to create files. Make the nudge task-aware; do not manufacture edits to satisfy a counter.
- Main snapshot/mutation counters use statFile mtime/size (:34–43,385–393). WIP improved task-target snapshots but these counters remain stat-based; do not use them as verification evidence.

### P0 — cancellation/deadline ownership stops before several real callers

WIP ordinary loop signal forwarding works, but forced writes still omit signal (agent-tool-loop.ts:527–534), as do last-resort persistence/path-fix tool batches (main :543–552,595–602, unchanged by WIP signal diff). Broad best-effort catches swallow aborts and can continue fallback work (main :526–528,554–555,606–607).
runToolCalls accepts signal but never rejects before each tool (:104–117). If tool A aborts the run, tool B is still dispatched. Its retry guard only stops a retry, not the next initial execution.
WIP Solo callPeer initial writer/thinker/reviewer uses withRetry/provider.complete without signal (:407–410); signals were only attached to the later shared writer loop. Audit Duo/Trio/Fusion stages equivalently, including synthesis/reviews and parallel starts.
SessionOrchestrator.execute has no caller signal parameter (main :696–711), creates a local controller/timeout (:722–729), and catches delegation/deliberation failures then falls back to more work (:984–1021). Cancellation/deadline/budget denials must be terminal rather than fallback reasons.
Spawner's withTimeout only rejects a wrapper promise (:360–366), leaving provider work running. Timeout is refreshed per model round (:229–233), not one task deadline; tool/prose/merge work has no signal. finally attempts merge even on error/timeout (:309–318).

Minimum fix: accept caller signal plus one absolute task deadline, compose once, carry through provider adapter/all stages/helper/prose path. Reject admission immediately before each operation; rethrow terminal stop reasons through best-effort/fallback catches. Stop and await owned children before concluding cancellation, merging, or starting an inline replacement. Clean up listeners/timers. Worktree isolation is not a process cancellation mechanism.

### P0 — provider adapters break signal and tool-call protocol

Actual normal CLI adaptProvider strips options.signal and toolChoice (cli-router.ts:114–120), drops camelCase toolResultId and toolName (:68–78). Shared solo loop supplies that camelCase result ID with a payload not containing toolCallId (agent-tool-loop.ts:215–224), so ordinary solo result linkage disappears at the adapter.
Daily-cli extracted provider-adapter.ts:18–29,56–62 retains those defects. It also drops provider pricing/model metadata when returning only complete, complicating exact cost accounting.
Fallback adapter reads both result ID forms and toolName (fallback-provider.ts:48–63), but accepts only nested snake-case assistant functions (:65–72), not shared solo camelCase or flat Trio calls. It likewise strips signal/toolChoice (:77–83). Fixing normal adapter alone leaves the preferred multi-provider route broken.

Minimum fix: reuse one existing adapter/mapping for normal/fallback/eval/workflow callers; preserve canonical calls, IDs, tool names, all relevant options, pricing/model identity. Normalize once at the boundary, validate IDs/names/argument objects, return a correlated tool error for bad arguments rather than repeating a provider request because local JSON.parse failed. Do not silently fabricate IDs or skip malformed calls while retaining an unmatched assistant call. Test complete call → tool result → next request, not only final content.
Shared loop follow-up options in Solo omit tools/system context carried by initial call (solo-executor.ts:209–227). Preserve original instruction/task/tool capability history and append every turn. Initial system/tool definitions should not only reappear in forced-write recovery.

### P1 — budget/retry/repair bounds are fragmented

CostTracker emits alerts, not admission (cost-tracker.ts:20–24,44–74); its remaining scopes all subtract one accumulating spend value (:39–42). BudgetController's generic fixed estimates/thresholds (services/budget-controller.ts:31–45) are not a reason to add it to the live path.
WIP inline actual-spend gate is useful but cannot prevent an expensive first call or concurrent overspend. Shared loop accounts successful usage after calls (agent-tool-loop.ts:416–419); no per-attempt reservation/gate exists. Path-fix completion usage is not added to returned token totals (:575–603).
Main shared retry retries every error; WIP excludes abort but still retries auth/schema/permission/permanent failures. Write helper retries every failed write tool once, including nontransient denials and potentially partially-applied non-idempotent edits (:119–133).
Existing @chimera/providers withRetry is already used by executor/spawner stages; avoid yet another retry engine. The separate service RetryPolicy defaults to retry-all (:21–28) and has no signal in execute/sleep (:58–87,122–123), so merely substituting it is not a solution.
Repair today means forced writes/prose/path fixes and LLM opinions, not acceptance failure → repair → recheck. Round caps return outstanding calls without a typed exhausted result (agent-tool-loop.ts:353,611–620); last-response content can look finished despite pending work.

Minimum fix: one per-run admission callback at provider boundaries, including initial calls, every retry, review/synthesis, loop/force/path-fix, and workers. Check cancellation/deadline, remaining call/token allowance, recorded spend plus in-flight reservations; reconcile actual usage on success and known partial failure. Unknown USD pricing must remain unknown; subscription quota/tokens are still resources. Serialize/reserve parallel admission synchronously. Validate finite nonnegative limits.
Use existing provider error types/retry utility; retry only transient transport/429/5xx, honor Retry-After within deadline, no replay after local protocol decoding failure or terminal denial. Tool retries require an explicit transient classification and idempotency/postcondition, not the word write.
Use the existing loop for a small bounded acceptance-driven repair: failed output → corrective turn → final artifact recheck, bounded by attempts and the same deadline/call/token/cost admission. Stop on repeated unchanged failure; return needs_user/unverified with evidence when blocked. No role escalation ladder is required for the first daily-driver patch.

### P1 — compaction misses the main loop and can damage protocol

Shared loop copies/appends messages indefinitely within its round budget and serializes unbounded tool results (agent-tool-loop.ts:219,312,370–419); no compaction call is present.
Inline compacts _writerMessages but sends maskedMessages built from writerMessages plus only the current response/results (session-orchestrator.ts:1080–1089,1127–1170). It neither appends full tool rounds into the compacted buffer nor sends that buffer. Earlier rounds are lost while compaction events can describe a different transcript.
ContextCollapse replaces more than three consecutive tool results with one anonymous tool message (packages/chimera-context/src/compaction/context-collapse.ts:20–35,45–59); corresponding assistant calls remain. This is protocol-invalid if sent as a tool-capable history. MicroCompact preserves message fields by spread (:24), but content truncation can remove failure/exit details. Snip can also shorten task/system messages (snip.ts:15–36).

Minimum fix: one authoritative transcript per real loop; compact the actual next provider input at existing model/tier limits, reserving output/tool-definition tokens. Start with tool-result content budgeting preserving every call ID/result pairing and recent outcomes; disable anonymous collapse for tool protocols. Keep task, user constraints, acceptance criteria, evidence validity, last error and pending calls outside lossy summarization. Store full bounded-output references only if the model has a reachable retrieval tool; a reference alone is not context.

### P1 — recovery is context restoration, not step continuation

Main exportState saves _writerMessages/tool history/events/costSpend (session-orchestrator.ts:624–644); restoreState restores messages/history/events but not spend/evidence/pending execution cursor (:647–668). Deliberation shared transcript is not assigned to this exported buffer.
CLI resume feeds only user/assistant history, dropping tool results (:997–1010), and reruns completed tasks (:978–981). It is not exactly-once recovery and can leave assistant tool calls orphaned or replay already-completed side effects.
Unreached RecoveryManager labels runs resumed merely from a valid checkpoint (services/recovery-manager.ts:104–125), without executing resumption or excluding completed terminal events. Do not wire it and advertise recovery.

Minimum fix: checkpoint the actual production transcript and task progress after settled tool batches/checks, preserve cost/call usage and validity fingerprints, distinguish pending from completed operations, and never silently rerun a completed task. On resume reconcile workspace/content and invalidate stale evidence. For an uncertain shell/network side effect, inspect its postcondition or ask the user; do not replay automatically. Reuse current checkpoint storage before proposing a second durable runtime.

## Primary sources retrieved on 2026-10-11

S1 https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents — successfully extracted. Sections The long-running agent problem, Incremental progress, Testing, Getting up to speed: compaction alone is insufficient; recoverable artifacts and end-to-end acceptance prevent premature completion. Their web-app initializer/commit practices are an example, not authorization for Chimera to auto-commit.
S2 https://www.anthropic.com/engineering/building-effective-agents — successfully extracted; search also returned the primary page. Simplest effective solution first, environmental ground truth, stopping conditions, careful tool interfaces. Current page notes its December 2024 tooling landscape has changed; use its principles, not its framework list as a contemporary prescription.
S3 https://openai.com/index/harness-engineering/ — successfully extracted, dated February 11, 2026. Give a map rather than giant instructions; make behavior observable; enforce invariants mechanically and validate applications. It explicitly cautions its repository-specific autonomy does not automatically generalize. No benchmark or superiority claim for Chimera follows.
S4 https://developers.openai.com/codex/multi-agent — extraction redirected to https://learn.chatgpt.com/docs/agent-configuration/subagents, successfully read. Current guidance: parallel agents consume more tokens, start with read-heavy independent work, handle write conflicts carefully, inherit sandbox/permission policy. Implication: shared parent admission and final merged-artifact recheck, not worker-count-driven quality claims.

## Minimal integration order and executable acceptance criteria

1. Controller inventories WIP/untracked helper imports and reconciles file ownership; retain validated parser, hash snapshot, cancellation, policy/shell corrections. Do not copy only tracked diffs and lose review-verdict.ts/provider-adapter.ts. Re-run graph impact with bounded working tooling before edits.
2. Fix adapter protocol/options and terminal cancellation/admission across all actual calls first; integrate tools tree-cancellation with core owned signals. Require pre-abort zero model/tool calls and mid-batch abort no tool B. Cancel during initial model, retry sleep, forced write, review, worker, shell descendant; no continuing fallback/merge or surviving owned process tree.
3. Add truthful executed-check evidence/completion across all terminal returns, then bounded repair/recheck. Require changed broken file + PASS => not done; absent/malformed review => not verified; failed/missing acceptance check => not done; passing check then later edit/prose recovery/worktree merge => stale until recheck. Correct no-op + passing acceptance => unchanged done; read-only analysis => zero mutations and no file nudge.
4. Unify transcript and bounded tool-result compaction; checkpoint that same settled state. With a strict deterministic provider, exercise multiple tool batches including four results: every call has exactly one matching result, retained names/IDs/options, earlier task context preserved, input below configured model budget. Resume does not replay a confirmed completed append/network action; external source edits invalidate restored checks.
5. Budget matrix: cap=0 across conversational/solo/duo/trio/fusion/delegation => zero admissions; crossed spend => zero further calls; retries and force/path correction count; simultaneous workers cannot overbook reservation/call/token cap. 401/schema/permission => no retry, 429/5xx => bounded retry within remaining deadline. Exhausted pending tool calls => explicit incomplete result, never done.
6. Immediate regression command: the exact focused Vitest command under Evidence actually exercised must become fully green. Add focused cases to existing test files for missing boundaries; then controller runs pnpm --filter @chimera/core run typecheck and relevant core/CLI/tools/context tests/build. Full suite and live scratch-repo coding corpus remain controller release gates, not this report's results.

## Proposed implementation file ownership (concrete; agree before editing)

SOL/core loop owner:
- packages/chimera-core/src/coordinator/agent-tool-loop.ts
- packages/chimera-core/src/coordinator/tool-execution-helper.ts
- packages/chimera-core/src/session-orchestrator.ts
- packages/chimera-core/src/coordinator/review-verdict.ts (reuse WIP helper)
- packages/chimera-core/src/coordinator/path-from-task.ts (reuse WIP content hash)
- packages/chimera-core/src/coordinator/solo-executor.ts, duo-executor.ts, trio-executor.ts, fusion-executor.ts, trio-types.ts
- packages/chimera-core/src/coordinator/deliberation/engine.ts and types.ts
- packages/chimera-core/src/coordinator/__tests__/agent-tool-loop.test.ts and WIP agent-tool-loop-cancellation.test.ts/path-from-task-content.test.ts
- packages/chimera-core/src/__tests__/controller-core-boundaries.test.ts, controller-core-fresh-spec.test.ts, reviewer-verdict-validation.test.ts (retain/integrate useful WIP probes)
Explicit coordination, not concurrent ownership:
- Parallel-agent owner: coordinator/sub-agent-spawner.ts and coordinator-engine.ts; SOL supplies admission/terminal-result contract and final evidence gate.
- CLI owner: packages/chimera-cli/src/provider-adapter.ts, fallback-provider.ts, cli-router.ts (adapter propagation, caller cancellation, checkpoint/resume), eval-runner.ts and commands/workflow.ts adapter reuse.
- Tools owner: packages/chimera-tools/src/tool-executor.ts, tools/shell.ts, permission/path-restrictions.ts; SOL must not duplicate child cancellation or policy enforcement.
- Context owner: packages/chimera-context/src/compaction/context-collapse.ts, pipeline.ts and focused protocol tests; simplest first patch may bypass anonymous collapse rather than redesign compaction.
- Controller: memory recurrence WIP files/tests, integration and full/live acceptance. This lane proposes no ownership of standalone CodingLoop/EvidenceCollector/DurableExecution/RepairLoop services; leave public exports intact and defer service cleanup.
