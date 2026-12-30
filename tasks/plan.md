# Chimera fully usable: evidence-gated implementation plan

## Goal
Make the existing standalone terminal coding agent dependable for supervised daily work, then earn unattended readiness through real execution. The user authorized parallel planning and implementation. Do not invent features to satisfy speculative roadmap items.

## Baseline
- HEAD 2936ecc; prior fixes 66431d7 (core), 0ba0ae3 (CLI), 2936ecc (tools).
- Core/tools/CLI builds and 103 focused tests passed in the preceding audit.
- Prior full live matrix: 20/29 passed; fresh five slices: 4 passed, plan/duo failed with 'both models failed'. These are different snapshots, not a combined readiness score.
- Unfinished Windows shell ownership source/tests and research remain uncommitted. Preserve them.
- Evidence: research/readiness-audit/REPORT.md and assessment.json.

## Work lanes
1. Runtime/model failures: own core and providers only. Trace plan/duo and read-only plan/review failures, reproduce deterministic failure seams, implement minimal verified fixes. Preserve cancellation, spending, verifier integrity and actual output; no blanket status-to-done changes.
2. Windows execution: own tools and LSP only. Start from an exact copy of pending shell source and real tests. Reproduce positive startup, quoting, owner death and descendants surviving parent exit; fix the root cause without relaxing existing timing/assertions or killing unrelated processes.
3. Acceptance/CLI usability: own scripts, CLI eval runner, eval package, and documentation only. Repair the existing matching 29-combination acceptance driver, record requested/resolved/executed strategy and exact child exit, reject failure sentinels as plans, and add representative multi-file/edit/auto cases with caller-owned checks.

Each lane writes its short plan BEFORE edits, then implements the first proven blocker. Each has an isolated branch/worktree. No branch switching, staging, commits, push, package publishing, new dependencies or broad rewrite. Expansion outside lane requires supervisor coordination.

## Acceptance
- All 29 allowed source combinations accounted for individually, with current real-provider success/failure and truthful fallback/remap coverage. Every selected strategy must be actually exercised, not inferred from a PONG reply or requested flag.
- Meaningful ask/plan/review outputs; no empty done or long error sentinel mistaken for a plan.
- Code/debug/OAL: independent caller-owned checks execute successfully, produced artifact runs, verifier remains unchanged, and exit code agrees with task result.
- Representative existing-file repair and multi-file module integration pass; dependency/framework match is checked.
- Mode-based permissions remain enforced; cancellation settles owned work; native process checks prove startup before exact descendant cleanup and preserve unrelated sentinel processes.
- Resume retains the original verifier, spend and deadline contract; no claims of arbitrary crash-safe recovery without real crash/restart evidence.
- Owning package tests and compiler diagnostics have actual zero exit; rebuilt consumer/runtime tests use revised source, not root dist via stale links.
- Public install/release remains uncertified until isolated clean-consumer checks pass; do not publish.

## Sequence
Baseline preservation -> independent lane plans/patches -> independent diff review -> controlled integration -> dependency-order rebuild -> fresh full matrix and representative repository tasks -> recovery/install gates -> update readiness verdict.

## Supervision
Use the existing paused daily-driver supervisor with a revised bounded brief, not a duplicate perpetual job. Preserve exact worktree handles and worker logs/receipts. Agent summaries are not acceptance. Do not auto-retry provider failures indefinitely or count launches as progress. Heavy graph/build/native jobs run sequentially to avoid false startup failures under contention.

## Deferred until measured need
Learned routing, larger agent populations, orchestration redesign, new abstractions and new sandbox backends. Existing safe serial shared-root mutation remains until an isolated merge-back test proves it can be lifted.
