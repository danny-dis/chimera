# Autonomy-quality execution — recovery and local checkpoint

## C04a verified library slice — current resume

- Reviewed CI observation-policy fix is committed locally as `60471a1f7c1bdc99b4a48227573c679d0252ce5e`. Four staged/committed blobs and the empty index were read back. Nothing pushed.
- Fresh complete Windows Python3.11 verification on that frozen checkpoint completed: **784 collected/executed, 782 passed, 0 failed/errors, 2 skipped**, no incomplete roots, unchanged before/after source identity. All retained files were copied with byte/hash comparison into `.agent-work/autonomy-quality/python-retry-v3/`; `independent-readback.json` records the original scratch provenance. This is the baseline checkpoint's scope, not hosted Linux/Windows CI or a rerun on subsequent C04 native changes. The original late-timeout incident remains unexplained, not erased by this pass.
- The explicit-CLI skip passed separately with the source-matched frozen binary (`skip-cli-retry-v1.xml`); the Windows dangling-symlink guard is unexecuted because creating that fixture needs privileges. Neither is silently counted as a full-suite passed case.
- OpenCode/DeepSeek's reduced single-response proposal completed with normal stop and unchanged copied inputs (`opencode-deadline-retry-v3/receipt.json`). It supplied timing hypotheses, not a proven fix. Parent rejected its inaccurate Semaphore terminology, unsupported timer-precision claim and claim that nonreproduction rejects a hypothesis. Runtime code and assertions are unchanged.
- C04a bounded contract is saved at `.agent-work/autonomy-quality/c04a-contract.md`. Missing-feature RED was actually observed against the existing engine library (`c04a-missing-feature-red.json`). An initial standalone Cargo attempt was stopped during dependency compilation because its separate lock selected a different syn version; no test verdict is claimed for that interruption. Use the owning workspace lock/cache for consuming checks.
- Compiler types/validator/rendering/publication and focused tests are integrated and **verified only as the bounded C04a non-executing library slice**. Obtain the containing local checkpoint from Git history; do not infer commit state from a prepared file. The earlier 11/12-case passes remain historical. The criterion-free-task defect has actual RED (`c04a-empty-task-red`) then GREEN evidence. Independent full-spec review (`deleg_38c5b8e1`) returned FAIL, not PASS: its old validator hash predated that fix, but its second finding was real—global-ID decoration bypassed native vague-criterion refusal. Parent reproduced it unchanged (`c04a-intake-policy-red`), then reused native intake on undecorated approved requirement text before rendering. No native intake policy or existing runtime symbol changed.
- Current **18 focused tests pass** across both compiler targets (`c04a-focused-v5`), and strict engine Clippy passes (`c04a-clippy-v2`), with unchanged inventories. New coverage includes actual aggregate-emission overflow with individually bounded/pinned inputs, exact decoded contract Context, distinct app/task goals, assumptions/non-goals, ordered multi-task/local-criterion/evaluator mapping, requirement-count edges and valid maximum, task-count outer edges, duplicate dependencies and serial global ownership conflict. Common input construction is shared in `tests/app_contract_support/mod.rs`; files remain within the ~300-line budget. Offline owning-workspace resolution added only the engine's two declared dependency edges, not version upgrades. The stopped standalone proof is not a failing verdict for these workspace runs.
- Earlier renderer/publisher review (`deleg_64b9673c`) was bounded source PASS. Its unchanged four production-module hashes still match, while tests and compiler-document clarifications have since changed. Preserve its exact comparison receipt (`c04a-render-publish-review-readback.json`) rather than claiming an all-files final match. Lock contention, linked targets and failure residue remain unexecuted additional boundaries; no hostile-writer/no-clobber or power-loss guarantee is inferred. Final re-review (`deleg_0d1dad22`) returned **specification PASS and quality PASS**, no required changes. Parent matched all nine reviewed identities, including compiler documentation, plus every one of 343 current native inputs against both focused-v5 and Clippy-v2 before/after inventories. `c04a-final-review-admission.json` retains exact pins and predecessor receipt hashes; this admits only the bounded compiler source to downstream regression checking. Worktree-correct graph coverage remains UNKNOWN (unindexed checkout).

