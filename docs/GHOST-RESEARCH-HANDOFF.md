# Ghost Research — next-session handoff

**Resume from the final "Windows engineering verification completed after `1ec6a28`" section.** Earlier checkpoint statuses and pending-verification lists are historical. The final section closes the remaining Windows engineering verification tasks, not scientific validation, model autonomy or full GR-M0 acceptance.

## Quick handoff — in simple English

### What is finished

Ghost Research can save a study, run bounded configuration experiments, compare results, keep the evidence, stop safely, inspect status, reproduce an eligible completed result and export a report. Windows Ctrl+C/Ctrl+Break cancellation now belongs to the controller, so a worker cannot die directly from the console broadcast and turn cancellation into a false failure. Scheduling, confirmation reuse, report identity and regular-file payload accounting are checked rather than assumed.

All intended Research implementation is committed locally. Recent checkpoints are `3609404` (old test fixtures), `ef09214` (console isolation), `1ec6a28` (preservation handoff) and `c37cdcc` (completed acceptance record). Later changes to this handoff are documentation only. The completed checks are **503 Rust tests**, **35 Research Python tests**, **92 Factory Python tests**, **50 frozen pilot checks** and **42 frozen lifecycle checks**. The final verification section below preserves exact source, executable and review evidence; do not add overlapping focused checks to these totals.

### Can it be used now?

**Yes, for the supported manual, trusted-local Windows benchmark workflow.** The current workload tests context-selection configurations against the registered Python ranker/scorer and checked-in synthetic benchmark. It runs on CPU and needs neither the Factory server nor a model service/GPU/cloud account. A DEFER/no-improvement result is valid; a successful fixture comparison does not authorize changing another project.

**Not yet:** arbitrary research questions, model-generated code, unattended improvement of Factory, production-quality scientific claims or automatic adoption/deployment. The checked-in corpus is conformance data, not a secret unseen test set. Workers are trusted host programs, not security-sandboxed strangers. Do not use this as a way to execute untrusted downloaded code.

### How to use the verified executable

These commands are for **Git Bash on this Windows machine**, not PowerShell. CLI help and these option names were checked against the frozen executable; the full journey already passed the consuming harness. This handoff did not launch another experiment. Keep new outputs distinct and never overwrite previous evidence.

```bash
base="C:/Users/pc/Documents/projects/ghost-research-m0"
research="$base/.agent-work/gr-m0-completion/finish-frozen-final-v11/ghost-research.exe"
python_exe="C:/Users/pc/AppData/Local/hermes/hermes-agent/venv/Scripts/python.exe"
stamp="$(date +%Y%m%d-%H%M%S)-$$"
store="$base/.agent-work/manual-study-$stamp"
report="$base/.agent-work/manual-report-$stamp"

"$research" init --store "$store" --study-id demo \
  --benchmark-root "$base/research/context-selection" --python "$python_exe"
"$research" run --store "$store" --study-id demo --allow-trusted-local
"$research" status --store "$store" --study-id demo
"$research" export --store "$store" --study-id demo --output "$report"
```

The exported report is outside the study store on purpose. While a run is active, another terminal can use `cancel --store <same-store> --study-id demo`; save the actual store path from the first terminal. For a separately acknowledged linked replay of an eligible completed study, use `reproduce --store <same-store> --study-id demo --replication-id demo-copy --allow-trusted-local`. Do not silently rerun an interrupted/unknown attempt, remove locks or bypass an unresolved-effect warning. Inspect retained evidence first. The executable SHA-256 is recorded in the final verification section; a different binary is not automatically qualified by these results.

### How the Factory pieces connect

Think of **Factory as the workshop**, **Research as the test laboratory**, and **reverse engineering as a separate observation/input lane**. Agents/models are replaceable workers, not the authority deciding that a job is finished.

```text
Approved specification + explicit checks + task ownership
                    |
           Rust Factory workflow/engine
                    |
     Explicitly selected worker in its own worktree
                    |
       Tests + criterion checks + bounded repair
                    |
      Checked combined artifact + saved evidence
                    |
    Separate approval for integration/push/deployment

Research experiments -> report -> operator review -> possible Factory task
REE observations -> approved selected examples/spec -> possible Factory task
```

- **Rust owns truth:** contracts, task dependencies, process supervision, durable state, verification and acceptance. The current Factory workflow runs one builder, or explicitly two isolated builders, and checks the combined code. Its opt-in repair policy is bounded, not an endless retry loop. The single-job API scheduler is a separate entry point; it is not permission to run a second controller against the same active repository.
- **Python supplies specialist work:** Research currently runs the registered ranker and scorer as separate processes. Python results must pass Rust's identity/evidence checks; Python does not own campaign truth.
- **DMR-X is a model-access/routing component:** a configured coding worker can use a model provider, but that does not replace Factory's checks. Research's current experiment workflow does not call DMR-X. This handoff did not qualify a new live model connection or automatic worker selection.
- **TypeScript is the intended UI/control layer:** it consumes Rust APIs/events. The architecture diagram is not proof that a complete dashboard or all roadmap integrations are delivered.
- **Research shares code-level building blocks, but is not operationally integrated into Factory `main`.** On the Research branch its library depends on `ghost-storage` and `ghost-process`, and its own CLI owns the experiment lifecycle. The inspected `main` workspace does not yet include the Research crates. A person must turn an eligible report into approved Factory work. No automatic Research-to-build-to-deploy loop was implemented or enabled here.
- **REE has an explicit operator bridge in its own branch:** selected observed examples can become a Factory Markdown spec and a candidate can be checked against those exact examples. That is not proof of general equivalence. The REE runtime handoff is `C:/Users/pc/Documents/projects/ghost-reverse-engineering/docs/REE-RUNTIME-HANDOFF.md`; its code was not requalified or merged in this Research session.

### What the next session must know

1. Resume Research at `C:/Users/pc/Documents/projects/ghost-research-m0`, branch `feat/ghost-research-m0`. Read this quick handoff and the final verification section. Find the latest handoff commit with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`. The four previously pending verification tasks are closed; do not restart them just because old receipts say running.
2. Research is **not merged into Factory `main`**. At this handoff inspection, Factory `main` was `58859c12d12c1606b059ef48caf6563c7b3f9ad7` and had separate uncommitted bounded-repair implementation/tests/docs plus unrelated work. This session did not stage, commit, overwrite or certify those changes. Its own current owner/status is documented at `C:/Users/pc/Documents/projects/ghost-factory/docs/FACTORY-HANDOFF.md`; recheck it before any cross-branch integration.
3. Remaining Research product work is to qualify meaningful real benchmarks/holdouts and a local open-weight proposer, then separately design/review consumer adoption and any stronger generated-code isolation. Better model hardware/readiness is not provided by passing deterministic fixtures. Check the original `.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md` rather than inventing a new scope. Model provisioning, new inference, merges and deployment need their own authorization.
4. Unix, console-close/logoff/shutdown, hostile-code containment and automatic unknown-effect reconciliation remain unqualified. Preserve conservative replay fences. Disk accounting covers regular-file payloads, not physical disk blocks or a malicious writer.
5. Disk space is still tight and other worktrees share C:. Check live resources before building. Use only Research's target, the documented warm GNU/MinGW environment, one build queue and fresh evidence names. Do not delete evidence, apps or unrelated caches. The preserved low-space stop and intentionally ended compression sweep are not pending jobs.
6. All completed Research work and this handoff are local commits only. No push, merge, deployment or scientific-improvement claim is authorized by this handoff. Generated `.claude/`, `AGENTS.md` and `CLAUDE.md` remain untracked GitNexus files, not missing implementation.

## Resume location and ownership

- Repository/worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.
- Branch: `feat/ghost-research-m0`.
- Accepted starting commit: `983342baabb0a876dfee1f8ec3c9f6c816c9099a`.
- Find the checkpoint containing this handoff with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`; do not guess a commit ID.
- The primary checkout `C:/Users/pc/Documents/projects/ghost-factory` has unrelated unfinished Factory changes. Do not reset, stage, copy or commit those as Research work. No merge into main or push was authorized.
- The user authorized committing completed Research work and saving this handoff. This is an INITIAL SUBSTRATE/PILOT checkpoint, not completed GR-M0 or autonomous research.

## Plan and delivered code

The complete cited implementation plan is preserved in `.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md`. Its status is still a plan; its proposed commands and cards are not blanket completion claims.

