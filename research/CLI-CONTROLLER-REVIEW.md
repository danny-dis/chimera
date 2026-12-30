# CLI second correction review — FAIL / HIGH

Process proc_5076adfa014c exited 0, but final log reports Nous rate limit / no fallback. It landed only a partial correction. Saved session history has 326 messages; do not replay its repetitive reasoning as a new fix.

Controller current-source execution:
- Five-file focused suite: 18 passed / 12 failed (30), EXIT1. Log .worktrees/daily-cli/research/controller-cli-second-tests.log.
- Strict package typecheck: EXIT2. Single current diagnostic: cli-router.ts(47,10), TS6133 unused readPackageVersion. Log research/controller-cli-second-tsc.log.
- Among the above, boundary probes: 1 passed / 3 failed. Synthetic report still has passedRows=1 / markdownYES=true; --real resolves with mock providers instead of rejecting; lightweight help still lacks existing mode/catalog options.

Current startup root cause: constructor cli-router.ts:190-191 calls buildHelpProgram(), then setupCommands() re-registers the global verbose flag (and command catalog). Commander throws: Cannot add option '-v, --verbose' due to conflicting '--verbose'. This replaces the earlier nonexistent-static-helper error; that obsolete error is no longer the current failure.

Runtime initialization, interactive entry policies, resolved-auto policy changes, deterministic real recorder execution, mock smoke accounting and cold-start measurements remain unaccepted. Prior first-correction source findings are leads, not automatically re-certified line-level findings for this partial revision.

Three submitted patches (initial + two corrections) have failed acceptance. Automatic CLI implementation retries are halted pending user escalation / narrower repair approval; no integration or commit. Tools/core can remain separately supervised. Required further fix is surgical, never a new framework or another broad rewrite.
