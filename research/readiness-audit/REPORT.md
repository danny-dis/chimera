# Chimera readiness audit

HEAD: `2936ecc5e70a329d1938f8bd9c59f57536adc767`. Assessed: 2026-10-14T14:27:23.601Z.

Scope: current working tree, including uncommitted shell ownership changes. No source edits or commits in this audit.

## Verdict

Chimera is a standalone terminal coding agent that combines models, tools, verification and repair behind one interface. It is implemented and functioning, not a stub; reliable unattended operation across every strategy is not certified.

- Prior complete matrix: 20/29 passed, 9 failed. Historical, not current certification.
- Fresh bounded public-CLI slices: 4/5 passed.
- Fresh regression suite: 103 tests across 8 files passed. Core, tools and CLI builds exited zero.
- Fresh plan/duo: needs_user; exact output was "[chimera] both models failed", not a usable plan. The harness content-length check called this contentVerified=true; that is a weak check, not evidence of a plan.

## Every allowed mode/preset

Each row retains prior evidence and identifies whether it was rerun fresh; no mixed-era aggregate is presented as a current pass rate.

- `ask/solo` — prior: PASS; fresh: PASS.
- `plan/solo` — prior: FAIL (needs_user); fresh: not rerun.
- `plan/duo` — prior: FAIL (done); fresh: FAIL (needs_user).
- `code/auto` — prior: PASS; fresh: not rerun.
- `code/solo` — prior: PASS; fresh: not rerun.
- `code/duo` — prior: FAIL (needs_user); fresh: PASS.
- `code/trio` — prior: PASS; fresh: not rerun.
- `code/fusion` — prior: PASS; fresh: not rerun.
- `code/hive` — prior: PASS; fresh: not rerun.
- `code/swarm` — prior: PASS; fresh: not rerun; swarm remaps to trio.
- `debug/auto` — prior: PASS; fresh: not rerun.
- `debug/solo` — prior: PASS; fresh: not rerun.
- `debug/duo` — prior: PASS; fresh: not rerun.
- `debug/trio` — prior: PASS; fresh: not rerun.
- `debug/fusion` — prior: FAIL (needs_user); fresh: PASS.
- `debug/swarm` — prior: PASS; fresh: not rerun; swarm remaps to trio.
- `review/auto` — prior: FAIL (needs_user); fresh: not rerun.
- `review/duo` — prior: PASS; fresh: not rerun.
- `review/trio` — prior: FAIL (needs_user); fresh: not rerun.
- `review/fusion` — prior: FAIL (needs_user); fresh: not rerun.
- `review/swarm` — prior: TIMEOUT after status done; fresh: PASS.
- `oal/solo` — prior: PASS; fresh: not rerun.
- `auto/auto` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/solo` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/duo` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/trio` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/fusion` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/hive` — prior: PASS; fresh: not rerun; trivial reply only.
- `auto/swarm` — prior: TIMEOUT after status done; fresh: not rerun; trivial reply only.

## Material gaps

1. Current live planning failure: plan/duo reports both models failed; specific provider/executor cause is not established by this audit.
2. Complete current 29-combination real-model acceptance has not been rerun. Existing 29-combo CLI harness is uncommitted and its non-code content checks are weak. The older matrix-disk has 37 cases, not the source combo set.
3. Tests largely exercise tiny tasks. Representative multi-file edits, dependency changes, real repositories and repeated runs are needed for daily-use reliability.
4. Safe parallel mutation is limited: CoordinatorEngine serializes shared-root coding children until isolated merge-back is verified (packages/chimera-core/src/coordinator/coordinator-engine.ts:37-40).
5. Windows native ownership acceptance remains unresolved: previous full-file tests fail positive ready-marker assertions (research/consolidation/shell-final-quiet.log). This does not establish a cleanup bug, but cannot certify cleanup.
6. Checkpoint and resume contracts exist and have targeted tests; hard-crash recovery without replay is explicitly uncertified (README.md:25-26).
7. Strategy routing is keyword/threshold based, not measured quality optimization (core/coordinator/deliberation/preset-router.ts:36-58,69-82). Default eval quality is activity-based and tokens unmeasured; no measured frontier savings (chimera-eval/src/eval-harness.ts:115-121,187; chimera-cli/src/eval-runner.ts:170-174).
8. Evaluation now has real tools, shared provider adaptation and verification commands; it must not be described as tool-less. It still does not construct the full normal CLI registry/challenger path (chimera-cli/src/eval-runner.ts:33-64).
9. Runtime recall/extract/dream are wired through createRuntimeMemory; they must not be described as absent (chimera-cli/src/cli-router.ts:265-277; core/memory/runtime-memory.ts:8-20).
10. Clean-consumer install/public release remains explicitly uncertified (README.md:54).

## Evidence paths

- Source combinations: packages/chimera-core/src/session-orchestrator.ts:40-48.
- Swarm remap: packages/chimera-core/src/session-orchestrator.ts:907-915.
- Deterministic completion gate: packages/chimera-core/src/session-orchestrator.ts:2190-2206.
- Verifier integrity: packages/chimera-core/src/services/verification-controller.ts:88-151.
- Fresh run logs and results: research/readiness-audit/{current-ask,plan-duo,code-duo,debug-fusion,review-swarm}/.
- Prior complete matrix log: research/consolidation/live-matrix.log.
- Per-mode/preset machine-readable evidence: research/readiness-audit/assessment.json.