Completed downstream verification: `c04a-consuming-v1` passed **36 tests** across `specparse_preservation`, `criterion_acceptance`, `workflow_recovery` and `workflow_parallel`. Together with the disjoint 18 compiler tests, this is **54 scoped Rust tests**, not a full workspace result. Strict engine Clippy (`c04a-clippy-v2`) and all nine explicitly scoped Rust-format targets (`c04a-scoped-format-v1`) passed. Every stage's process/stream hashes, completed exits, complete pipes, named tests, result groups and source inventories were independently reconciled against all 343 live native inputs and nine review pins by the executed `.agent-work/autonomy-quality/c04a_final_readback.py`; result: `c04a-final-readback-v1.json`.

The optional wider `c04a-format-v1` workspace check **failed**, unchanged source, on 18 pre-existing files outside this compiler change. All 18 current texts match HEAD modulo CRLF only (`c04a-workspace-format-baseline.json`); no Research/REE/API/server formatting was changed. Preserve that failed record and do not claim C02 or full workspace formatting clearance from scoped formatting. The outer queue exited1 because of this format step, not a failed consuming test. The first baseline-reconciliation observer also failed on Windows extended-path prefix parsing; a corrected relative-crate parser produced the retained comparison rather than rerunning tests.

Next: C05 independent grader preparation/challenge, followed by separately qualified open-weight worker and native real-app journeys; broader C01/C02 hosted-platform/workspace gates remain open. C04a produces approved native inputs, not model proposals, safe arbitrary shell commands, a generated app or containment. There is no new compiler CLI subcommand. Keep C04/C05/model/app acceptance distinct, preserve original failure evidence and use existing native execution authorities. No push/merge/deploy.

## Retry recovery — superseded baseline preparation

The new continuation retries missing review and damaged diagnostic evidence before opening C04 production edits. No push, merge, deployment or new provider fallback is authorized.

- `client-pytest-diagnostic-v1/receipt.json` is now 19,425 NUL bytes and its three XML files do not parse. Preserve them as damaged evidence; historical terminal output is not intact retained acceptance.
- A fresh external diagnostic, `client-pytest-diagnostic-v2`, passed the unchanged isolated case, its immediate predecessors, and all 19 owning-file cases on the existing Python 3.11 environment. Receipt and three XML documents were independently parsed, and client/test hashes match current source. Instrumentation changes timing; no historical incident attribution or full-suite clearance is claimed. No production runtime patch was made.
- `ci-focused-retry-v1` completed 31 focused runner/bridge-CLI cases with zero failures. Its receipt binds the runner, focused tests, CI YAML and verification documentation before/after. An initial mistaken test path collected nothing and is not a test pass.
- Current CI/plan/document bytes still match all three pins in `ci-envelope-v1/receipt.json`. Current official GitHub workflow syntax confirms distinct step termination and job cancellation policies; the configured bounds are operator allowances, not guaranteed artifact delivery.
- Independent CI specification and quality review both returned bounded PASS. Parent reconciled the inspected source identities against current files; no required corrections. The reviewer noted that the plan also updates its status/authorization paragraphs, which are explicitly included in this checkpoint's scope. Hosted Linux/Windows behavior remains unexecuted.
- The previously skipped real-CLI worker qualification fixture passed separately (`skip-cli-retry-v1.xml`) against the frozen CLI whose SHA-256 and all 335 native source identities were rechecked. It uses scripted loopback Ollama responses; it is not model inference. The dangling-symlink test remains a Windows privilege limitation, not a passed guard.
- The C04 investigation returned a concrete non-executing native compiler design. Keep proposal fields separate from operator commands; reuse native graph/spec/check admission, exact ordered local criterion IDs, and the existing workflow runner. Library compiler first; no new CLI/scheduler is required for the first slice.
- OpenCode's first retry returned no events in 90 seconds. The second text probe passed in about 62 seconds, but its multi-step proposal timed out at 240 seconds without an artifact. A final single-response source-excerpt proposal is pending. No partial response is admitted as completed research or worker qualification.
- Worktree-correct `gitnexus detect-changes --repo ghost-autonomy --scope all` timed out at 60 seconds. Graph change coverage remains UNKNOWN. Current CI changes contain no code symbols; C04 impact must be attempted before existing native symbol edits.

Next: reconcile the review and OpenCode result, save only the accepted CI observation slice locally, freeze source for one complete Python rerun, explicitly disposition skips, then implement the researched smallest C04 compiler contract. Do not change test/component deadlines or call a running queue accepted.

## Latest reconciled evidence — earlier checkpoint resume

The user now authorizes committing completed work, planning the next slices, and continuing with scoped subagents plus OpenCode/DeepSeek. No push, merge, deployment, paid resources, global configuration changes or model installation is authorized. This is a bounded implementation checkpoint, not acceptance of the entire autonomy roadmap.