Implemented portions:

- `crates/ghost-research/src/contracts/`: strict standalone study/configuration/digest/metric/trial/finding contracts. Unsupported confirmation fails closed; fixture findings cannot authorize adoption. The current contract set is an initial subset of the full planned protocol.
- `crates/ghost-research/src/strict_json.rs`: bounded recursive duplicate-key and nesting rejection.
- `crates/ghost-storage/`: stable never-unlinked kernel locks, bounded byte records and same-directory staged atomic publication. A cleanup guard is constructed only after exclusive file creation succeeds. An exact temp-name collision regression reproduces and prevents deletion of foreign evidence.
- `crates/ghost-runtime/src/store.rs`: uses the neutral primitives; Factory retains Job identity, terminal-regression and CAS behavior. Existing Factory assertions were not weakened.
- `crates/ghost-process/src/{capture,receipt}.rs`: one shared capture algorithm behind legacy output wrappers; bounded prefixes, explicit cancellation, optional final byte counts, caller-owned evidence sink and bounded owned-process cleanup. Failure drains retain both pipes through termination, then allow 100ms/64 chunks per stream. Stream EOF/completeness is separate from process/trial success.
- `crates/ghost-process/tests/failure_capture/support.rs`: the missing `assert_certainty` helper was added during checkpoint preparation. Test helpers are extracted rather than duplicated. Final byte counts are known only after observed EOF; failure does not force an actually observed count to unknown.
- `research/context-selection/`: config-only lexical ranker and independent complete-obligation scorer. Synthetic corpus: 11 sources, 10 queries, 8 positive, 2 negative, 11 obligations. Checked-in fixtures are conformance data, not an unseen scientific holdout.
- `research/context-selection/tests/test_work_admission.py`: limits the whole invocation to a conservative 50,000 window visits before expansion. Ranking retains descriptors, not decoded text for every window. Oversized workloads fail explicitly rather than silently truncating selection.
- `crates/ghost-research-cli/`: independently runnable `ghost-research` binary with `check`, `check-candidate`, `capabilities`, and `pilot`.
- `crates/ghost-research/src/pilot/`: captures source/data bytes, runs original baseline and a finite grid through real separate ranker/scorer processes, reconciles case/metric identities and aggregates, checks input/configuration/script integrity, retains failed evidence, and executes a fresh reconstruction. It deliberately issues DEFER/no adoption.
- `scripts/verify_research_pilot.py`: source/binary identity and smoke checks, including no-overwrite, acknowledgement, raw stream hashes, nonzero-with-perfect-stdout rejection, and configuration/workload mutation rejection.

## Observed experimental result (historical first pilot)

The first executed pilot's baseline satisfied all 11 obligations (macro recall 1.0) but produced two negative-query false positives. The three candidates had macro recalls 0.9375, 0.9375 and 0.875, with zero negative-query false positives. Each lost required evidence; no candidate met the frozen primary/cohort improvement rule. The baseline was reconstructed successfully. Finding: DEFER, adoption ineligible. This is not evidence of improved coding quality or generalization.

The first smoke receipt `.agent-work/research-pilot-first/receipt.json` passed 46 checks, before the last corrective changes and expanded mutation checks. That receipt is historical, not certification of later source. Raw evidence directories remain local/ignored and are not committed wholesale.

## Verification ledger

- Historical primary-checkout baseline: 129 process/runtime/API tests passed. Nine were unrelated uncommitted `custom_output_limits` tests absent from the isolated accepted base; do not mix the baseline scopes.
- Historical integrated Rust run passed before the final failure-drain/helper revisions.
- Storage collision was actually reproduced RED, corrected, and storage's eight tests passed.
- Controller independently executed the original 26 Python benchmark tests successfully. The corrective writer reported 33 passing tests and 200 UTF-8 equivalence cases; independently verify its final revision rather than treating its report as a controller receipt.
- Checkpoint verification is recorded in `.agent-work/research-checkpoint/`; read actual logs and the verification addendum below. A timeout or started background process is not a pass.
- The two old compile errors (unfinished MetricName migration and unchecked `.into()` in its new test) were fixed. They are not current blockers.

## Local commands

Use native Windows paths for native programs. Discover existing tool/process state before starting another compiler; never kill unrelated processes. MSYS2 MinGW exists on the observed host, and a shared target cache has been used with one serialized Cargo queue:

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR="C:/Users/pc/Documents/projects/ghost-factory/target"
cargo fmt --all -- --check
cargo test --workspace --locked --offline -- --test-threads=1
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo build -p ghost-research-cli --locked --offline
python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
python scripts/verify_research_pilot.py --binary C:/Users/pc/Documents/projects/ghost-factory/target/debug/ghost-research.exe --benchmark-root research/context-selection --output .agent-work/research-pilot-NEW-UNIQUE-PATH
```

The harness uses the actual `sys.executable`. Direct `pilot` requires an absolute `--python` native executable path and `--allow-trusted-local`. Output paths must be new: do not overwrite earlier evidence. Offline builds are valid here only because the needed dependencies were cached; do not assume cache availability on another machine.

## Remaining work — do not skip these gates

1. Close any current verification/review issue listed in the addendum; rerun consumers after each source correction. New source beside an older binary is not source-bound acceptance.
2. R3/R4: authoritative versioned study snapshots, reducer/CAS, persistent cancellation and cumulative campaign budget reservations/reconciliation. Pilot limits are not this lifecycle.
3. R6/R8: full evidence/receipt contracts and explicit ordered decision matrix; richer claim scope and adoption policy. The current pilot always defers adoption.
4. R9/R11: store-wide confirmation-use registry, frozen confirmation session, provenance/exposure tracking, crash/launch unknown-effect barriers and separately authorized reconstruction replay. Unique family strings alone do not prove source-disjoint holdout partitions: lease and receipt sources are shared across current synthetic cases.
5. R10: systematic scorer mutation/oracle audit and the full negative/fault inventory. Current tests cover important examples, not every blindspot in the plan.
6. R12: durable `init/check/run/status/cancel/reproduce/export` CLI journey and explicit full milestone acceptance. Do not present the prototype `pilot` as the complete research program.
7. R13 (only after accepted M0): qualify and execute an actual LOCAL OPEN-WEIGHT proposer. No API-only model dependency, paid inference or silent cloud fallback. A finite grid is not model autonomy.
8. R16: generated-source execution only after a genuinely qualified isolation backend. Process groups/Windows Job Objects, worktrees and scrubbed environments are not a hostile-code sandbox. Child network/model activity is currently unmeasured; zero counts are scoped only to controller-initiated calls.
9. Factory adoption stays separately reviewed/authorized; no automatic merge, push or deployment.

## Checkpoint verification addendum

Checkpoint verification completed on the corrected source:

- `cargo fmt --all -- --check`: passed.
- `cargo test --workspace --locked --offline -- --test-threads=1`: passed; 333 enumerated tests, zero failures, zero ignored. Counts were reconciled across 36 result groups rather than adding overlapping earlier runs.
- `python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v`: independently passed all 33 tests.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: passed.
- `cargo build -p ghost-research-cli --locked --offline`: passed.
- Expanded smoke harness: all 50 checks passed, including retained failure evidence, config/workload mutation rejection and fresh reconstruction. Receipt: `.agent-work/research-checkpoint/pilot/receipt.json`.
- The smoke receipt's 54 file identities and binary SHA-256 were independently read back and reconciled; no source drift was found. Some captured identities cover local test inputs, not committed product code. Binary digest: `sha256:13de896035ba38c215bb5d849d7ec0b1ed0512f4f7e6946b0cc2cbdfd360beff`.
- Independent pre-commit review: PASS, no security concerns or logic errors. Optional follow-up: clarify that the capabilities command's network/model flag describes controller functionality, not child containment; the pilot report already marks child activity unmeasured.
- Static staged-code secret/injection scan: no findings. Generated interrupted-test directories are retained locally and ignored, not committed.
- Repository-correct GitNexus changed-symbol analysis ran on the staged Research worktree. It classifies the footprint CRITICAL because process capture feeds existing Factory execution flows; consuming workspace regressions were therefore exercised. The scope consists of the new Research/storage/benchmark modules and their explicit process/runtime integration, not the primary checkout's unrelated WIP.

Full GR-M0 is STILL NOT accepted: the durable campaign/confirmation/recovery/adoption gates listed above remain open. No model-driven research, hostile-code sandbox, discovered improvement, merge, remote push or deployment is claimed.

## R3a checkpoint after initial pilot `98d0a2d`

R3a's study-state library foundation is implemented and verified in this worktree. See `docs/GHOST-RESEARCH-R3A.md` for its interface, scope, test commands, limitations and evidence paths. New code is confined to Research state/store modules, their tests and additive library exports; shared process/storage/Factory implementations are unchanged.

Current consuming verification: 360 Rust tests (including 27 new state/store tests), formatting, strict workspace Clippy, build, independent source review and 50/50 live pilot smoke checks passed. Product source identities, smoke identities, named checks and the frozen executable digest were independently reconciled. No candidate was selected; baseline reconstruction passed. Python unit-test counts above remain checkpoint evidence, not a new unit-test run.

Receipt: `.agent-work/research-r3a/verification.json`. Frozen executable: `.agent-work/research-r3a/executable/ghost-research.exe`. The existing pilot does NOT yet use the new durable state store, and its CLI command surface is unchanged. Continue with full R3 artifact/crash reconciliation and R4 cumulative reservations/cancellation integration before treating this as a durable research campaign.

This verified R3a slice is included in the checkpoint containing this handoff. Resolve its commit with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`; its parent checkpoint is `98d0a2d`. No push, merge, deployment or model inference was performed. Local evidence remains ignored and preserved.

