# Factory, REE and Research — local checkpoint handoff

## Status and authorization

The user requested wrap-up, a simple-English report, a handoff and local commits. Implementation is frozen. This is an **unfinished integration checkpoint**, not acceptance of the entire autonomy roadmap. Do not automatically start another build, inference run or implementation wave.

- Checkout: `C:/Users/pc/Documents/projects/ghost-autonomy`
- Branch: `feat/autonomy-research-ree`; starting commit `898dbaa7b876d94e4c61a0af4ece98086144e345`.
- Find the actual checkpoint with `git log -1 --oneline`. Test receipts retain their original pre-commit snapshots; do not rewrite them to invent post-commit execution.
- Plan: `.hermes/plans/autonomy-research-ree.md`. Detailed historical evidence/review ledger: `docs/AUTONOMY-IMPLEMENTATION-HANDOFF.md`, superseded by this file for current instructions.
- Local commit permission does not authorize push, merge, deployment, model calls or cleanup. Sibling worktrees, stashes and independently owned `tasks/plan.md` / `tasks/todo.md` remain outside scope.

## Done: what now works

**Factory:** Its native controller still handles dependencies, bounded repair and saved progress. The new final-command helper exports the accepted Git commit, verifies raw source/export bytes and runs externally frozen checks. Interpreter and checker-script pins are mandatory. It retains uncertain effects instead of replaying them, supports nested checker logs and enforces evidence limits before allocation using lazy directory scans, including its caller and terminal-record capacity.

- Native `factory-v6` passed **10 named journey checks**: deliberately defective first implementation, native bounded repair, clean export, HTTP/restart checks and accepted-resume without replay. Independent current-helper delivery readback passed.
- App commit: `a4ba338df6f5f5c318b9badca08d6140c6c966f0`.
- Receipt/delivery: `.agent-work/autonomy/factory-v6/{receipt.json,delivery}`; log `factory-v6.log`.
- Supervisor `proc_97f9441cfd81` independently read back as exited with code 0 during closeout; terminal receipt and current-helper delivery readback both passed.
- Current focused Factory tests: **27 passed**, Python 3.12, clean exit 0.
- This used an **authored deterministic worker**, not AI generation. It is not arbitrary-spec-to-production or browser/UI qualification.
- Failed v1/v2 and historical v3/v4/v5 remain intact. Current helper correctly refuses v5 with `acceptance runtime changed`; see `v5-stale-helper-negative.json`. Do not replay or overwrite historical evidence.

**REE:** The new investigation layer composes at most eight typed operations, accounts for cumulative budgets, retains uncertainty and verifies/replays saved evidence without dispatch. Real dispatch requires three explicit consents and a pinned resource policy before output creation and each expensive step.

- Current REE/resource/coordinate/readiness tests: **42 passed**, Python 3.12, clean exit 0 in 112.16 seconds.
- The negative deadline control explicitly remains 30 seconds; positive synthetic fixtures use the supported 300-second envelope. No product deadline was relaxed to pass a negative control.
- Five actual pinned non-object policy values now produce structured API/CLI rejection without dispatch or session creation, rather than AttributeError.
- Current-source rederivation of retained real Ghidra evidence passed: **5 xref source coordinates, 0 reference edges**, exact historical graph equality, all three historical source pins and normalized raw/report equality checked.
- Current projection: `.agent-work/autonomy/ree-current-projection.json`; original `ree-retained-projection.json` remains untouched. This is not a fresh engine run, caller inference, equivalence proof or complete call graph.

**Research:** The software-context adapter uses the registered ranker/evaluator and existing native Research lifecycle. It independently recomputes candidate scores/selections, reproduces the selected configuration and verifies that no gain retains the baseline.

- Actual native diagnostic: **42 named checks and 24 recorded commands passed**.
- Inputs/result: `.agent-work/autonomy/software-benchmark-v1` and `software-campaign-v1/receipt.json`.
- Earlier owning tests: 16 passed, 1 Windows symlink-privilege skip. No junction/hostile-path qualification follows from that skip.
- The task/data were authored. This proves experiment plumbing and controlled retrieval behavior, not model efficacy, unseen-task improvement or untouched confirmation. Findings remain DEFER/adoption-ineligible.
- Shared capture is reused; parent termination does not establish descendant cleanup or permit automatic replay.

## Reviews and open acceptance

