# Controller continuation checkpoint

No daily-driver completion claim. Safety lane only is now integrated into root; original AGENTS.md/CLAUDE.md edits preserved. Other lanes remain isolated; nothing committed.

## Fixed and exercised
- Parallel lane: failed action remains unresolved when same tool succeeds on different args; rate-limit retries reuse/report the original worktree; allocation callback preserves branch/path on cancellation and Git creation receives AbortSignal.
- Core lane: caller verification uses the registered `run_shell_command` (legacy `shell` remains supported). Pricing-only providers are no longer silently assigned fallback costs.
- CLI lane: shared provider adapter preserves options (including signal/reasoning), cache-token usage, and pricing/cost methods.

## Evidence
- `parallel-review-green.log`: 32 spawner/coordinator tests passed before the third fix; not an additive total.
- `parallel-cancel-red.log`: allocation/cancellation regressions reproduced before patch.
- `parallel-reviewed-tests.log`: 41 passed, 1 failed (existing real-Git test hit 30s deadline); do not label this suite green.
- `parallel-reviewed-typecheck.log`: exit 0 recorded by process proc_5da1094f8927.
- `worktree-roundtrip.cjs` and `.log`: actual source against scratch Git repository; distinct branches, isolation, new-file merge, cleanup PASS. Scratch core.autocrlf=false avoids host line-ending assumptions. This does not erase the standard-test timeout.
- `core-final-focused.log`: 31 passed in five files. Paired TypeScript exit 0 (proc_561276c20daa).
- `cli-adapter-green.log`: 21 passed in four files; paired typecheck exit 0 (proc_a68419d243e3).
- `tools-controller-rerun.log`: 54 passed, including real cancellation/timeout exact-child-PID cleanup and environment/permission checks.
- `tools-full-suite.log`: 331 passed, 1 skipped. Initial tsc had two union-narrowing errors; fixed with explicit `ok === false` guards. Subsequent compiler and 15 authorization regressions exit 0.
- `root-tools-build.log` + `root-tools-regression.log`: integrated package build and 26 regressions exit 0 (proc_e72592ed4d96).
- `built-tools-smoke.cjs` + `.log`: built public exports, real child startup, env isolation, sibling cwd rejection and denied overwrite retry all PASS (proc_9dbdc08936ed).
- `completion-real-shell.cjs` + `.log`: isolated verifier source with built real shell executor passes success/denial/stale checks.
- `root-fresh-build.log`: fresh uncached single-concurrency workspace build PASS, **20 successful / 20 total / zero cached**, proc_1345c4ee5333 exit0. Fresh CLI `--help` also exit0.
- `lsp-startup-green.log`: revised LSP/tools source aliases, **12 tests passed**, including six real TypeScript-server checks and two startup boundary regressions first seen RED. Controller pinned safe startup to process.execPath and fails closed if app-installed server is missing.
- `lsp-local-build.log` and `lsp-cross-local-dist-typecheck.log`: own-config LSP emit and changed-tools typecheck against fresh worktree declarations both exit0 (proc_61007f761863). Initial combined-source typecheck used incompatible strictNullChecks settings; checking the actual declaration boundary fixed the validation setup, with no source-type weakening.

## Still blocks integration/acceptance
- Standard real-Git timeout; loaded host observed 100% CPU / 915MB available RAM.
- Legacy reviewer-verdict test assumes reviewer PASS alone yields code-mode `done`; new evidence gate deliberately refuses. No test was weakened to hide this incompatibility.
- CLI goal deadlines still need provider transport cancellation proof; adapter forwarding alone is not transport cancellation.
- `/goal` quoted verification parsing and default TUI path remain incomplete; workflow execution and input validation remain unverified.
- LSP live behavior and startup fixes now pass controller checks; CLI startup trust wiring and remaining prior-review cases still prevent integration.
- Fresh build is now verified for the safety-integrated root. Live provider coding/repair/cancellation acceptance and cross-lane core-loop/spawner compatibility are still unverified.

## Integration status
Safety integrated using `safety-approved.patch` (three source files) plus four explicit regression files. No scratch/research/dist/AGENTS/CLAUDE changes copied. Remaining lanes require reviewed manifests before integration. Core and parallel own separate files; CLI consumes built core artifacts. Tools safety and LSP both own the tools package but distinct source files. Rebuild dependencies before consumer typechecks.