Nonblocking review follow-ups remain: adapter-level rejection tests for duplicate keys, oversized records and linked/reparse paths; a combined near-capacity persisted cancellation/reopen test; and bounded parent-side child-test waits with cleanup. See the R3a task card. Closeout changes only documentation; the verified product source and frozen executable were independently rechecked with no drift before staging.

## R3b continuation from `172a28a`

The local continuation adds bounded content-addressed raw artifacts, strict artifact-backed receipt events, and snapshot reference verification before publication/on reopen. It closes the R3a rejection/capacity test inventory and changes the CAS parent to bounded owned-child handling. Four real child-process interruption boundaries cover synced staging, published orphan blobs, staged snapshot references and committed references before acknowledgement. See `docs/GHOST-RESEARCH-R3B.md` for exact scope/compatibility/limits.

Status: the bounded R3b artifact/reference library slice is accepted and included in the checkpoint containing this handoff. Resolve that checkpoint with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`; its parent is `172a28a`. Isolated-target consuming verification completed and its source/binary/counts were independently read back. Earlier source-drifting focused runs are not final acceptance. Receipts/logs are under `.agent-work/research-r3b/`. The user authorized this local checkpoint commit after verification. No push, Factory-source modification, inference or deployment was performed.

### Verification-target correction

While a concurrent primary Factory build used the shared target, the named CLI executable consumed by the workspace test journey contained primary's newer check-plan requirement, whose enforcing code is absent from this Research checkout. This confirms cross-checkout executable contamination; it does not establish the precise overwrite timing. Preserve `workspace-tests.{log,json}` as failed cache-contamination evidence; do not weaken tests or patch unrelated Factory source. Resume using this worktree's existing target instead:

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR="C:/Users/pc/Documents/projects/ghost-research-m0/target"
unset CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG CARGO_INCREMENTAL
cargo test --workspace --locked --offline -- --test-threads=1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo build -p ghost-research-cli --locked --offline
```

Debug/cache settings do not weaken assertions. Use an exclusively frozen freshly built Research executable for smoke checks; this continuation's freeze/smoke receipts are in the same evidence directory. The earlier shared-cache commands are safe only with coordinated ownership of ALL executables used by tests.

R3b remains a library slice: inline legacy receipts are not retroactively evidence-backed, raw bytes do not prove real execution, and the pilot still does not use this store. Full pre-sync crash/failure injection, process birth/nonce unknown-effect reconciliation, R4 cumulative reservations/dispatch cancellation and the later confirmation/evidence/CLI gates remain open. Do not automatically rerun a launched attempt or claim full GR-M0 acceptance.

### R3b final consuming verification and readback

- Receipt: `.agent-work/research-r3b/verification.json`; all required command receipts passed with exit zero and unchanged Rust/manifest identities.
- `cargo test --workspace --no-fail-fast --locked --offline -- --test-threads=1`: 388 enumerated passing tests, zero failures/ignored, across 47 result groups (including empty groups). The five new test targets contribute 28 cases, including their child-probe case; do not add the overlapping historical 81-test focused run.
- `cargo fmt --all -- --check`, strict workspace/all-target Clippy (`-D warnings`), and `cargo build -p ghost-research-cli --locked --offline`: passed on the Research-owned target with the default cached profiles and one build queue.
- Python benchmark unit invocation and independent closeout rerun: each passed 33 named tests (not added together); log counts reconciled. The closeout rerun captured and rechecked Python/input identities. Supplementary receipt `.agent-work/research-r3b/closeout-checks.json` passed: frozen executable version/capabilities exited zero with PATH restricted to the OS-discovered Windows system directory, without MinGW on PATH.
- Frozen executable `.agent-work/research-r3b/executable/ghost-research.exe`: help exited zero; all 50 uniquely named pilot smoke checks passed. SHA-256: `34735ce9ccc859de71e9d3c0506322fe9ee24fc93e6c5b1fd32573d12071eb6d`.
- Exact inventory/readback: 145 Rust/manifest identities match the consuming source and build. All 75 smoke identities match; two are retained ignored `.test-work-qr377ss6` input files, not product source. Binary identity matches the freeze and smoke receipts.
- Pilot result remains DEFER/no adoption: no candidate selected, baseline reconstruction matched. This smoke journey does not integrate the durable store or qualify model-driven research.
- The failed shared-target run and first isolated scheduler-timing failures remain preserved. The unchanged complete isolated retry passed; this does not establish that the prior timing failures can never recur.
- Independent spec and quality/security reviews passed; the separate closeout audit also passed after reconciling the complete source inventory and final receipts. Remaining nonblocking fixture-hardening work: bounded Windows junction creation, deadline-proof helper fixtures and strictly bounded cleanup if child termination fails. No production claim of hostile-writer or hardware-power-loss protection.
- Pre-commit worktree-specific staged change analysis: 18 Research code/test/documentation files, 113 indexed symbols and eight affected state/persistence flows; risk HIGH. The graph footprint includes new artifact/test symbols as well as modified reducer/store consumers. Full unchanged-source workspace regressions passed; no shared Factory implementation/manifests or local evidence/build outputs are staged. Exact staged Rust identities match the passing receipt; the staged static secret/injection scan found no findings and formatting passed again.

Next implementation slice remains R3/R4 runner integration and cumulative reservation/cancellation/unknown-effect reconciliation, followed by confirmation/evidence/lifecycle gates. Full GR-M0 is unfinished. Resume from this worktree; preserve the primary Factory checkout and all local evidence. Continuing implementation does not authorize commit, push, merge, deployment or model execution.

## GR-M0 completion continuation — IN PROGRESS, not accepted

This continuation started from `2fac9d5`. The user authorized finishing the remaining GR-M0 engineering gates, not model autonomy, hostile-code isolation or Factory adoption. Subsequently the user explicitly requested a local checkpoint commit and handoff. No push, merge or deployment is authorized. The checkpoint below preserves incomplete work; it is not a fully accepted milestone.

New code: `src/campaign`, pure `src/compare`, `src/confirmation_registry`, `src/program` (bundle, execution, context, runner, confirmation, reproduction/control), CLI lifecycle commands, new Rust negatives and `scripts/verify_research_run.py`. The kernel/store remain the authoritative truth. A backward-compatible `EvidenceSink.started` callback and consuming process-birth tests have also been added in `ghost-process`; no primary Factory checkout source was edited. See `docs/GHOST-RESEARCH-GR-M0.md` for the implemented interface and explicit limitations.

Evidence under `.agent-work/gr-m0-completion/`:

