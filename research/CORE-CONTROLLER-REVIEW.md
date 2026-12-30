# Core first correction controller review — FAIL / HIGH

Completed correction: proc_65d25d0381de, saved Nous LongCat session 20261009_162856_294ef0. Worktree .worktrees/daily-core; parent source NOT integrated.

## Independently executed
- Strict package tsc: EXIT0 (research/controller-core-revision-tsc.log).
- Five focused test files: EXIT0, 27 passed (research/controller-core-revision-tests.log).
- Added production-boundary probes: EXIT1, 1 passed / 4 failed (research/controller-core-boundaries.log). Real production functions; injected deterministic providers/tools, not live coding evidence.
- git diff --check: EXIT0. Original compile/hash/memory/enum failures are superseded, not still asserted.

## Reproduced blockers
- Pre-aborted runAgentToolLoop executes its initial tool once before cancellation blocks its provider. Expected zero tool calls.
- Owned loop signal is missing in provider options; helper tool context also drops signal. Signal-only retry guard cannot cancel an active provider/tool.
- checkBudget tests an estimatedSpend expression instead of recorded CostTracker spend. The probe records writer cost above costCap=10, but still observes one reviewer admission.
- Conversational fast path invokes a provider with costCap=0. It bypasses the newly-added admission checks.

## Independent spec review (source-only; not independently executed behavior)
Reviewer report: C:/Users/pc/AppData/Local/hermes/profiles/chimera/cache/delegation/subagent-summary-0-20261009_191340_353855.txt; verdict NEEDS_REVISION/HIGH.
- finalize:2026 correctly removed its local file-presence override (retain fix).
- Findings/confidence schemas remain unchecked in three reviewer guards; Trio's production reviewer paths infer pass from absent issues and bypass enum guards.
- Deliberation normalization drops escalation; result mapper/prose recovery can report done based on mutation alone, without current-artifact executed-check evidence.
Frozen first-revision evidence: .worktrees/daily-core/research/controller-first-revision-snapshot/.

CRITICAL indexed impact: runAgentToolLoop 98 symbols/67 flows; SessionOrchestrator 262 symbols/73 flows. Small scoped correction required; no integration/commit/daily-ready claim. Second brief: .worktrees/daily-core/research/CONTROLLER-SECOND-REVISION.md.
