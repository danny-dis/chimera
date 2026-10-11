# Completed work and unfinished work — 2026-10-11

## Commit scope

This checkpoint publishes the trusted-local CLI workflow, truthful Python failure behavior, and the standalone Rust Engine's explicit executor contract. It does **not** publish the entire dirty working tree or declare the full factory finished.

Completed behavior:

- `ghost-cli run` uses the existing engine and configured custom-protocol worker, not a simulated/no-op execution path.
- Intake and required configuration are checked before creating run state. Execution requires explicit acknowledgement that workers and verification commands have host access.
- Candidates start at committed HEAD in a separate Git worktree. The operator's uncommitted input is not copied into it.
- Worker exit codes, factory-owned staging, real verification and a bounded repair budget determine the verdict. A final worker message is not proof of success.
- Exact Git tree identity is checked before/after verification and against the local candidate commit. Failed staging, failed commits and hook-produced dirty changes cannot report Pass.
- Candidate worktrees, captured patches, evidence and terminal events remain inspectable. The runner never pushes or opens a PR.
- Custom workers have a wall-clock deadline and direct-child kill-on-drop cleanup. This is not process-tree isolation.
- The Python BUILD backend is still unimplemented; its public API and direct-file/module entry points now report failure without fabricated artifacts or success.
- The standalone Rust Engine requires an explicit TaskExecutor, runs tasks through it and fails without one or on executor errors. This port is not a server scheduler.
- Usage and acceptance commands are in [TRUSTED-LOCAL-RUN.md](TRUSTED-LOCAL-RUN.md). Generated Python bytecode is ignored, not deleted or committed.

## Verification evidence

The checkpoint was verified from an exported **Git index tree**, without the excluded API/store/client changes. This prevents uncommitted dependencies from making an incomplete commit appear to work.

- Exact-tree Python truthfulness suite: **6 passed**, exit 0 (17.437 seconds). The same six tests also passed in the development checkout.
- TypeScript `@ghost-factory/core`: existing TypeScript compiler build passed, exit 0. TypeScript source was not changed by this checkpoint.
- Exact-tree `cargo test --workspace --locked -- --test-threads=1`: **129 passed, 0 failed, 0 ignored**, exit 0. Breakdown: CLI unit 9; CLI integration 6; core unit 48; engine unit 31; engine integration 10; runtime unit 25. API/server and documentation targets have no tests in the published baseline; their compilation is not proof that the unfinished control plane works.
- The CLI integration suite exercised actual subprocess success/failure, a nonzero worker, and a worker deadline. The engine suite included staging/commit failures, binary verifier/hook mutations, retained failed-verification patches and no publication. The runtime suite included direct-child drop cleanup.
- The freshly compiled `ghost-cli run --help` exits 0 and exposes the documented worker, trust, deadline and verification flags.
- Two bounded independent source reviews passed with no concrete blocking security/logic defects in the current Rust trusted-local/standalone Engine and Python changes. Reviewers did not run the tests. The earlier broad review attempt timed out and is not counted as approval.
- Added-line secret, shell-injection, eval/exec, pickle and SQL-formatting scans found no matches in the tracked diff. These are limited pattern scans, not a comprehensive security audit.
- The new CLI/engine integration-test files and CLI bridge pass targeted rustfmt checks. Whole-workspace formatting fails on existing and mixed-source formatting debt; no blanket formatting of unrelated user WIP was performed.
- GitNexus `detect-changes --scope staged --repo ghost-factory` was attempted and returned repository-not-indexed; a final CLI retry timed out after 40 seconds. No call-graph verification is claimed. Explicit staged-file inspection and independent source review are the fallback.

Final post-fix checks repeated all **129 Rust tests successfully**, exit 0. Ordinary workspace/all-target Clippy completed successfully, exit 0, with **nine distinct inherited warnings** (some emitted again for test targets): `ptr_arg` in core ports; `redundant_closure` in specification parsing, custom/no-op workers and the run command; `let_unit_value` in the supervisor; and `print_literal` in the status command. Strict Clippy (`-D warnings`) still exits **101**, stopping at the inherited core `ptr_arg` warning. Whole-workspace formatting is also not green. These are recorded failed quality gates, not silently waived successes.

The newly introduced `run_candidate` argument-count warning was removed by reusing the evidence title instead of passing its identical duplicate. An additional bounded independent review approved exactly those three edits with no blocking defect. The final Rust rerun tested that corrected source; Python and TypeScript source remained unchanged from their passing runs.

The published checkpoint contains no GitHub Actions workflow: the earlier CI file remains excluded local WIP. No passing hosted CI run is claimed.