- `integration-check-1.log`: Research CLI/all-target check passed before subsequent corrections; historical now.
- `research-tests-1`: failed link, NOT an assertion failure. Interrupted incremental `campaign_cli` object files had zeroed COFF headers. Disk was not full; no caches/evidence were deleted.
- `research-tests-no-incremental-1`: Research and CLI suites passed, including the real init/run/reproduction/export journey, registry tests and decision matrix. Exact Rust/manifest identities matched before/after. Subsequent safety corrections make this historical, not acceptance of current source.
- `frozen-1/identity.json` binds that source snapshot and executable. `lifecycle-smoke-1` actually passed ordinary lifecycle, moved-input reproduction, linked immutable replication and paired independent synthetic controls, then reproduced a CLI exit-code bug: consumed-confirmation reuse produced a failed report but exit zero. This is a RED receipt, not full smoke acceptance.
- `python-audit-1`: all 35 benchmark/scorer tests passed, including independent control labels and three deliberately defective scorer mutations. Counts overlap historical unit invocations; do not add them together.
- `safety-red-2` reproduced missing absolute-clock/unknown-cleanup evidence contracts; the three corrected safety tests then passed in `safety-cancel-1`. That run also reproduced real cancellation failures under short record-lock contention. Bounded control retries are implemented but require consuming rerun.
- `birth-red-2` reproduced the missing process-start callback. Birth callback/source changes and their new tests still require GREEN verification. The earlier foreground `birth-red-1` was interrupted while compiling a different feature graph; its running receipt is not a pass.

Current build path is the Research-owned `target`, MSYS2 MinGW, `CARGO_BUILD_JOBS=1`, and command-local `CARGO_INCREMENTAL=0` to avoid the demonstrated corrupt incremental objects. Do not delete prior evidence or switch to the concurrent primary target. Selecting the same Research/CLI/process package set preserves dependency-feature unification; an isolated process-only invocation started a needless cold macro/runtime rebuild. The verification supervisor records continuous logs and source manifests; source drift invalidates a stage.

Open corrections before full acceptance: root-wide unknown-effect fencing across different study IDs; complete cancellation intent/cleanup/final-report accounting without weakening legacy terminal cancellation; materialize only the authorized dataset in a trial workspace rather than copying confirmation data into selection directories; verify init validation against the registered Python adapter; finish CLI failure/interrupt exit semantics and source-bound crash inventory; close independent review findings and run full unchanged-source workspace/fmt/strict Clippy/build/old pilot/new lifecycle acceptance. A successful subset or synthetic control is not a scientific discovery, unseen holdout qualification or complete GR-M0. Preserve all local evidence and the checkpointed continuation.

## Local unfinished-implementation checkpoint — authoritative resume section

### Identity and scope

- Directory: `C:/Users/pc/Documents/projects/ghost-research-m0`; branch: `feat/ghost-research-m0`; parent: `2fac9d5`.
- Resolve this checkpoint ID with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`. Do not copy a guessed ID into the handoff.
- The user requested saving completed implementation work and preparing another session, not continuing to implement new gates in this closeout.
- Research campaign/CLI/comparator/confirmation modules, their tests, shared process birth callback, Research-only CI additions and documentation are included. No manifests/dependencies or unrelated Factory implementation files changed.
- **Status: incomplete implementation checkpoint, not GR-M0 acceptance.** R3b at `2fac9d5` is still the last fully accepted engineering slice. Neither the old test receipts nor a local checkpoint commit certify this continuation.

### Priority work for the next session

1. Read the final closeout verification below before starting any compiler. The latest admission, process-birth, deadline/unknown-cleanup and cancellation changes must be judged by consuming receipts, not earlier RED invocations. Never sum overlapping test runs.
2. Finish **store-root unknown-effect fencing**: `program/runner.rs` refuses replay of the same study, and `program/reproduction.rs` rejects its unresolved parent; a differently named study can still acquire root ownership after a crash. Root ownership alone is not reconciliation. Do not kill an old PID without process-birth/nonce proof; the stored PID explicitly is not PID-reuse-safe kill authority.
3. Close cancellation accounting and dispatch-boundary races. Current code rereads cancellation before each capture and retries short record-lock contention; raw output is retained. Terminal Cancel still rejects later receipt/finding events, so cancellation may leave reserved/unknown attempts and no persisted final report. Preserve legacy terminal immutability while defining durable cancellation intent, final cleanup evidence and a safe dispatch admission boundary. Add cancellation between ranker/evaluator and before-spawn regressions.
4. Enforce phase isolation: `program/execution.rs::work` calls `bundle::reconstruct`, which writes **all** captured datasets into each trial workspace, including confirmation during selection. Materialize/verify only the authorized dataset and scripts. This is a trusted-local protocol exposure issue, not a claim of hostile-code sandboxing.
5. Close ledger contract gaps: final report bytes are not charged in `CampaignEvent::Conclude`; non-selection reservations are not bound by the reducer to a frozen finalist/session/phase schedule. Final selection capacity is now protected in count/time/bytes, but report/cancellation metadata and total on-disk materialization need explicit accounting. Reject arbitrary replay digests, repeated confirmation roles and unconfigured confirmation.
6. Make init/manual-replication creation safe under busy ownership and interruption: both currently create the study before acquiring lifetime ownership/configuring it (`program/bundle.rs`, `program/reproduction.rs`). A busy owner/crash can leave an unusable unconfigured study. Add busy-owner and create-before-configure crash regressions.
7. Verify complete CLI exit semantics. A previous smoke failure was **exit zero for a refused consumed confirmation**, not evidence that the registry admitted reuse. The CLI now maps returned `failed` to 4 and cancellation/interruption/blocked-unknown to 3; caught failed-baseline paths can still be returned as `completed` by the runner. Test missing/changed interpreter, failed baseline, reuse, cancellation, interrupts and reports together.
8. Complete fault injection and full milestone acceptance: all workspace consumers, strict workspace Clippy, build, original pilot smoke and the entire new lifecycle/crash harness on one unchanged source snapshot. The harness stops at its first failure: earlier RED smoke does not cover later interruption cases.

Bounded read-only scientific review found no HIGH/MED issue in confirmation freezing, paired schedule, registry binding or immutable linked reproduction; it explicitly did not verify the whole downstream evaluator/lifecycle. Lifecycle review returned NEEDS_REVISION with the concrete issues above. An earlier broad scientific review timed out and is not a PASS.

### Proven build environment and commands

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR="C:/Users/pc/Documents/projects/ghost-research-m0/target"
export CARGO_INCREMENTAL=0
cargo test -p ghost-research -p ghost-research-cli -p ghost-process --no-fail-fast --locked --offline -- --test-threads=1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --no-fail-fast --locked --offline -- --test-threads=1
cargo build -p ghost-research-cli --locked --offline
python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
```

Use one Cargo queue. The local ignored supervisor `.agent-work/gr-m0-completion/run_check.py` captures Rust/manifest identities, command, log, exit and source drift; it is available on this host, not a committed runtime dependency. Save each new invocation under a unique evidence name. The earlier `birth-red-1.json` was left with `running` after interruption; this is not a live process indicator or a pass. Check actual processes.

After a source-bound build, freeze `target/debug/ghost-research.exe` under a new evidence directory and run `python scripts/verify_research_run.py --binary <absolute-frozen-exe> --benchmark-root research/context-selection --output <new-output-directory>`. Also rerun `scripts/verify_research_pilot.py` against that same frozen binary. Preserve earlier failed logs/receipts and all raw streams. Do not reuse the primary Factory target or delete caches to manufacture a pass.

### Closeout verification

