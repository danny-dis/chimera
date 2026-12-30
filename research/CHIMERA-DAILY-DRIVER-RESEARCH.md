# Chimera daily-driver research

Research date: 2026-10-09 (local UTC+03:00). Audited commit: `0624d6b` on `feat/chimera-next-generation-coding-agent`.

## Verdict and scope

Chimera has substantial working implementation, but it is not yet demonstrated safe and reliable enough for unattended daily coding. The best next step is to harden the existing execution path, not build another orchestration framework. A green build proves compilation; neither a library unit test nor a model's PASS proves a user's task works.

The requested first pass used `gpt-6-luna` through the authenticated `openai-codex` subscription route. The readiness call returned `LUNA_READY`; its usage artifact identifies the exact model/provider and completed status. Luna performed a bounded read-only source audit, saved as `research/luna-deep-dive.log` (session `20261009_000231_820bb2`). I independently checked its material findings, fetched current primary sources, rebuilt the workspace, reran core tests/typechecking, and exercised harmless built-tool probes. Luna's source conclusions are not treated as execution evidence.

This is the requested research-before-implementation checkpoint. No tracked source, configuration, or test patches were applied, and nothing was committed or pushed. Build outputs were refreshed. `pnpm` automatically synchronized dependencies/lockfile during checks; the generated tracked lockfile change was removed afterward. The final tracked worktree is unchanged; research artifacts remain untracked. No current Chimera live-provider coding task or interactive TUI acceptance run was performed, so daily-driver readiness is explicitly unproven.

## What Chimera intends to be

The canonical contract is an independent terminal-native coding agent: one conversation, internally one or multiple workers, provider neutrality, safe execution, actual verification, bounded repair, and one evidence-backed result. It must work without DMR-X, ATHENA, or another project (`DOCS/PRODUCT.md:5–27`). Its cost objective is cost and latency per verified success, not cheapest individual call or maximum agent count (`DOCS/TRIO_AND_COST.md:59–106`).

Important documentation drift: the root `roadmap.md` concerns ARGUS, while `DOCS/ROADMAP.md` concerns Chimera. Product examples are expressly implementation-dependent (`DOCS/PRODUCT.md:59–68`); they cannot be used as proof that a flag/command is implemented. Use the canonical contract and actual CLI help as separate sources of intent and availability.

## What it actually is

The production route begins at `packages/chimera-cli/src/index.ts:3–7`, which eagerly imports the large CLI router. `CliRouter.buildRunContext` creates tools, provider role mappings, a model registry, rate limiter, and `SessionOrchestrator` (`packages/chimera-cli/src/cli-router.ts:337–429`). One-shot runs subsequently attach a permission engine (`:616–625`); interactive TUI startup takes a separate provider/setup route and obtains an orchestrator through `initOrchestrator` (`:1180–1206`).

Deliberation supports solo/duo/trio/fusion and further modes. The writer's shared bounded tool loop is real (`packages/chimera-core/src/coordinator/agent-tool-loop.ts:287–309`) and is reused by multiple executors. `ToolExecutor.execute` handles hooks, parameter coercion/validation, permissions, approvals, execution, and diff/result events (`packages/chimera-tools/src/tool-executor.ts:169–264`). There are real filesystem tools, provider adapters, checkpoints, and real-git isolation tests.

Several newer services are implemented and unit-tested but not demonstrated as production components of that route: `EvidenceCollector`, `CostQualityOptimizer`, `CodingLoop`, and `DurableExecution`. Reference searches found definitions/unit tests and, for some services, type/barrel references, but not live construction in the normal CLI path. `RepairLoop` constructs an `AdaptiveStrategySelector` inside the same otherwise-unconsumed module; that is not independent runtime adoption. This does not prove external consumers cannot use public exports, and is not permission to delete those exports blindly.

## Refreshed empirical baseline

