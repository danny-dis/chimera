# Chimera usability task board

## Implementation gates
- [ ] Runtime lane: reproduce plan/duo failure and fix proven shared cause.
  - [x] Separate empty-reviewer selection bug reproduced and fixed: two-line validSources selection plus four regression cases integrated. ROOT core build, 82 focused tests, three built-dist controlled checks and CLI typecheck/help exited 0 independently. Both-provider-empty live failure remains unresolved.
- [ ] Runtime lane: meaningfully verify plan and review strategies without mutation.
- [ ] Windows lane: reproduce and fix cold quoting/startup with original deadlines.
  - Tick 1: inspected lane windows-positive.log (recorded exit 1): inline/literal quoting produced correct output, but owned-child ready marker was absent at 5054ms against original 5000ms. Startup failed before descendant-cleanup assertions; no native PASS or root integration. Independent root hash check confirms all three pending Windows files still match manifest seeds.
- [ ] Windows lane: prove exact owner-death and orphan-descendant cleanup.
- [ ] Acceptance lane: strengthen existing 29-combination driver and failure accounting.
  - [x] Reject failure-sentinel/empty planning output and detect source combo drift; integrated scripts/test-live-mode-presets.cjs plus scripts/check-live-mode-presets.cjs. Independent ROOT offline check exited0:12negativeplans,2positiveplans,29sourcecombos and existing subprocess/verifier gates. This does not certify live tasks.
- [ ] Acceptance lane: add representative edit, multi-file and auto-coding acceptance.
  - [x] Independently reviewed and passed 15 controlled-child fixture cases; verification-gate mutation is caught. Offline only, no live coding gate advanced.
  - [x] Fixed legitimate built host memory-state false rejection and integrated the three reviewed acceptance scripts. Exact .chimera/memory/ and long-term.json accounting only; config, package, verifier, unrelated paths, deletions and symlink-shaped replacements remain rejected. Worktree and ROOT 22 controlled cases exited 0 (4 expected accepts, 18 expected rejects); ROOT in-memory verifier-gate mutation produced the intended assertion failure, exit 1. Built MemoryPersistence startup/persistence exercised, not a live provider or full built CLI task. Evidence: .agent-briefs/usability-1014/feature-integration/verified.json.
- [ ] Independently review and integrate lane patches without losing existing WIP.
- [ ] Rebuild changed dependencies and consumers; run affected regression suites.

## Current live acceptance (record fresh evidence for each; aliases are not native strategy proof)
- [ ] ask/solo
- [ ] plan/solo
- [ ] plan/duo
- [ ] code/auto
- [ ] code/solo
- [ ] code/duo
- [ ] code/trio
- [ ] code/fusion
- [ ] code/hive
- [ ] code/swarm (resolves to trio)
- [ ] debug/auto
- [ ] debug/solo
- [ ] debug/duo
- [ ] debug/trio
- [ ] debug/fusion
- [ ] debug/swarm (resolves to trio)
- [ ] review/auto
- [ ] review/duo
- [ ] review/trio
- [ ] review/fusion
- [ ] review/swarm
- [ ] oal/solo
- [ ] auto/auto
- [ ] auto/solo
- [ ] auto/duo
- [ ] auto/trio
- [ ] auto/fusion
- [ ] auto/hive
- [ ] auto/swarm

## Daily-driver gates
- [ ] Existing-file repair with unchanged external verifier.
- [ ] Multi-file feature whose modules and exports integrate and execute.
- [ ] Auto-selected coding task with recorded actual strategy.
- [ ] Cancellation/queued work leaves no late writes or owned live descendants.
- [ ] Resume preserves original inputs, spend and deadline; real crash/restart tested before crash-safe claims.
- [ ] Isolated clean-consumer install and built CLI smoke (no publish).
- [ ] Repeat representative tasks to measure reliability, latency and cost; no invented frontier comparison.
- [ ] Consolidated evidence-based verdict lists every remaining blocker.