- `handoff-research-process-tests.json` / `.log`: completed with exit zero and unchanged Rust/manifest identities. **147 named Rust tests passed, zero failed/ignored**, reconciled against 30 result groups. Scope is exactly `ghost-research`, `ghost-research-cli`, and `ghost-process`, **not the entire workspace**. This includes the latest three adapter-admission regressions, three deadline/cleanup safety cases, two cancellation cases, four process-birth cases, decision matrix/registry tests and the real ordinary CLI journey. These supersede the corresponding RED receipts for this source; they do not certify every open review gate.
- `handoff-format.json`: `cargo fmt --all -- --check` passed on unchanged Rust/manifest identities. The closeout ran the formatter before tests; no further implementation changes were made afterward.
- `handoff-clippy.json`: strict Clippy passed for the same three packages with `--all-targets --locked --offline -- -D warnings`. Full workspace Clippy is still pending; do not expand the verified scope.
- `handoff-python-complete.json` / `.log`: fresh invocation completed with exit zero; **35 tests passed**. The earlier foreground `handoff-python.json` was interrupted by its 90-second tool deadline and remains a non-passing receipt. The successful retry was backgrounded. The supervisor's before/after manifest covers Rust/manifests, not Python; no Python source edits were made during closeout.
- `handoff-closeout-summary.json`: local reduced command statuses/counts. The 147 Rust named results exactly reconcile with aggregate results; all recorded Rust/manifest hashes were independently recomputed after checks and still match. Do not add overlapping historic suites to these totals.
- Worktree-specific `detect_changes --scope staged --repo ghost-research-m0`: completed after reindexing this worktree, and flagged **CRITICAL** because shared `ghost-process::capture` feeds existing Factory/runtime flows. Initial staged analysis reported 39 files, 424 indexed symbols and 105 flows. This is graph risk/scope, not proof of a newly observed Factory defect. Full consuming workspace regressions remain a required acceptance gate.
- Exact staged paths were reviewed for scope and scanned for private keys/provider credentials/credential literals: no findings. `.env`, `.agent-work`, temporary benchmark inputs, binary copies and raw evidence are not staged. The original build plan remains committed at `.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md`.
- **Not rerun in this closeout:** full workspace tests/Clippy, a separate fresh binary build/freeze, the old pilot smoke and the full new lifecycle/crash smoke. `lifecycle-smoke-1` remains failed/historical. The passing current CLI integration test is narrower; it does not supersede that complete harness requirement.

Local evidence directory: `.agent-work/gr-m0-completion/`. Generated data, executable copies, raw logs and helper prompts are intentionally ignored, retained locally and excluded from Git. No remote CI, push, merge, deployment, model inference or scientific discovery is claimed. The next session should continue the priority corrections above, not restart implementation from the R3b libraries or assume this checkpoint is full GR-M0.

## Fix continuation from `d340824` — in progress

The user authorized fixing the open gates and making progressive local commits; push, merge, deployment and model execution remain unauthorized. The Research worktree was clean at entry and had no live Cargo/Research processes.

First batch implementation (scoped verification complete; local commit closeout):
- Store ownership now scans bounded root-wide campaign history and fails closed for unresolved reservations/launches, including terminal cancellation with unresolved effects. A running abandoned campaign blocks new execution even when its label changes. No stored PID is used as kill authority.
- New `FileStudyStore::create_configured` publishes initial plan and configuration as one atomic snapshot under lifetime ownership. Both init and manual replication use it; creation failpoints surround publication.
- Trials materialize only their authorized dataset and three registered scripts; verification checks exact directory membership and captured digests.
- Campaign reports distinguish failed required execution/reconstruction from completed experiment comparisons, retaining normal no-improvement DEFER as a valid completed comparison.

Current local evidence: `.agent-work/gr-m0-completion/fix-root-red-1.log` reproduced all four root/busy-init regressions; `fix-phase-exit-red-1.log` reproduced phase leakage, invalid materialization and missing/changed-interpreter false success. One pre-existing artifact-tamper protection already passed. The original 11-test GREEN and six initialization regressions passed, but the later root-history corrections require the final `fix-batch-one-*-final-v2` receipts. These are the authoritative current-source invocation names; inspect their completed statuses, not start notifications.

Review also reproduced a legacy-history bypass with a frozen CLI (`legacy-fence-red-1/receipt.json`). The first stronger correction incorrectly blocked legitimate same-study legacy evidence reconciliation; existing artifact-publication and near-capacity tests reproduced that compatibility regression. The final exemption is strictly same-key legacy ownership, not configured campaign replay: different-key unresolved legacy records still fence dispatch, configured campaigns are not exempt, and the runner still requires a frozen bundle/fresh study. Focused corrected-source review passed. The final 12-test recovery/legacy/capacity invocation passed on unchanged source. Earlier `fix-batch-one-workspace-1` was deliberately stopped after source changed; the older `fix-batch-one-packages-final` consumed superseded source and is failed/historical, not a fresh blocker or acceptance.

The updated lifecycle harness isolates each crash case in a different store and adds cross-study bypass attempts without removing the same-study replay assertions. A concluded root must still permit fresh work. Final verification and executable freeze/smoke receipts use the `fix-batch-one-...-final-v2` names. Do not present a started stage, old binary or partial smoke receipt as a pass.

First-batch acceptance receipts are complete: recovery, three-package tests, scoped strict Clippy, build and format (`fix-batch-one-*-final-v2`) all passed with unchanged source. `reconcile_fixes.py` independently reconciled **166 named Rust tests**, 34 result groups, and the same 175-file Rust/manifest snapshot across these stages. The Python invocation `fix-batch-one-python-final` passed **35 tests**; no Python source changed. Frozen executable identity is `.agent-work/gr-m0-completion/fix-batch-one-frozen-final-v2/identity.json`, SHA-256 `3a7875dd4eeebd2576d60816db7e4ef4a68325091735ace9bbdeddda2afc5925`; pilot **50 checks** and lifecycle **42 checks** passed on those exact bytes. These are fixture/engineering checks, not scientific improvement or full milestone acceptance. Staged change analysis reported CRITICAL graph risk (75 symbols, 23 flows) within the 11 expected paths; scoped consuming tests passed, full-workspace gates remain pending.

Cancellation finalization/dispatch admission, frozen non-selection schedule validation, report/materialization accounting, full workspace tests/Clippy and the full GR-M0 milestone remain open.

## Report accounting continuation after `008110e` — scoped verification complete

