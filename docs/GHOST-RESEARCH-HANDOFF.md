# Ghost Research — next-session handoff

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
