# Trusted local runs

For the expanded integration worktree's scheduler, process ownership, failure recovery, verification commands and real model acceptance, see [Local control-plane verification](LOCAL-CONTROL-PLANE-VERIFICATION.md) and [the local 0.0.1 development milestone](LOCAL-001-ACCEPTANCE.md). The baseline CLI slice below does not by itself establish completion of those later gates.

## Principal workflow and scope

An operator supplies a checkable Markdown spec, a Git repository, a trusted custom-protocol worker executable, and an actual verification command. `ghost-cli run` validates intake, creates a separate worktree from the repository's **committed HEAD**, invokes the configured worker, captures the candidate diff itself, executes verification, and retains the result and evidence locally.

This is the first local execution slice, not the full autonomous factory. The existing runtime adapter, spec intake, slice runner, verifier and run-log formats are reused; no new framework or dependency is needed.

Material assumptions:

- Workers, verification commands, Git hooks, and the target repository are operator-trusted code. Worktrees are **not a sandbox**: workers inherit the host environment and can reach files, credentials, network and shared Git metadata. The permission JSON is guidance, not enforced isolation. Never run an untrusted agent/repository with this path.
- Existing uncommitted files remain untouched and are **not** copied into the candidate. Commit the intended input in the target repository yourself before running.
- A successful candidate gets a local commit on a new `ghost/<job-id>` branch, not a commit on the operator's checked-out branch. This application action does not authorize an agent to commit its own development changes.
- The operator owns verification coverage. A passing command proves only what it checks, not independent acceptance of every prose criterion or autonomous coding ability.
- Native Claude/Codex/OpenCode/Pi adapters are not silently substituted. This slice requires an explicitly configured `custom:<name>` worker.

## Build and run

Requirements: Rust/Cargo, Git, bash (Git Bash on Windows), and the executable for your worker. Python is required for the integration-test fixtures, not for Rust worker execution itself.

On this Windows GNU-toolchain host, add MinGW tools to PATH for `dlltool`:

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_BUILD_JOBS=1
cargo build -p ghost-cli --locked
```

Intake and read-only planning:

```bash
cargo run -p ghost-cli -- check --spec path/to/spec.md
cargo run -p ghost-cli -- run --spec path/to/spec.md --repo path/to/repo --dry-run
```

Execute a **real** configured worker (replace the executable/arguments with yours; scripts must use absolute paths because the worker's current directory is the candidate worktree):

```bash
cargo run -p ghost-cli -- run \
  --spec path/to/spec.md --repo path/to/repo \
  --runtime custom:my-worker \
  --worker-program python \
  --worker-arg 'C:/absolute/path/to/my_worker.py' \
  --allow-trusted-local \
  --test-cmd 'python -m unittest discover -s tests -v'
```

`--worker-arg` is repeatable and passes one literal argument each time (no shell interpolation). For arguments beginning with a dash, use `--worker-arg=--your-flag`. The verification command is deliberately executed by bash as trusted operator code.

Worker protocol: read one JSON object from stdin containing `prompt`, `workspace` and `permissions`; modify files in `workspace`; write NDJSON events to stdout; terminate with a real process exit code. A `{"type":"final","message":"..."}` event is informational, never proof of success. See `WORKER-RUNTIME-PROTOCOL.md` for existing details.

## Evidence and results

After execution, the CLI prints the verdict and run-log path. Files alongside `<repo>/.ghost/runs/<job-id>.jsonl` contain Markdown evidence and, once diff capture succeeds, the factory-captured patch. A spawn, timeout or staging error before capture can leave no `.patch`; inspect the retained worktree instead. A saved patch describes the last successful capture, not necessarily later commit-hook changes on a failed run. Successful and failed candidate worktrees remain for inspection. The run log's `worktree_created` event gives the exact directory. Success does not push a branch or create a PR, even with `origin` configured.

```bash
cargo run -p ghost-cli -- status --repo path/to/repo
cargo run -p ghost-cli -- show JOB_ID --repo path/to/repo
```

A failed worker, empty diff or failing verification cannot produce a passing run. Repair attempts are bounded (three completed attempts by default). Runtime/OS/Git errors stop execution and are recorded as failures when a run log exists. Rejected configuration creates no run state. Failed execution returns a nonzero CLI exit.

Inspect and intentionally clean up **your generated candidate** when no longer needed:

```bash
git -C path/to/repo worktree list
git -C path/to/repo worktree remove /exact/retained/worktree/path
```

Git refuses to discard dirty failed work without `--force`; do not force removal unless you have preserved what you need. Branches remain until you choose to remove or integrate them.

## Observable acceptance checks

```bash
python -m unittest discover -s tests/python -v
cargo test -p ghost-cli --test run_truth --locked -- --test-threads=1
cargo test -p ghost-engine --test slice_truth --locked -- --test-threads=1
cargo test --workspace --locked -- --test-threads=1
```

The fixtures use real subprocesses, Git worktrees, a bare origin, local commits and bash verification commands. They establish integration behavior, **not** a live model demonstration. Acceptance includes read-only dry run, rejection before state, custom worker invocation, real pass/failure, bounded repair, worker exit-code enforcement, failed-commit rejection, inspectable candidate/evidence, unchanged primary checkout and no remote publication.

The legacy Python builder has no implemented backend and must return failure with no artifacts. Both `python -m python.main --mode BUILD` and `python python/main.py --mode BUILD` therefore exit nonzero; use the Rust custom-worker path for real execution.

## Later gates, not delivered by this slice

Strong filesystem/credential/network isolation; descendant process-tree cancellation; independent held-out evaluators; durable restart/lease reconciliation; parallel-job scheduling; vendor/model-specific live demonstrations; authenticated remote control; and separately approved publication.