- Checkout: `C:/Users/pc/Documents/projects/ghost-autonomy`; branch `feat/autonomy-research-ree`; inherited parent `dff8589e9a4f40a00d2db517913f44f2f63d5d59`. Obtain the checkpoint hash from Git history rather than treating the inherited parent as the new commit.
- Parser requirement-preservation and mixed pytest/unittest verification are implemented. Both prior independent source-review admissions still match every reviewed file byte: `c01-review-admission.json`, `c03-review-admission.json`. Existing review/test evidence is reused, not presented as a fresh runtime pass.
- The final unchanged-source engine diagnostic completed: `c03-engine-backtrace-v2/{receipt.json,independent-readback.json}` records 117 passed, 0 failed, 0 ignored across 16 result groups. Recovery rechecked all 335 native source identities with no mismatches. Earlier long-path and 300-second parallel-workflow failures remain preserved and unexplained; this later pass is not parallel reliability qualification or a full-workspace PASS.
- Complete Python execution finished: 784 collected/executed, 781 passed, 1 failed, 2 skipped, 0 errors, no incomplete groups. Authoritative retained report: `c01-consuming-v2/python-evidence/result.json`. The RustClient stalled-header deadline case failed in that suite; ten isolated instrumented cases passed in `client-deadline-diagnostic-v1`. The isolated pass does not clear the full Python gate.
- The fresh CLI task-tracker journey passed 14 named assertions, including actual browser create/complete/reload/restart, seeded defect rejection/scripted repair and accepted resume without worker replay. Retained artifact commit: `3059b53c920c2f100a5686af00effdc7b307d45e`. Evidence: `fresh-cli-app-v1/{receipt.json,independent-readback.json}` and `fresh-cli-app-capture-v1/receipt.json`. This is an authored deterministic worker, not model-generated software.
- CI's Python job is still 10 minutes while the runner permits 900 seconds for each of six child roots. Correct this observation-envelope mismatch separately; do not increase component/test deadlines or label local execution hosted CI.
- Full workspace formatting, workspace/TypeScript/package/platform gates, real-model app qualification, containment and C04 onward remain open. Overall autonomous Factory acceptance is false.
- Commit preflight reused exact matching bounded reviews and scanned the explicit 13-path source/document scope without credential findings. `gitnexus detect-changes --repo ghost-autonomy --scope all` was attempted and failed because this checkout is unregistered. Graph change coverage is UNKNOWN, not PASS; the old sibling index does not cover this continuation. Preflight evidence: `recovery-closeout-v1/preflight.json`.

All abbreviated evidence paths above are beneath `.agent-work/autonomy-quality/`, intentionally ignored. Preserve original evidence and sibling worktrees. `LIVE-RESUME.json` and the snapshots below predate final diagnostic completion and must not override these completed receipts.

### Ordered continuation

1. Commit only the completed scoped source/tests/docs/plan after staged scope/secret and blob checks; verify the resulting local commit and empty index.
2. Diagnose the retained Python deadline failure without weakening deadlines. Align CI observation and evidence-upload headroom with its complete multi-root command. Use exclusive paths and independently verify any OpenCode proposal.
3. Freeze corrected source and run one reconciled complete Python suite; disposition both skips. Complete remaining native/package/platform gates without claiming hosted CI.
4. Continue the saved autonomy-quality plan's narrow C04 app-contract compiler, then independent grader qualification and bounded final-app correction. Reuse native workflow authority; do not add another scheduler.
5. Keep OpenCode development assistance distinct from Factory worker qualification: a DeepSeek CLI probe is not an accepted model-generated Factory app. Self-hosted Factory model and containment gates remain separate.

## Historical implementation snapshot — superseded where later receipts differ

This snapshot originally preceded staging/commit authorization and the final engine/Python/app results. Its pending/RED statements below are retained history, not the latest resume authority.

## Current code and verified scope

