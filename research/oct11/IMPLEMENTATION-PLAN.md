# Chimera daily-driver plan — research gate complete

## Evidence and scope
- Baseline: `0624d6b`; CLI is real, daemon stubbed, goal/workflow and parallel execution have concrete wiring gaps. Preserve pre-existing AGENTS.md/CLAUDE.md edits and old worktree WIP.
- Root build: 19 cached tasks green, NOT a clean rebuild. Baseline core: 995 passed/2 failed (auto-dream recurring-memory contract; workflow wall-clock assertion on loaded host).
- Primary-source research: SOL-LOOP-RESEARCH.md, LUNA-FEATURES-RESEARCH.md, LONGCAT-SAFETY-RESEARCH.md, OPENCODE-LSP-RESEARCH.md in this directory.
- Sources cross-checked: https://openai.com/index/harness-engineering/ ; https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents ; https://opencode.ai/docs/agents/ ; https://opencode.ai/docs/lsp/ ; https://opencode.ai/docs/commands/ ; https://opencode.ai/docs/permissions/ ; https://developers.openai.com/codex/multi-agent . Some Anthropic docs requests were unavailable; do not claim their contents were verified.
- Research corrections: LongCat's "common-prefix escape" claim for `tools/edit.ts` is unsupported (separator check exists). Existing hook callback mismatch is real, not safe. Resolve actual failing tests before accepting any claim.
- Graph impact already executed at baseline: runAgentToolLoop CRITICAL, SubAgentSpawner CRITICAL, ToolExecutor CRITICAL. User warned; reports impact-*.json. Each lane still runs focused impact for other edited symbols. No renames/no commits/push without controller.

## Non-overlapping ownership
1. Sol in `.worktrees/daily-core`: existing core WIP; shared loop/helpers, orchestrator, verification/coding loop, memory tests/contracts. EXCLUDE sub-agent-spawner.ts, coordinator-engine.ts, coordinator/types.ts, agent/worktree-isolation.ts and their tests (controller lane). No CLI/tools edits.
2. LongCat in `.worktrees/daily-tools`: existing tools WIP, permission/hook boundary, frozen checked arguments, process-tree timeout/cancel, safe cwd/env/paths. EXCLUDE tools/lsp.ts, tools/lsp-extended.ts, lsp-registry.ts and their tests (LSP lane). No core/CLI edits.
3. Luna in `.worktrees/daily-cli`: CLI/TUI/daemon WIP, real goal/workflow/parallel agent commands and discoverability. Do not edit core/tools/LSP. Reuse shared runtime/context rather than duplicate execution logic.
4. OpenCode Muse Spark in `.worktrees/daily-lsp`: chimera-lsp and exactly tools/lsp.ts, tools/lsp-extended.ts, lsp-registry.ts + focused tests. No CLI/core or other tools files. LSP actual transport/document sync/intelligence, no auto-install.
5. Controller in `.worktrees/daily-parallel`: sub-agent-spawner.ts, coordinator-engine.ts, coordinator/types.ts, agent/worktree-isolation.ts, their focused tests; reuse shared loop, DAG guards and bounded context. Integration and acceptance after lanes stop.

## Implementation sequence and contracts
- Reproduce before fixing. Existing independent `controller-*.test.ts` files are frozen acceptance, not assertions to weaken.
- Core exposes optional `signal?: AbortSignal` and `verificationCommands?: string[]` on SessionOrchestrator.execute params. CLI forwards caller-owned verification via `--verify` for run/goal/agent work. Validation executes via registered tool executor with mode/permissions/root/signal, never direct shell bypass. Empty/stale/failed/aborted evidence cannot establish verified completion.
- Tool messages retain tool_call_id; iterate within caps; repeated errors and provider failures stop honestly. No writes/text-only model claims converted to done. No default cost double-charge or duplicated executor.
- `/goal` and `chimera goal`: bounded task -> actual tools -> caller-owned verification -> repair/stop; durable session/progress; no COMPLETE-string success. Reuse ordinary orchestration. Missing provider fails closed.
- Workflows list/create/run: preserve built-ins, expose project-local YAML, real provider/tool invocation, and user-visible failed status. No no-op/mock-provider fallback in production. Context runTask is wired for CLI/TUI; no unbounded custom engine.
- Parallel agents: existing definitions/loader and spawner; user-facing create/list/run; explicit concurrency, depth/iteration caps, missing/cyclic dependency rejection, structured child errors, correlated tools, checked signal and per-child context. Isolated worktrees for write tasks; no autonomous merge/cleanup that discards patches. Read-only scopes stay read-only.
- LSP: connection readiness and process errors before notify, definition protocol advertised/implemented, document version updates across edits, canonical decoded paths/URIs and absolute symbols, one registry. Explicit unavailable results when no server is installed. Real installed TS server acceptance where available.
- Safety: permission evaluator sees exact normalized/frozen arguments and same context; trusted hooks cannot change authorized target after grant. Recheck rewritten args using existing contract. Full allowed operation works as well as denial. Cancel/timeout kills owned process tree; minimal child environment; workspace root confinement tests.
- Surfaces: real daemon execution (not empty writer), same tool context/mode/permissions as CLI; no newly unreachable service graph. Memory baseline fix must respect documented recurring-memory default (do not weaken security or blindly change threshold).

## Verification gates (no worker self-report accepted as proof)
1. Focused RED -> GREEN checks per bug; serial single-worker test execution on loaded host. Captured logs, exact counts and failures.
2. Inspect every lane diff for scope, duplication, security and correct real caller wiring. Independent spec review THEN quality review.
3. Integrate ONLY lane-owned source/test changes after readers/writers stopped; preserve originals in worktrees; report any overlaps instead of force copying.
4. Fresh `pnpm build --force` or actual Turbo force build plus packages' typechecks; no cached-only proof.
5. Full relevant core/tools/CLI/TUI/LSP/daemon/workflow regressions, including controller regressions and post-compaction retry/cancellation checks. Avoid tight wall-clock tests as sole concurrency evidence; reproduce under controlled load.
6. Real CLI cold start/provider/tool coding task in disposable git repo using verified available Nous LongCat/OpenCode models; assert actual artifact behavior via external command, not model prose.
7. Actual intentional failing check/permission denial/provider failure/cancellation all remain failed or needs_user; no false done; child process terminated; artifact cleanup is scoped to fixture paths.
8. Goal, custom workflow, parallel children, live LSP and restart persistence each have one executable acceptance case. Live model tests and fake-provider boundary tests explicitly distinguished.
9. Final report states what passed and every remaining blocker. No daily-drivable claim while mandatory gates fail. No speculative new framework, memory graph, platform abstraction, or extra model modes.