- Workspace build: `pnpm build`, exit 0; **20/20 tasks successful**, four cache hits. Turbo reported 5m32.65s, excluding automatic dependency setup (`research/daily-driver-build.log:112–114`). This is a local build, not a clean-room CI claim.
- Core typecheck: `pnpm --filter @chimera/core exec tsc --noEmit`, exit 0 (`research/daily-driver-core-typecheck.log` plus process exit).
- Core tests: **996 passed, 1 failed**, across 79 test files; failing assertion is `src/memory/__tests__/auto-dream.test.ts:58` (`research/daily-driver-core-tests.log:305–333`). This is not an all-workspace test pass.
- Build integrity: 1,443 artifacts across 20 packages, no detected corruption; command `node scripts/check-build-integrity.mjs`, exit 0.
- Rebuilt help: three uninstrumented invocations all printed help and exited 0, taking **5.576s, 4.820s, 4.568s**; mean 4.988s (`research/daily-driver-help-timings.json`). Earlier 60-second timeout was not reproduced consistently. A traced, loaded run spent about 15 seconds in eager imports (`research/daily-driver-startup-probe.log`); tracing/host load make this diagnostic, not a performance benchmark.
- Offline frozen-lockfile metadata check: native pnpm `install --frozen-lockfile --offline --ignore-scripts --lockfile-only` exited 0 (`research/daily-driver-frozen-install.log`). This limited check does not recreate a fresh CI install.
- Built shell probes used temporary directories and harmless Windows builtins. A sibling-prefix cwd was accepted; parent environment inheritance and execution despite an already-aborted signal were confirmed (`research/daily-driver-shell-probe.log`). Only a harmless sentinel was read; credentials were not inspected.

An earlier inline-node shell probe suggested wrong cwd/CMD AutoRun behavior. A corrected builtin/direct-process comparison respected cwd with and without `/d`, so that finding was withdrawn. The final report does not claim CMD AutoRun is the root cause of any Chimera defect.

## Ranked gaps and smallest fixes

### P0 — uniform permissions before execution

`buildRunContext` installs a callback returning allow for every tool and no policy engine (`cli-router.ts:349–353`). `ToolExecutor` uses that callback when an engine is absent (`tool-executor.ts:217–220`). Only the one-shot route's attachment was found in this router; TUI/REPL construction therefore does not establish mode-equivalent protection. Source evidence is high confidence; no destructive exploitation was attempted.

Smallest fix: require an explicit safe policy in the shared construction path and carry mode changes to it. Test one-shot, REPL, TUI, resume, daemon/RPC, and workers separately. Auto-approval may resolve asks, never override denies. Retain approval for scope/network/destructive operations. Do not rely on prose instructions as the boundary.

### P0 — workspace containment and inherited credentials

The shell tool uses string `startsWith` containment (`packages/chimera-tools/src/tools/shell.ts:128–134`). A workspace named `repo` accepts its sibling `repo-extra`; the built harmless probe confirms it. An existing `PathRestrictionEngine` already uses `path.relative` and checks existing symlinks (`permission/path-restrictions.ts:31–89`). Reuse and verify that implementation, including junctions and ancestor symlinks; do not add a second path engine.

`filterEnv` only filters caller-supplied variables (`shell.ts:87–96,136–153`). The harmless sentinel proves child processes also inherit parent environment. This is not proof a particular secret leaked, but explicit-env filtering is not credential isolation. Choose an explicit safe child environment, preserve required PATH/Windows variables, and make necessary build credentials opt-in. Regex command filters and cwd checks are defense-in-depth, not an OS sandbox.

### P0 — completion must mean checked, not reviewed

One reviewer path defaults a missing verdict to PASS, then emits `verified` (`packages/chimera-core/src/session-orchestrator.ts:1238–1262`). Another parallel path returns default PASS for missing verdict (`:2358–2363`). File landing can suppress synthesis escalation (`:1998–2011`), but landing alone does not prove correctness. The existing target snapshot helper uses mtime/size, not exact content (`coordinator/path-from-task.ts:68–94`).