## Unfinished work preserved locally and excluded from this checkpoint

The following earlier WIP is retained in the primary checkout, not discarded, stashed or presented as finished:

- **Durable job store:** `crates/ghost-core/src/{ports,lib}.rs`, `crates/ghost-runtime/src/{store,lib}.rs`, runtime manifest. File-backed CRUD is implemented locally, but same-job writes use one shared temporary filename without locking/CAS. Concurrent create/update/cancel and restart reconciliation need tests and hardening; atomic rename alone is not sufficient durable coordination.
- **HTTP job lifecycle and server wiring:** `crates/ghost-api/{Cargo.toml,src/handlers/jobs.rs,src/handlers/mod.rs,src/router.rs,src/state.rs}`, `crates/ghost-server/src/main.rs`. Local create/get/list/cancel changes use the store, but submitted jobs remain Pending: no scheduler drives them through the trusted-local execution pipeline. Cancellation records do not terminate an executing slice. Live server/client restart and failure-path verification is outstanding. The published server remains the earlier scaffold; the CLI run path is the functioning execution interface.
- **HTTP CLI client:** `crates/ghost-cli/src/client.rs` and most `src/main.rs` changes, plus the root clap `env` feature. These depend on the unfinished control plane; only the completed local-run help text is included from the mixed-ownership main file. Real end-to-end server CLI verification, request deadlines and response validation remain to be established.
- **Manifest/lockfile changes:** root `Cargo.toml`/`Cargo.lock`, API/runtime manifest changes belong to those excluded features. They are not required by the completed local slice and are not silently bundled.
- **Earlier CI workflow:** `.github/workflows/ci.yml` is local WIP. Formatting and strict clippy currently have `continue-on-error`, and Python truth tests/TypeScript checks are not integrated. It needs a verified runner setup and honest required gates before being called a completed CI pipeline.
- **Local research/execution notes:** `.hermes/plans/2026-10-11_122042-ghost-factory-research-and-marathon-build.md` and `.hermes/execution/trusted-local-acceptance.md` remain local planning artifacts. Their planned phases are not declarations of completed implementation.

## Remaining verification and engineering gaps

- Full workspace formatting/lint debt; distinguish existing baseline failures from regressions rather than treating test success as all quality gates green.
- Legacy Python operational modes other than BUILD and Dark Factory delegation are still placeholders returning failure. BaseFactory event-bus/Lattice initialization and toolchain/scaffold/generation/test/package helpers remain stubs, not live integrations.
- Python specification-normalization/telemetry exception coverage, BuildReport type assertions and BuildContext serialization round trips.
- Capture of partial work after timeout/spawn/staging errors and recapture after failed commit hooks. The retained worktree is available, but errors before capture may have no saved patch, and hook changes can make the last captured patch differ from the final failed worktree. Do not treat that patch as a complete terminal snapshot.
- Additional custom-worker tests for large stdin with early stdout/stderr, event-log I/O errors, Ctrl-C cancellation and file-mode mutations. Existing tests cover binary verifier mutations, nonzero workers, failing verification and commit-hook changes.
- A live model/CLI worker coding demonstration and reproducible provider configuration. Fixture subprocesses prove integration, not model capability.
- Verification performance measurement and representative throughput/resource tests. No measured speedup or production benchmark is claimed.

## Factory capabilities not delivered by this slice

These remain future gates, not hidden acceptance criteria that passed:

1. Enforced filesystem, credential, network and resource isolation; trusted worktrees are not sandboxes.
2. Verifier/Git process supervision: verification already has a hard-coded **600-second** timeout, but the shell helper does not enable kill-on-drop; dropping its output future is not a demonstrated process cleanup path. Configurable verifier/Git deadlines, direct-child cleanup and descendant process-tree cancellation remain unfinished. Only custom-worker direct-child cleanup has been demonstrated by this slice.
3. Independent held-out evaluators, per-criterion acceptance evidence, protected verification inputs and separate test/worker trust domains.
4. Durable run recovery, checkpoints, leases, state-transition reconciliation, scheduler fairness and bounded parallel jobs.
5. Native provider/runtime adapters and live DMR-X routing; custom-protocol execution is the supported path in this checkpoint.
6. Authenticated remote control and integration of API job records with the real execution pipeline.
7. Separately authorized publication, protected-branch policy, rollback and release/deployment gates.
8. Repository intelligence, specification/workflow compilation, review fabric, skill/capability registry, governance and research loops beyond the existing local slice.

The wider implementation backlog and phase acceptance gates remain in [ROADMAP.md](ROADMAP.md). This checkpoint does not mark those phases complete.