- Research SPEC `deleg_877d0c7f` and QUALITY `deleg_8d62b761`: PASS. Parent matched all eight reviewed hashes in `review-software-admission.json`. Source reviews are not additional runtime runs.
- Factory SPEC correction passed. Quality found lost uncertainty and nested-log terminal failures, then late enumeration enforcement. All were reproduced and corrected. Final delta review `deleg_570878ce` was pending at closeout.
- REE SPEC correction `deleg_9a34ed46` passed canonical coordinates without literal input/output address equality. Quality `deleg_64037feb` found the stale deadline control and non-object policy error; both were reproduced and corrected. Delta review `deleg_0fdfaf9e` was pending at closeout.
- Compare any later review's exact hashes with committed files. Record its bounded verdict; do not automatically resume implementation after the wrap-up request.
- Pre-commit GitNexus `detect-changes --repo ghost-autonomy --scope staged` could not resolve this unregistered worktree. Automated changed-symbol coverage is UNKNOWN, not a clean pass; the scoped diff/manual consumers and staged bytes were inspected. Reindex this checkout separately if graph coverage is needed.

**The full regression queue and CI have NOT passed.** `.agent-work/autonomy/consuming-v1` is a preserved failed diagnostic: bare Python 3.14/unittest lacked needed pytest imports, two legacy Node five-second controls timed out, one original 30-second positive fixture returned unknown, and its observer mishandled subtest counts. That original unknown's exact cause was not established. A later 19-case command printed OK but outer observation exited 124; it remains incomplete, not retrospectively accepted by the newer focused pass.

Corrected local operator scripts `run_consuming_v2.py` and `pytest_capture.py` are **prepared, unexecuted and ignored**, not shipped/qualified entrypoints. They use the existing `C:/Users/pc/AppData/Local/Programs/Python/Python312/python.exe`, explicit project cwd, serial stages, Charlie-owned scratch, JUnit identities/count reconciliation and before/after inventories. Historical 569/574-case collections preceded later added regressions: no current full-suite count/PASS is claimed.

CI actually specifies Python 3.11/unittest on Linux and Windows in `.github/workflows/ci.yml`; local Python 3.12 focused passes are not that CI gate. No fresh full Python queue, Rust workspace/build/Clippy or TypeScript build was performed for this checkpoint.

## Resources and model boundary

Latest REE/model resource checks both exited 1 solely for insufficient available memory against the frozen 2 GiB reserve. Observed available bytes: 1133146112 / 1119567872. Disk exceeded the frozen 1610612736-byte requirement. These are observations and operator policy, not permanent machine facts or experimentally established minimums.

See `.agent-work/autonomy/{ree-native,research-model}-readiness-final.json` and their corresponding policy JSON files. Assets were found, but no fresh Ghidra investigation, model inference, installation, global interpreter change, threshold reduction or hosted fallback was performed. Reobserve resources before reporting a continuing blocker. Availability is not worker/proposer qualification.

Rust/Cargo sources were unchanged. Controlled binaries were reused only after original producer/source/log/binary verification and equality of all **333 consuming native source identities**. See `native-binding.json` and `research-native-binding.json`. No new build is claimed. Producer receipt/frozen binaries live outside this checkout under Clara's `ghost-harmonize-20261021` cache; a later cold/portable setup needs rebuilding or separately qualified packaging if those disappear.

## Next authorized session

1. Read this handoff, the original plan, branch/status and checkpoint diff. Preserve sibling work, stashes and failed evidence.
2. Reconcile returned reviews against exact committed hashes and reproduce any remaining concrete findings.
3. Freeze runtime/tests, collect the actual case set and run one properly observed current-source consuming queue. Reconcile failures/errors/skips and declared totals; overlapping focused counts are not additive.
4. Recheck source/build binding and v6 delivery before deciding a fresh native journey is necessary. Do not repeat an accepted workflow just to produce an update.
5. Recheck resources; separately qualify a useful self-hosted open-weight worker/proposer and a fresh bounded Ghidra investigation. No silent hosted fallback.

Longer-term gaps: discovery-driven investigation/full REA parity; larger independently labelled software tasks and untouched confirmation; worker-profile optimization beyond data-only context configuration; independent natural-language contracts/checks; governed reversible adoption; generated-code/egress containment; publication, deployment and monitoring.

## Preservation and usage

Source, tests, usage documents, original plan and handoffs belong in the local checkpoint. `.agent-work/autonomy/` contains private raw evidence plus prepared/failed operator tooling and is intentionally ignored, **not included in Git**. Do not sweep in credentials, models, engines, binaries or generated app repositories. Earlier whole-Factory history remains at `C:/Users/pc/Documents/projects/GHOST-FACTORY-SESSION-HANDOFF.md`.

Usage: `docs/AUTONOMOUS-SUPERVISION.md`, `docs/AUTONOMY-RESEARCH-REE.md`, `research/software-context/README.md`.