Smallest fix: validate structured reviewer output; malformed/missing verdict means unknown/revision, not PASS. Separate review opinion from executed verification. Gate coding completion on task acceptance, the actual patch, and configured checks against the current artifact. Capture command/cwd/exit/output and bind the evidence to the revision. Preserve valid no-op and read-only outcomes rather than requiring every task to produce a diff. Reuse current events/tool execution; do not blindly wire the separate collector just to give it a caller.

### P0 — cancellation and cost limits through the shared loop

The built shell tool executed a harmless marker despite an already-aborted `ToolContext.signal`. Its subprocess call never forwards that signal (`shell.ts:142–153`). The shared loop retries any thrown completion with a sleep, without cancellation-aware retry handling (`agent-tool-loop.ts:243–268`). The orchestrator's `checkBudget` is a no-op (`session-orchestrator.ts:2457–2460`); `CostTracker` records spend and emits alerts, not admission control (`cost-tracker.ts:20–24,44–74`). Some executors have after-call budget checks, so it would be inaccurate to claim there are no budget checks anywhere.

Smallest fix: thread the existing signal into calls, subprocesses, and retry sleeps; terminate process trees on cancellation. Add pre-call budget/token/deadline admission at shared call boundaries and bounded repair. Track subscription token/quota usage separately from marginal billed USD. Do not advertise an absolute dollar ceiling without conservative call reservation and real pricing.

### P1 — repair the memory trigger contract, not just turn it off

The recurrence trigger defaults on (`memory/auto-dream.ts:19–23`); the old test expects session-gap-only triggering with empty memory (`memory/__tests__/auto-dream.test.ts:49–58`). The default vector store always supplies a local embedding provider (`memory/vector-store.ts:74–79`), so absence-of-provider fallback is not the normal case. The loop excludes the current item, then compares neighbor count against the full recurrence threshold (`auto-dream.ts:98–112`), implying a cluster needs threshold-plus-one items.

Define session-gap versus recurrence behavior explicitly. Make the legacy session-gap fixture opt out intentionally, then add empty-memory/exact-threshold/disabled-trigger checks. Fix the cluster counting if the intended threshold includes the anchor. Do not disable recurrence globally merely to make an unrelated legacy expectation green.

### P1 — real evaluation and honest smoke results

`buildSyntheticTrajectory` inserts a passing check without execution (`packages/chimera-cli/src/eval-runner.ts:264–308`); `runEval` defaults to it unless real mode and providers are supplied (`:330–340`). `RealTrajectoryRecorder` exists but constructs an orchestrator with tools undefined (`:59–79`); its adapter omits tool protocol fields (`:24–45`). It cannot prove the daily coding path. The smoke script counts a failed invocation as passed if stdout mentions mock/offline/no keys (`scripts/smoke-test.js:174–176`).

Reuse the user's real tool-enabled run context for evaluation. Preserve synthetic eval as a clearly labeled plumbing test. Failed/offline/provider-unavailable runs are blocked/skipped/failure, not live successes. Independently execute produced artifacts and acceptance checks; syntax/file existence is insufficient.

### P2 — startup, routing and maintenance

Help eagerly imports the whole router; defer heavy runtime imports until a command needs them. Consolidate repeated provider preparation around the existing context builder. Current `PresetRouter` selects by keywords/complexity thresholds (`coordinator/deliberation/preset-router.ts:36–82,110–133`), not observed task-class success. Treat it as a heuristic. Start ordinary work small, escalating only for concrete risk/failure or independent work. Keep public experimental services separate from claims of shipped reliability; prune only after caller/export/consumer checks. Avoid a wholesale rewrite of the large orchestrator.

## What current research supports