- C03 parser correction is implemented: unsupported sections/preamble survive into constraints; fences preserve data and out-of-scope labels; inline backticks remain compatible; duplicate authoritative sections/titles and unclosed fences refuse. Eight native regressions passed, including actual SliceWorker prompt transport. Matched independent source-review admission: `.agent-work/autonomy-quality/c03-review-admission.json`. Semantic completeness/general Markdown conformance remain outside scope.
- Fresh native CLI build completed with unchanged335-input inventory: `c02-cli-build/receipt.json`. Exact executable frozen at `.agent-work/autonomy-quality/frozen-cli/ghost-cli.exe`, SHA-256 `813c5c5d75844d412d7372c3f989931381b8b47155b4e322edf0298a32f89e2b`,137222536 bytes. It starts from its delivery directory with only Windows System32 on PATH. Debug-artifact startup is not full C02 or app acceptance.
- Actual build cache is this checkout's `target/`: capture scrubs CARGO_* environment settings, so the originally intended Charlie target/debug settings were NOT effective. Later commands explicitly set `--config build.jobs=1`. No sibling cache writes. Old binary reuse correctly refused changed source (`old-native-reuse-refusal.json`).
- C01 adds six-root pytest/unittest verification, exact case/phase/JUnit reconciliation, bounded evidence, source pins and CI wiring. Isolated Python3.11.15 at `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/factory-quality/python311-env/Scripts/python.exe` has verified pytest8.4.2/psutil7.2.2. No hosted CI ran.

## Evidence and open gates

All short evidence names are beneath `.agent-work/autonomy-quality/`.

- Original native RED: raw Cargo exit101/six failures are retained; the outer summary itself failed with KeyError(valid). `c03-red-observation.json` reads that evidence without rewriting the failed summary.
- Earlier six-test/32-library-test/strict-Clippy passes are historical for the final expanded parser. Review edge cases were reproduced by `c03-review-red` (5 passed/3 failed), then corrected in `c03-review-green` (8 passed/0 failed/0 ignored). Current matched source review PASS is bounded, not full workspace acceptance.
- Full engine package `c03-engine-consuming/` failed on Windows Git revision disambiguation under an overly long temporary path. Disposable `git-path-proof.json` reproduced short-path success/long-path failure, with explicit `--` also succeeding. Unchanged isolated native control `c03-git-short-control` passed after the operator selected a shorter owned scratch path. However full `c03-engine-consuming-short/` then failed the same test's300-second timing bound. No test/product deadline or assertion changed. Full engine acceptance remains RED; the timing failure's exact cause is unestablished.
- `qualification-queue-v1/receipt.json` records the expected stop at the failed native gate. It did NOT run the subsequent Python/app stages. Do not relabel or restart that failed queue. Independent Python and default-one-worker app diagnostics may proceed separately, but cannot clear the native regression gate or establish overall Factory acceptance.
- Python focused22 then24 passes are historical for newest reporter changes. Per-case swapped outcomes were reproduced in `c01-swap-red/`; a new attribution guard and pre-terminal progress guard both failed in `c01-final-guards-red.xml`, then source was corrected. Reporter now writes collection/progress evidence before completion and labels totals as reconciled-groups-only with incomplete groups explicit.
- Corrected focused runner plus owning bridge CLI verification completed:31 passed,0 failed/errors/skips on Python3.11. Current-source readback `c01-focused-readback.json` and independent source-review/hash admission `c01-review-admission.json` both passed within that bounded scope. The complete Python suite remains unaccepted.
- `c01-consuming-v1/result.json` is preserved FAILED diagnostic: main root timed out after900 seconds; completed other groups reconciled179 cases (177 passed/2 failed). This is NOT a whole-suite total. A later scoped process inspection found no retained Python/Node/Java children referencing that run, not universal descendant attestation.
- The two completed bridge failures were actual Windows Python3.11 cp1252 crashes printing Unicode arrows in help. Only the module descriptions in `research_factory_bridge.py` and `verify_research_factory_bridge.py` were changed to ASCII; no execution authority changes.
- New collection-only probe found605 main-root cases on that snapshot, not execution. The timeout's exact cause is unestablished. Use the new journal and serialize expensive verification; preserve component deadlines and negative controls.
- Full workspace formatting failed on18 inherited files outside parser (`c02-format/process/`). No mass formatting, full workspace pass, full package release or TypeScript/hosted Linux-Windows CI pass claimed.
- Hyper-V was discovered but VM inventory was permission-denied; do not bypass it. No usable WSL/Sandbox/Containers/Docker/Podman backend was qualified. Resource samples remained below frozen model reserve. No inference, model installation, threshold reduction or hosted fallback occurred.

## Next actions under existing authorization

