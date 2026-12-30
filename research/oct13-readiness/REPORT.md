# Chimera readiness hardening — bounded implementation

## Implemented in this run

- `packages/chimera-core/src/session-orchestrator.ts`: capture each admitted run's budget object and spend baseline; preserve caller-owned verification arrays across repair. Deterministic regressions reproduced both old defects before the patch.
- `packages/chimera-core/src/services/durable-session-state.ts`: persist monotonically ordered snapshot timestamps across rapid saves, restarts, and backward wall-clock movement. Two deterministic regressions failed before the patch and passed afterward.
- `packages/chimera-eval/src/eval-harness.ts`: require executed verifier evidence, declared commands/files, finite nonnegative cost, and valid token counters. Reject unsupported/unmeasured token limits and unbacked textual acceptance criteria. Remove invented comparative savings; retain `null` without a measured baseline and label activity quality as heuristic.
- `packages/chimera-cli/src/eval-runner.ts` and `cli-router.ts`: forward actual verification commands/outputs and the cost cap; observe confined expected files; preserve explicit host authorization without allowing task/model text to select policy. Existing read-only protections remain authoritative. Both report renderers show an unavailable baseline.
- The failed-resume exit-code fix already existed in source; no duplicate implementation was added. Built acceptance still needs its final receipt.

No new dependencies or orchestration framework were added. Existing earlier dirty hardening work was preserved; this report does not attribute that work to this run.

## Observed verification

- Core focused regression batch: 21 tests passed (`core-isolation-green.log`).
- Snapshot/durable-execution batch: 17 tests passed (`snapshot-green.log`).
- Final evaluator suite: 23 tests passed (`eval-final-green.log`).
- Focused CLI evidence/policy boundary batch: 7 tests passed (`cli-eval-green.log`).
- Uncached workspace build/typecheck/lint: command exited 0, 58 tasks passed (`verification/workspace-build-static.log`). Source changed during this long run, so this is a checkpoint, not one immutable-snapshot certificate.
- Fresh final evaluator and CLI typecheck/lint chain exited 0 (`final-static.log`, background process `proc_bf31a598db0c`); existing unused-variable/directive warnings remain.
- Full workspace tests completed: 2,567 passed, 11 failed, 4 skipped across 19 package summaries; core 1,178, CLI 97, and evaluator 23 passed. Aggregate command exited 1, 38/40 Turbo tasks succeeded. Counts were parsed programmatically from the completed log.
- Independent spec/quality reviews passed for core isolation/snapshot ordering and explicit host authorization. Final evaluator review: `eval-frozen-review.json`, bound to source SHA-256 `0a3505e6f0f19070fa2089733f358528af7e7b6d06f1ca0794b99d85b6c6b459`. Its scope is the supplied static excerpt, not whole-product certification.

## Live evidence — do not convert into a false PASS

`real-eval-result.log`: built public CLI with actual configured providers produced a working `sum.js`; independent extra assertions passed, and `verify.cjs` was unchanged. The evaluator reported NO, so the acceptance driver correctly exited 1.

Earlier `eval-diagnostic.json` observed `Outstanding tool work`; the latest retained run instead has all pending tool counts zero and `needs_user`, reason `Run did not complete; user attention required`. The reviewer rejected missing execution evidence despite a correct artifact. No completion-counter fix is claimed. A new deterministic regression reproduces the missing inline-review execution context (`reviewer-context-red.log`); the follow-up patch forwards tool names/success/numeric exit codes only, leaving reviewer verdict and real root verification gates intact. Its final tests, review and built live acceptance are separate gates.

## Unresolved release blockers

- Full workspace LSP suite: 5 failed / 95 passed; startup/lifecycle deadlines, native cleanup timing, and locked-directory cleanup failures.
- Unchanged isolated rerun of the three selected LSP files: 6 failures (`native-new-failures.log`). No time assertions were relaxed and no tests were deleted.
- Full workspace tools suite: 6 failures, including real TypeScript LSP startup, shell orphan ownership, and live cancellation. Consult the complete `verification/workspace-tests.log` for exact assertions.
- Host diagnostics observed only approximately 1.01 GiB free memory on four CPUs during the failing run. This may contribute to timing pressure, but does not prove a host-only cause or excuse a product readiness claim.
- Latest unchanged three-file native rerun: 5 passed / 1 failed (`native-current-repro.log`); Windows batch startup still times out. A source-host startup probe preserved the literal metacharacter argument and created no injected file, but readiness took 6.2 seconds for Node and 13.8 seconds for batch versus the 10-second connection deadline (`native-startup-diagnostic.log`). These observations support startup overhead without establishing every prior cleanup failure as environmental. No assertions were weakened.
- Clean-consumer retest exited 0: 14 packed packages; CLI version/help/sessions/workflow listing and positive real shell output passed (`clean-consumer-retest.log`). Offline verbose JSON controls for ask/plan/review exited 0 with clean stdout and diagnostics on stderr (`offline-json-retest.log`). Packaging and the remaining live-mode controls are separate gates.

## Scope and delivery

Committed on `feat/chimera-next-generation-coding-agent`: `2e6412c` snapshot ordering, `119e9df` evidence-bound evaluation and authorization, `190dc48` positive packaged-shell acceptance, and `310845c` metadata-only inline review context. The remaining budget-attribution patch depends on older uncommitted checkpoint/runtime WIP and was not swept into these commits. No push, release, main-branch merge, or public adoption claim is made.

Follow-up verification: new reviewer-context regression reproduced `needs_user` in RED and passed after the patch; two task-isolation tests passed in that batch. The completion suite initially failed to collect due to a Vitest worker module-fetch timeout; an unchanged isolated retry passed all 12 tests. Core typecheck, scoped lint and core emit exited 0; lint retained 19 warnings and no errors. Bounded independent diff reviews passed for the reviewer-context and packaging patches. Public built-CLI live acceptance exited 1 after its timeout: elapsed 189358ms, correct artifact, unchanged verifier, no final report or acceptance PASS. The staged index was empty after commits; unrelated WIP remains deliberately uncommitted.

The current result is a tested core/evaluator hardening slice with explicit unresolved Windows/runtime acceptance gates — not production certification, benchmark parity, or evidence that users prefer Chimera.