1. **Simple first, measured complexity later.** Anthropic's effective-agent guidance supports starting with the smallest effective workflow and investing in tool interfaces and testing, rather than obligatory committees. For Chimera: keep one policy-enforced, capable tool loop as the daily path; add specialist perspectives when the task or measured failures justify them. [S1]
2. **Incremental work plus executed acceptance checks.** Long-running-agent guidance emphasizes recoverable progress and end-to-end testing. For Chimera: durable task/checkpoint evidence and bounded repair are more valuable than another agent role. Browser acceptance is useful for UI tasks, not a requirement for every CLI/library patch. [S2, S3]
3. **Repository knowledge should be a map, not an encyclopedia.** OpenAI describes short navigation instructions, maintained source-of-truth docs, and mechanically enforced invariants. For Chimera: reconcile conflicting project docs, reduce always-injected instructions, and expose reproducible test/build commands and bounded tool logs. Do not cargo-cult its large-company observability stack. [S4]
4. **Approvals and sandboxing are different protections.** Codex documents OS-enforced sandbox restrictions separately from approval policy; OpenCode exposes explicit allow/ask/deny rules, retaining denies under auto-approval. For Chimera: fix policy consistency now and validate the actual platform isolation backend before allowing untrusted-repo unattended runs. A worktree is version-control isolation, not protection from shell filesystem/network access. [S5, S6]
5. **Subagents are no longer a unique advantage.** Current Codex and OpenCode both support specialized subagents; parallel workers consume extra model/tool resources and write coordination requires care. Chimera must demonstrate better verified outcomes or economics, not claim uniqueness from a worker count. Its possible differentiation is evidence-bound completion and measured provider/strategy selection, currently not proven superiority. [S7, S8]

These sources support principles, not a proven universal recipe or percentage lift for Chimera. No unsupported benchmark statistics were used. Current fetches were successful; the source list records readability rather than invented HTTP status codes.

## Smallest implementation sequence

**Batch A: close trust boundaries.** Change the shared tool/context construction, shell containment/environment/cancellation, and reviewer-verdict parsing. Reuse `PermissionEngine`, `PathRestrictionEngine`, current event types, and existing signals. Add focused adversarial/non-destructive integration tests; prove policies on every public surface. No new orchestration engine.

**Batch B: make one run finish honestly.** Reuse the tool loop for check -> failure feedback -> bounded repair -> recheck. Bind check evidence to current code and acceptance criteria; valid unknown/blocked status is better than a fabricated PASS. Apply budget admission at shared model-call boundaries. Fix the memory-trigger contract and count boundary. Keep optional multi-agent strategies but don't require them for ordinary tasks.

**Batch C: improve startup and unify eval.** Lazy-load runtime behind help/command parsing. Have eval use the same tool-enabled context as user runs and record real events. Correct offline/mock smoke accounting. Start with a small real-task corpus before broad telemetry/routing changes.

**Batch D: release gates, then focused cleanup.** Verify clean install/build, full relevant suites, built CLI/provider behavior, interruption/resume, and UI tasks where applicable. Only then prune confirmed unconsumed private code and split truly independent responsibilities. Do not delete public exports or force genuinely different flows through callback forests. Commit only the verified, intended batches when explicitly requested.

Before editing symbols, run GitNexus upstream impact for each target, report blast radius/risk, and validate the change scope before any commit. The available index was stale during research; refresh it before using it as edit-safety evidence. Research queries did not constitute a fresh impact analysis.

## Proposed daily-driver acceptance gates (not results already achieved)