1. Retain the native parallel deadline failure; do not increase its300-second bound or claim full engine/workspace acceptance. No duplicate Cargo run is currently intended.
2. Freeze effective source/tests/config/docs for an independent six-root Python run. Use a shorter evidence/temporary root and an explicit3600-second per-group operator observer envelope after the605-case root exceeded the initial aggregate900-second envelope. This does not change any test/product/negative-control deadline. Retain all failures/skips/progress; no comparison of throughput or scientific gain is implied.
3. Exercise the fresh frozen CLI through its actual supported app workflow. Keep authored-worker orchestration, browser/API/persistence acceptance and real-model generation distinct.
4. Close baseline/platform/package gates in small scoped cards; then advance C04+ contracts/evaluators. Full autonomy remains unfinished.

All initial delegated writers/auditors returned. Parent owns integration. No staged files, commits or publication. Preserve evidence and sibling worktrees.

## Historical startup snapshot — superseded; do not follow its pending instructions

User authorized execution of `.hermes/plans/ghost-factory-autonomy-quality-plan.md`; no commit/push/merge/deployment authorization.
Checkout `C:/Users/pc/Documents/projects/ghost-autonomy`, branch `feat/autonomy-research-ree`, base `dff8589e9a4f40a00d2db517913f44f2f63d5d59`.

## Current work, not acceptance

- Parent owns CI/dependencies, native parser correction and integration.
- Writer `sa-0-58046a14` owns only new `scripts/verify_python_suite.py`, optional `scripts/python_suite_report.py`, and `tests/python/test_python_suite_runner.py`. Await final result, inspect files and independently verify before full consumption.
- Auditor `sa-1-e95b046c` performs read-only toolchain/isolation discovery. No build/cache/service changes assigned.
- CI now installs `requirements-test.txt`, invokes the new suite runner, and retains evidence. Patch tool timed out after writing; exact current YAML was read back. No CI run has occurred.
- New requirements currently pin pytest 8.4.2 and psutil 7.2.2. Python 3.11.15 exists under the uv managed installation. Isolated env created at `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/factory-quality/python311-env/Scripts/python.exe`; both requirements installed successfully. Global interpreters/toolchains unchanged.
- Reproduction: Python3.12 unittest on existing `test_ree_ai_intervals.py` runs 0 tests (exit5); pytest collects 52. Collection is not test execution.
- New `crates/ghost-engine/tests/specparse_preservation.rs` covers unsupported headings/preamble, code fences, duplicate sections, unclosed fences and actual SliceWorker prompt readback. Production parser is NOT modified yet.

## Active native RED run

Parent-owned process `proc_b396d663c464` runs an offline Cargo engine integration test, using exclusively Charlie target `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/ghost-autonomy-quality-target`, one build job and debug info disabled. It is a fresh build, not reuse of the historical binary. Completion is pending; do not infer RED or PASS from compile progress.

- Supervisor: `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/factory-quality/run_cargo.py`.
- Evidence: `.agent-work/autonomy-quality/c03-red/{started.json,process/,receipt.json}`; terminal receipt appears only on completion.
- Test command: `cargo test --manifest-path C:/Users/pc/Documents/projects/ghost-autonomy/Cargo.toml -p ghost-engine --test specparse_preservation --locked --offline -- --test-threads=1`.
- Source inventory binds Rust/manifests before/after; Python writer changes do not belong to this native inventory.
- Once RED is actually observed, fix parser conservatively: preserve unsupported sections/preamble in effective constraints, keep fenced example headings as data, reject duplicate authoritative sections/unclosed fences rather than silently reinterpret. Run focused GREEN, engine consumers, lint/build and review on frozen sources. Do not edit existing tests to weaken them.

## Impact boundary

`gitnexus impact parse --repo ghost-autonomy --file crates/ghost-engine/src/slice/specparse.rs` timed out. Disambiguated `ghost-factory` index call completed with LOW, four indexed direct callers, zero indexed processes. This is historical sibling-index coverage, NOT current-worktree coverage. Current manual consumers: CLI check, API scheduler_config, slice runner, workflow contract validation and combined-tree integration. Preserve that limitation in acceptance reports.

## Next gates

1. Consume writer/auditor results and existing native RED completion; do not launch duplicate Cargo jobs.
2. Independently review runner; freeze Python source/tests/config and run all six groups on the isolated Python3.11 env. Missing/omitted collection and source drift must fail. Reconcile exact cases, failures/errors/skips, not historical totals.
3. Finish parser correction and real prompt proof. Native source changes invalidate old binary reuse until rebuilt/requalified.
4. Advance the original plan within current authorization; model/app/containment milestones remain open, not implied by baseline fixes. All evidence and sibling work remain preserved.