The verified recovery/init/phase/exit batch is committed locally as `008110e`; no push or merge occurred. The next bounded slice is final-report evidence accounting. New `campaign_report_accounting.rs` reproduced four failures (`fix-report-red-1`): report bytes not charged, dispatch could consume termination capacity, initialization admitted no report headroom, and boundary/overflow acceptance was wrong. `campaign/ledger.rs` now reserves `plan.budgets.max_output_bytes` headroom at configuration and trial admission (including selection's future-verification allowance), then charges actual report bytes at Conclude with checked arithmetic. No trial reservation is refunded.

Upstream impact for `CampaignProjection::reduce` is CRITICAL: one direct caller, 11 reported flows across three modules; the runner guard is HIGH (three direct callers, four reported flows). Shared process capture is unchanged. Initial focused accounting/budget/safety tests passed in `fix-report-focused-green-1`, but review found a HIGH replay-compatibility regression, reproduced by `fix-report-compat-red-1`. That unversioned implementation is superseded, not accepted.

The corrected policy uses explicit persisted `configure_budgeted` for new `CampaignEvent::Configure`, while `LegacyConfigure` retains the old `configure` wire format and old accounting semantics. Old completed snapshots remain inspectable/exportable without relabeling them compliant; new status field `report_capacity_bytes` is zero for legacy accounting. The runner refuses Created legacy accounting before Begin; linked replication creates a separate new budgeted study. Existing init/replication atomic creation remains unchanged. Additional exact reservation, selection headroom, overflow, oversized-report atomicity, historical replay and actual CLI report-byte tests were added without changing existing tests. A frozen pre-fix CLI reproduced legacy dispatch admission at `fix-report-legacy-dispatch-red-1/receipt.json`.

Final wire-policy delta review passed (`deleg_bf095cea`); the intermediate `ConfigureBudgeted` naming/conversion helper was removed before final verification. `fix-report-versioned-green-1` exited zero but had source drift and is NOT acceptance. The authoritative consuming chain is `fix-report-{focused,packages,clippy,build,format}-final-v2` and `fix-report-frozen-final-v2/identity.json`; focused tests passed on unchanged source. Python `fix-report-python-final-v2` passed. `fix-report-gitnexus-{index,delta}-final-v2` passed after a foreground indexing timeout; staged analysis reports CRITICAL graph risk, 9 expected paths, 32 symbols and 33 flows. Credential-pattern scan found no findings.

Final source-bound reconciliation (`fix-report-verification-summary.json`) passed: **176 named Rust tests** in 37 result groups, with the same **178-file Rust/manifest snapshot** across focused/package tests, scoped strict Clippy, build and format. Python **35 tests** passed separately. Frozen executable SHA-256 is `202cffdc720167975c33f9497f3a091fea6c68e181fdd6688c768adf5e2c8f39`; pilot **50 checks** and lifecycle **42 checks** passed with unchanged binary/source identities. Staged source matches those checked bytes. The runtime guide documents the policy and the report's pre-publication versus status's final authoritative reservation total.

The report-accounting slice is committed as `94a8798`, after first-batch commit `008110e`. Its final staged changed-symbol check covered 10 expected paths, 34 symbols and 33 reported flows at CRITICAL graph risk; credential-pattern scan found no findings. All 178 tested Rust/manifest files were independently compared with the committed bytes. Neither commit was pushed or merged.

## Workspace verification after `94a8798` — resume checkpoint

`run_workspace_after_report_v2.py` completed normally. `fix-report-workspace-final-v2` passed **458 named Rust tests, zero failures and zero ignored**, reconciled with 62 result groups. This is the entire Rust workspace; the 176-test scoped suite is a subset, not an additional total. `fix-report-workspace-clippy-final-v2` passed `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`.

`fix-report-workspace-verification-summary.json` independently reconciles both completed receipts, their identical before/after source manifests against the same 178-file scoped test/build snapshot, current source bytes and the unchanged frozen executable/Python/JSON identities. The accepted executable remains `fix-report-frozen-final-v2/ghost-research.exe`, with the 50-check pilot and 42-check lifecycle receipts already recorded above. Python's separate fresh suite passed 35 tests. These results close the current workspace verification gate, not the unfinished lifecycle contracts or full GR-M0 acceptance.

The implementation worktree was clean after `94a8798`; this documentation-only checkpoint records the completed broader verification. No Research Cargo/compiler/executable process remained running at verification readback. During compilation free disk fell to about 327 MiB and later recovered to about 2100 MiB when builds finished; check live free space before further builds rather than treating either observation as permanent. No caches, original evidence or unrelated worktrees were deleted.

Next implementation slice: durable cancellation intent and atomic cleanup/report finalization while preserving legacy terminal `Cancel` immutability, plus an actual spawn/record-lock admission boundary for both ranker and evaluator. Persist cleanup observations before final cancellation; do not mistake retained files for settled effects. Remaining separate slices are frozen non-selection schedule binding and total on-disk materialization accounting. Cancellation/interrupt CLI acceptance must consume those fixes. Re-run affected checks on each new source and make progressive local commits; no push, merge, deployment, model inference or scientific discovery is authorized or claimed.

## Durable cancellation continuation from `8d50c8a` — scoped acceptance

Latest user explicitly requested continuing implementation. Baseline worktree was clean, had no Research build processes and about 3496 MiB free disk. The preceding 458-test workspace acceptance is historical for this changed source.

RED receipts in `.agent-work/gr-m0-completion/`: `fix-cancel-runtime-red-1` reproduced three missing-report/premature-terminal failures; `fix-cancel-contract-red-1` reproduced ten missing `cancel_requested` wire/lifecycle contracts; `fix-cancel-capacity-red-1` reproduced ordinary admission spending cancellation metadata capacity. These are intentional pre-fix failures, not final acceptance.

Current implementation adds nonterminal campaign cancellation intent; failed cleanup observations remain writable before a final report plus existing terminal `Cancel` are published together under the record lock. Control requests are idempotent, distinguish `cancelling` from `cancelled`, and leave legacy terminal cancellation immutable. A Created request can finalize without dispatch; an owned Created request remains pending until its controller can finalize. Normal result/cancel races rebuild from authoritative revisions rather than retrying a stale revision. Unlaunched reservations can be settled as never launched, while launched/unknown effects are not guessed clear.

Both ranker and evaluator acquire the short record lock before first-polling lazy capture, then release it after the synchronous spawn boundary. Cancellation polling watches durable intent. Deterministic CLI tests pause each stage before admission, let cancellation win, then require no stage birth record and exit 3. Shared `ghost-process` is unchanged. New publication admission reserves 8 KiB bounded suffix metadata and 3/4 final event slots; historical read/replay validation is not tightened. Existing legacy near-capacity cancellation tests remain unchanged.

Upstream impacts: Context updates/trials and store publication are CRITICAL (2/2/3 direct callers, 8/7/8 reported flows respectively); runner entry is HIGH (3 direct callers, 4 flows). These graph counts overlap and are not test totals. Final delta review `deleg_ef56dcf6` passed after the MED concurrent-Created-cancel finding from `deleg_e0ed84ea` was reproduced in `fix-cancel-concurrent-red-1` and corrected by rereading authoritative terminal status. `fix-cancel-monotonic-red-1` additionally reproduced duplicate/post-request interruption events spending the bounded cancellation suffix; requested histories now admit only cleanup observations and conclusion. The initial consuming run exposed Serde accepting extra fields on an internally tagged unit variant; the strict empty-struct wire variant passed all ten contract cases in the next invocation.

`fix-cancel-focused-green-2` was intentionally stopped by terminating only its live provenance-verified capacity-test descendant; its receipt is exit 101 with unchanged source, not acceptance. The oversized fixture replayed unrelated trial maps. Its replacement retains the complete 4096-event boundary with one pending attempt and pre-request interruption history, the refused ordinary update, full cleanup/conclusion/cancel suffix, exact final event count and successful reopen. No existing tests were changed.

The completed frozen-source chain `fix-cancel-{packages,clippy,build,format}-final-v1` passed on unchanged source. It ran **197 named Rust tests, zero failures/ignored, 45 result groups** across Research, Research CLI and shared process packages; separate `fix-cancel-python-final-v1` passed **35 Python tests**. Strict `fix-cancel-clippy-preflight-2` also passed. Frozen executable identity `fix-cancel-frozen-final-v1/identity.json` is SHA-256 `3295578b28cc7244c22b79505238994b1e4ea93cb9fa6a68cd34596832b0625b`; pilot **50 checks** and lifecycle **42 checks** passed against those exact bytes. This includes real active capture cancellation, persisted final reports, no-birth admission races before both process stages, concurrent Created cancellation and exit 3. Old legacy cancellation/recovery assertions remain unchanged and pass.

`fix-cancel-gitnexus-{index,delta}-final-v1` and refreshed staged delta `fix-cancel-gitnexus-delta-final-v2` passed. The initial analysis covered 20 paths, 75 symbols and 86 reported flows at CRITICAL graph risk; the refreshed scope includes the runtime guide as the 21st expected path. `reconcile_cancel_final_v1.py` completed successfully: all **189 Rust/manifest source files** agree across consuming receipts and current bytes, the entire staged 21-path continuation matches current bytes, binary/smoke identities reconcile, and the credential-pattern scan has zero candidates.

Protocol/store contracts and their component regressions are committed as **`cb6eed6`**. Runner integration, linearized dispatch, live CLI regressions and the scoped handoff are committed as **`c55dd0c`**. All 189 Rust/manifest files were read back from that commit and matched the tested source after Git text-line-ending normalization. No source changes were made after the verified freeze.

GR-M0 remains unfinished: interrupted-controller recovery/exit acceptance, frozen non-selection schedule binding and complete on-disk materialization accounting remain open. A running owner can finalize normal cancellation; abrupt owner death is not inferred reconciled or silently restarted. Neither local commit is push, merge, deployment, model inference or scientific improvement.

## Workspace verification after `c55dd0c` — current resume checkpoint

`run_workspace_after_cancel_v1.py` waited for successful frozen executable smokes, then completed `fix-cancel-workspace-final-v1` and `fix-cancel-workspace-clippy-final-v1`. The complete Rust workspace passed **479 named tests, zero failures and zero ignored, 70 result groups**. Strict workspace Clippy passed with `--all-targets --locked --offline -- -D warnings`. The 197-test scoped suite is a subset, not an additional total.

`reconcile_workspace_cancel_v1.py` / `fix-cancel-workspace-verification-final-v1.json` reconciled both completed before/after source inventories with the same 189-file scoped build/test snapshot, current files, committed files and unchanged frozen Python/JSON/executable identities. The accepted executable remains the frozen copy with SHA-256 `3295578b28cc7244c22b79505238994b1e4ea93cb9fa6a68cd34596832b0625b`. Python's 35 tests and the 50-check pilot / 42-check lifecycle receipts remain the verified separate checks above.

An additional real frozen-CLI `init → cancel → status → export` journey passed at `cancel-export-live-v1/receipt.json`: its exported `report.json` equals the authoritative cancellation report, is adoption-ineligible and starts zero experiment attempts. All four commands exited zero; no experiment run directory was created. This is a control/export test, not a model or scientific-improvement demonstration.

The worktree was clean after the runner commit and no Research Cargo/compiler/CLI process remained in the worktree at verification readback. About 2553 MiB was free; recheck rather than assuming that observation is permanent. No cache or original evidence was deleted. This documentation-only closeout does not change the tested code. Nothing was pushed or merged.

Next bounded slice: OS interruption handling and acceptance. Read-only discovery (`deleg_0e22a112`) found that CLI `main.rs:111–142` directly awaits execution; the `interrupted` exit-code mapping does not install a console-signal handler. Existing deliberate crash hooks do not establish live-child controller-death cleanup. No actual OS-interruption test was executed in this cancellation batch, and no orphan-cleanup failure is claimed from source inspection alone. Test only explicitly owned controller/child processes with a confirmed birth boundary; retain unknown effects rather than guessing PID kill authority or silently replaying work. Frozen phase scheduling and total materialization accounting remain separate open gates. **Full GR-M0 is not accepted.**

## Scheduled accounting and OS-interruption checkpoint after `c6b20bb`

The user requested saving the completed implementation locally, then researching remaining problems and launching the next fix/verification run. Resolve the resulting checkpoint commits with `git log`; no push, merge, deployment or scientific-improvement claim is authorized by this checkpoint.

Implemented: persisted `configure_scheduled` and frozen finalist/dataset/role/order admission; inspection-only historical scheduling; whole-store regular-file payload inventory and conservative metadata/trial-copy/report allowances; store ownership before initialization content publication; console interruption routed through durable cancellation without dropping active cleanup. Reproduction cancellation targets its new identity, not the parent. These are cooperative registered-workload contracts, not a filesystem-block quota or hostile-code sandbox.

Three additional real defects were reproduced and corrected during acceptance work:
- Managed exports used the wrong event JSON path and could materialize inside the accounted store. The guard now uses ledger-derived accounting status.
- Linked reproduction appended lineage fields after report publication. Runner/finalization now publish lineage before returning the authoritative report.
- A pre-first-execution-poll signal could save cancellation then return exit 2, or start reproduction after interruption. The wrapper now distinguishes unstarted from running execution, returns an existing study's saved cancellation report, and acknowledges interruption without creating a replication when interruption wins first. Running futures still drain cleanup even if cancellation persistence fails.

Evidence is retained under `.agent-work/gr-m0-completion/`:
- `finish-focused-final-v4`: **21 named tests passed**, zero failed/ignored, unchanged Rust/manifest source during that invocation. Covers schedule/paired identity/order, inventory/boundaries/busy ownership, export, ordinary replication-report identity and pre-admission interruption. This predates the final early-signal wrapper correction; it is not whole-workspace/current-snapshot acceptance.
- `finish-early-os-red-v1`: real isolated Ctrl+Break before first execution poll reproduced the early run/reproduction failures, with unchanged source. Its instrumented build passed.
- `finish-early-os-green-v1`: **3 named CLI tests passed**, zero failed/ignored, unchanged source; includes the two existing admission tests and the new test exercising both run and reproduction before first poll. Do not add this overlapping suite to the preceding count.
- `finish-active-signal-pre-v4`/`pre-v5`: active ranker/evaluator Ctrl+Break, active Ctrl+C and abrupt-owner-death proofs passed against an earlier frozen executable using an explicit interpreter fixture and live-owned child/descendant handles. The replication probe exposed the report mismatch; the combined old invocation remains failed, not accepted.
- `finish-source-review-v4.json`: NEEDS_REVISION for the early-signal defect, subsequently reproduced and corrected. Follow-up `finish-source-review-v5.json` passed with zero findings; all 24 reviewed source hashes were independently compared with current bytes and matched. This is source-only review, not an execution claim. The earlier generic delegate timed out and is not a pass.
- `finish-workspace-v2` was explicitly stopped after source changed. The v3/v4 consuming chains were superseded by later corrections; their incomplete Clippy logs contain no completed verdict. None establishes final workspace acceptance.

Remaining on the reviewed source: run strict workspace Clippy, build/format, Research and Factory Python suites, full Rust workspace tests and both old conformance harnesses; freeze the newly built executable and rerun active/early console and disk CLI acceptance on exact bytes. Reconcile complete raw logs, target manifests and source/binary hashes before declaring these engineering gates accepted. Unix and console-close/logoff/shutdown execution remain untested; abrupt death retains unknown-effect replay fences even when fixture process exits are independently confirmed. The latest runtime guide documents these limits. No currently proven additional production defect is assumed merely because broader verification is pending.

## Active Ctrl+C continuation after `a4a6eab`

The v7 chain passed focused tests, Clippy, build/format and frozen conformance journeys, then failed active Ctrl+C: the live-owned worker exited with Windows `STATUS_CONTROL_C_EXIT`, while the controller returned failed-baseline/exit 4 without a durable cancellation event. Twenty unchanged repeats returned cancellation but all twenty workers still died directly from the broadcast; those passes did not clear the lifecycle race.

The strengthened active harness queries the already-owned worker handle and rejects direct console-signal death. It reproduced RED against the exact v7 executable (`ctrlc-isolation-red-v8-attempt2`), without weakening existing checks or deadlines. The first `CREATE_NEW_PROCESS_GROUP` correction passed strengthened Ctrl+C checks, but a private-console Ctrl+Break broadcast still killed the worker directly. The committed broadcast case reproduced RED against the frozen v9 executable (`break-broadcast-red-v10`). The revised launch uses Windows `CREATE_NO_WINDOW`, keeping non-interactive workers off the controller's console while preserving captured pipes and Job Object cleanup. `campaign_interrupt_active.rs` now has real private-console tests for both broadcasts. The four separately reviewed schedule/reservation/export fixture corrections are retained.

Repository-correct upstream impact was LOW for the launch function, broker and integration helper. The earlier `ctrlc-isolation-review-v8.json` does not qualify the broader correction; `ctrlc-isolation-review-v10.json` passed for console-free launch and the strengthened harness. The new integration tests then exposed a setup error before signal delivery: an unstripped 5,029,223-byte interpreter fixture exceeded the unchanged production admission bound. Matching the outer fixture's `-C strip=symbols` produces 862,208 bytes; the helper now asserts the unchanged public bound before initialization. Both actual Rust tests passed after that test-only correction, and `fixture-bound-review-v11.json` independently passed its exact revised source. Parent hash checks bound both reviews to current bytes. The failed v10 focused run, narrower v9 correction, source-drifted v9 chain and interrupted/profile-mismatched builds remain retained, not accepted as final consuming runs. The default delegation route failed before review because its provider token was unavailable and is not a pass.

## Next-session handover — local checkpoint, acceptance still pending

User requested a local commit of completed work and handover. Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`; branch: `feat/ghost-research-m0`. The preservation checkpoint is NOT a full-acceptance or release claim. Read `git log -3 --oneline` for its exact commit IDs. No push, merge, deployment, model experiment or scientific-improvement claim is authorized.

### What is done, in plain English

- Earlier work hardened cancellation, scheduling, report identity and disk accounting; it is already in the branch history, including `a4a6eab` and `9c7a871`.
- The intermittent stop bug was a race: Windows could kill a worker before the controller saved cancellation, producing a failed-baseline report. Workers now run without sharing the controller console (`CREATE_NO_WINDOW`), so the controller records cancellation and owns worker cleanup. A process-group-only fix was insufficient for console-wide Ctrl+Break and was replaced.
- The active Windows harness now tests both broadcasts in its own private console, holds live worker/descendant handles, rejects direct signal death, and checks durable report/export equality, no later dispatch, cleanup and owner-death replay fences. The new Rust integration target exercises both broadcasts.
- Four old positive test fixtures were corrected for the existing scheduled reservation/export rules. Safety checks remain; report-equality and schedule assertions were added. Production rules were not loosened.
- A new test-helper build initially exceeded the existing file limit because its symbols were not stripped. The helper now uses `-C strip=symbols` and asserts the unchanged public size bound. No production limit or timing deadline was increased.
- Earlier approved lossless compression was limited to this worktree's generated target folder. No source or executable was deleted to make room. Raw earlier failures remain preserved.

### Current verified results

At handover capture `2026-10-17T00:54:50Z`, all 244 source-manifest entries still matched v11. `.agent-work/gr-m0-completion/session-handover-snapshot.json` contains the captured receipt and review checks.

The v11 receipts report exit 0 and unchanged source for formatting, workspace build, fixture build, executable freeze, active signal checks, repeated broadcasts, early signal checks, disk CLI checks, focused regressions and strict workspace Clippy (`-D warnings`). The focused run has 41 passing tests across 13 result groups, zero failed or ignored. Active checks cover six cases; repetitions cover ten Ctrl+C and ten console-wide Ctrl+Break attempts.

Independent source reviews passed without findings: four fixture corrections (`finish-fixture-review-v7.json`), console-isolation production/harness correction (`ctrlc-isolation-review-v10.json`), and the final integration-fixture correction (`fixture-bound-review-v11.json`). The v10 integration-test hash was superseded by the reviewed v11 test hash; use the combined manifests, not v10 alone, to qualify current files. These are source reviews, not substitutes for executing complete suites.

### Important: the apparent running queue is stale

The live process check at handover found NO owned v11 controller, reconciliation waiter, Cargo or Rust compiler. The old process handles were also unavailable. `finish-controller-v11.json` and `finish-workspace-final-v11.json` still say `running`, but `finish-workspace-final-v11.log` stops during compilation and contains no final test summaries. Treat this as an INTERRUPTED attempt, neither PASS nor product failure. The cause of process disappearance is unconfirmed. Do not wait on those old process IDs or overwrite their evidence.

### What remains, in order

1. Inspect current source hashes, processes, free disk/RAM and toolchain. Preserve the v11 logs/receipts. Do not edit product code merely because the full run was interrupted.
2. Rerun the complete Rust workspace suite to completion after the fixture corrections. A fresh generation with exclusive log/receipt names is required. Keep one Cargo queue and serial tests; no competing build against this target.
3. Run the complete Research Python suite and Factory Python suite. Prior Research execution had 35 passes, but fresh final execution remains pending. The earlier Factory run had two timing-bound failures under contention; do not change deadlines. Run it after build/link activity is quiet.
4. Finish the frozen executable's pilot and lifecycle journeys. Earlier generations had 50 and 42 passing checks respectively; those are retained evidence, not a completed v11 smoke stage. Use the frozen v11 executable only if its source/executable hashes still match; otherwise build and freeze a new generation.
5. Reconcile full raw logs against named test counts, Cargo target metadata, exact source sets, review hashes and the frozen executable hash. Only then claim the Windows engineering gates passed. Update this document with final results and make a separate acceptance-record commit.

### Continuation details

Evidence root: `.agent-work/gr-m0-completion/`. Read `final_verification_v11.py`, `run_check.py`, `reconcile_finish_v11.py` and `freeze_and_smoke_v11.py` before reusing their logic. These ignored local helpers are present on this machine but are not committed portable dependencies. The controller uses exclusive files and cannot simply be rerun under v11. The old `checkpoint_verified_v11.py` also expects full acceptance and the former staged set; DO NOT run it blindly after these preservation commits.

Use GNU Rust/MinGW and native `C:/` paths. The warm queue environment was:

```bash
export PATH="/c/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin:/c/msys64/mingw64/bin:$PATH"
export RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=C:/Users/pc/Documents/projects/ghost-research-m0/target
export CARGO_PROFILE_DEV_BUILD_OVERRIDE_DEBUG=0 CARGO_PROFILE_TEST_BUILD_OVERRIDE_DEBUG=0
cargo test --workspace --no-fail-fast --locked --offline -- --test-threads=1
python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
python -m unittest discover -s tests/python -p 'test_*.py' -v
```

Run long builds in owned background jobs with completion notifications, capture complete logs, and inspect existing profile settings first. Do not use `-s tests` for Factory Python: it can discover zero tests. Never loosen bounds, delete evidence, or start parallel builds to hurry acceptance.

The frozen executable is `.agent-work/gr-m0-completion/finish-frozen-final-v11/ghost-research.exe`, with `identity.json` beside it. Preserve all v6-v11 failure/diagnostic evidence. Generated untracked `.claude/`, `AGENTS.md` and `CLAUDE.md` are GitNexus artifacts left untouched, not lost work. This is Windows cooperative-workload qualification only; Unix, console-close/logoff/shutdown, hostile isolation and scientific improvement are not qualified.

## Windows engineering verification completed after `1ec6a28` — authoritative resume

Verified on 2026-10-17; source checkout `feat/ghost-research-m0` at `1ec6a2893bf3bef7bdd8eda469628382f7e7c524`. This continuation changed no product/test source. All four remaining verification tasks from the preceding handover are complete:

- Full `cargo test --workspace --no-fail-fast --locked --offline -- --test-threads=1`: **503 named tests passed, zero failed/ignored**, reconciled with 79 result groups and all **72 expected test executables** from Cargo metadata. No filtered or measured tests were substituted for passes.
- Complete Research Python suite: **35 tests**, four test modules; complete Factory Python suite: **92 tests**, 13 modules. Named identities, discovery manifests, final `OK` and exits reconcile. Factory used `-s tests/python`, not the zero-test-prone `-s tests`.
- The same frozen v11 executable passed fresh **50-check pilot** and **42-check lifecycle** journeys. Named checks, declared totals, source identities and executable digests reconcile. SHA-256 remains `99bcf2e3f45c09a639dc2bd20ec885145a23eaf26897156f0d4c42c740747860`.
- Final reconciliation matched all **244 source-manifest entries**, including **203 Rust/manifest entries**, to current and committed bytes (Git text line endings normalized for committed comparisons). The combined current production/fixture/console/helper review hashes also match. Retained, unchanged-source v11 workspace build, formatting, strict workspace Clippy, focused regressions, six active Windows cases, two early cases, 14 disk assertions and ten repetitions of each console broadcast remain qualified; those overlapping checks are not added to the full workspace count.

Authoritative local evidence: `.agent-work/gr-m0-completion/resume-verification-summary-v13.json`, `resume-cargo-metadata-v13.json`, `resume-controller-v13.json` (now `verified`), the five `resume-*-final-v13.{json,log}` pairs, and `resume-frozen-smokes-v13/{pilot,lifecycle}/receipt.json`. The original v11 frozen identity was not overwritten. The independent source reviews are retained reviews with freshly verified hashes, not new review executions. A new generic delegation attempt failed before review because its configured provider lacked a token; it is not counted as a PASS.

### Resource stop and recovery — retained, not test failures

The v12 workspace attempt was deliberately stopped during compilation as C: headroom became unsafe; its exit-15 receipt/log and `resume-resource-stop-v12.json` remain preserved. Its provenance-verified Cargo/compiler tree exited and all source hashes still matched. Unrelated Factory/reverse-engineering builds on the same volume were not stopped or modified.

Ordinary target compression was already set. A stronger lossless LZX probe preserved an exact generated-file SHA-256. Compression was limited to Research's generated target and ended after a successful batch at **160 files**, rather than completing the optional 848-file sweep. `resume-target-lzx-boundary-v13.json` verifies all **15,962 target file names/sizes/mtimes**, all 244 source hashes and the frozen executable; no full-target byte-hash claim is made. Net free space rose from **227,258,368 to 2,002,268,160 bytes** during this recovery; other volume writers prevent attributing the entire delta solely to compression. No file was deleted. The earlier compression-controller receipt remains incomplete/stale, not a live job or evidence that all 848 files were compressed. The v13 retry used one warm GNU/MinGW Cargo queue, serial tests and a continuous 256 MiB disk reserve; product deadlines, bounds and assertions were unchanged.

### Acceptance boundary and next work

The requested Windows cooperative-workload engineering verification gap is closed. This record is documentation-only; resolve its local acceptance-record commit with `git log -1 --oneline -- docs/GHOST-RESEARCH-HANDOFF.md`. Do not rerun exclusive v11/v12/v13 helpers or overwrite their evidence; any future source change requires a fresh generation and source-bound consuming checks. Our verification/compaction jobs finished; unrelated builds may still be active, so recheck resources before another run.

**Full GR-M0/scientific acceptance is not claimed.** Current intake is fixture conformance, not an unseen holdout or improved coding result. Unix and console-close/logoff/shutdown remain unexecuted; abrupt owner death retains unknown-effect replay fences; accounting is regular-file payload accounting, not a hard filesystem quota; active descendant proofs use the instrumented interpreter fixture. Local open-weight proposal qualification, hostile/generated-code isolation, Factory adoption and any push/merge/deployment remain separate work/authorization. No model experiment, scientific improvement, remote CI, push, merge or deployment occurred in this continuation.