1. **Reproducibility and responsiveness:** fresh checkout/install/build using pinned compatible Node/pnpm; relevant full tests/typechecks pass, including memory-trigger cases; help/version work without network/config/provider initialization. Proposed warm help target: under two seconds on this machine across repeated runs.
2. **Permission parity:** one-shot, REPL, TUI, resume, daemon/RPC and workers enforce the same configured allow/ask/deny behavior. Read-only tasks cannot write; auto-approval does not override deny; headless approval blocks have a clear actionable status.
3. **Workspace and credential protection:** sibling-prefix/traversal/junction/symlink escapes rejected under restricted policy; an explicitly opted-in external directory is handled consistently. Child processes receive required runtime variables but no inherited credential sentinel unless explicitly granted. Validate the Windows/Linux sandbox backend independently before claiming untrusted-code isolation.
4. **Evidence-bound completion:** missing/malformed reviewer output, failed checks, stale checks, and no-op edits cannot produce a false verified completion. Valid read-only/no-op tasks remain supported. A completed coding task includes actual acceptance commands/cwd/exit/results tied to the delivered artifact.
5. **Bounded repair and real coding success:** run a fixed corpus covering new features, existing-file bugs, multi-file refactors, dependency changes, test additions and command execution on scratch/representative repositories with a real tool-capable provider. Repeat to expose intermittency. Proposed promotion target: at least 90% independently verified success and zero false-success results in the corpus; difficult tasks may block honestly. These are release targets, not statistical guarantees.
6. **Cancellation, outages and limits:** cancel while waiting on a model, retry timer and child process; no new tool calls or surviving child process tree afterward. Inject 401/429/5xx/timeout/unavailable-provider cases and prove bounded retry, truthful status, and no model calls after budget/deadline admission closes. Record tokens/quota for subscription models rather than labeling them resource-free.
7. **Recovery and user state:** interrupt and resume real work from persisted state, verify completed local steps are not blindly replayed, preserve dirty/untracked user files, and prove worktree merge/conflict handling against real git. Do not promise exactly-once external side effects without idempotency evidence.
8. **Real-path evaluation:** eval and smoke execute the built, policy-enforced, tool-enabled daily path. Synthetic/mock results are explicitly distinguished from live verified tasks; external provider unavailability cannot count as a task pass. Report success, false success, cost/tokens, latency, retries and escalation. Compare solo versus extra workers on identical tasks before tuning a router.

The research verified a Luna subscription invocation, not a Luna provider adapter inside Chimera. A daily coding model must be proven through Chimera's own tool-capable provider route; a model working in Hermes does not establish that compatibility.

## Sources read

- S1: Anthropic, Building Effective Agents — https://www.anthropic.com/engineering/building-effective-agents — read successfully.
- S2: Anthropic, Effective Harnesses for Long-Running Agents — https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents — read successfully.
- S3: Anthropic, Harness Design for Long-Running Application Development — https://www.anthropic.com/engineering/harness-design-long-running-apps — read successfully.
- S4: OpenAI, Harness Engineering — https://openai.com/index/harness-engineering/ — read successfully, including repository-knowledge and invariant-enforcement sections.
- S5: Codex, Agent Approvals and Security — https://learn.chatgpt.com/codex/agent-approvals-security — read successfully (current docs redirect/navigation included).
- S6: OpenCode, Permissions — https://opencode.ai/docs/permissions/ — read successfully.
- S7: Codex, Subagents — https://developers.openai.com/codex/multi-agent — read successfully (current docs redirect/navigation included).
- S8: OpenCode, Agents — https://opencode.ai/docs/agents/ — read successfully.

## Artifacts and reproducibility

All paths below are under `C:/Users/pc/Documents/projects/chimera/research/`:

- `luna-readiness-usage.json`: exact model/provider and successful readiness call.
- `luna-deep-dive.log`: Luna's read-only source audit; source findings were independently checked, not accepted as execution proof.
- `daily-driver-build.log`: full workspace build output.
- `daily-driver-core-tests.log`: scoped core test output, including the reproducible failure.
- `daily-driver-core-typecheck.log`: scoped compiler invocation output; its background process exited 0.
- `daily-driver-help-timings.json`: three built CLI help runs and elapsed seconds.
- `daily-driver-startup-probe.cjs` and `.log`: optional diagnostic module-load tracing; not a performance baseline.
- `daily-driver-shell-probe.cjs` and `.log`: harmless built-tool Windows probes with marker/cwd evidence and owned temporary-directory cleanup. Run with `node research/daily-driver-shell-probe.cjs` after build; inspect booleans, not merely script exit status.
- `daily-driver-frozen-install.log`: limited offline frozen metadata check, not a fresh-install guarantee.

No runtime source fixes have been applied. This report is the evidence and prioritized work order for the requested hardening, not a declaration that Chimera is daily-ready.
