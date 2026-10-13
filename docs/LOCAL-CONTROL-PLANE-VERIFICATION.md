# Local control-plane verification

## Scope

The core trusted-local 0.0.1 development milestone is recorded in [Local 0.0.1 acceptance](LOCAL-001-ACCEPTANCE.md), including executed receipts, source provenance and remaining baseline/release limitations. This is not a published package version.

This development slice uses the existing Rust CLI/API/engine and canonical `JobStore` CAS. It is an operator-trusted local execution path, not a security sandbox or a finished unattended factory. The original checkout is separate from the integration worktree.

The changes cover exclusive server/store authority, input/authentication boundaries, job cancellation and shutdown, persistence-only recovery, supervised subprocess cleanup, and failure evidence. Acceptance requires actual commands and live server receipts; source or worker reports alone do not establish a pass.

## Build and check

From the integration repository on this Windows GNU host:

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_TARGET_DIR='C:/Users/pc/Documents/projects/ghost-factory/target'
export CARGO_BUILD_JOBS=1
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --bins --locked
python -m unittest discover -s tests/python -v
```

Do not launch overlapping Cargo builds against the shared target. `cargo fmt --all -- --check` also covers pre-existing formatting in untouched files; keep those baseline failures separate from this slice rather than reformatting unrelated code. The binary checks below use the newly built debug executables, not a release/distribution artifact.

## Real server/client exercise

Choose a new output directory each time; the harness refuses to overwrite one.

```bash
python scripts/verify_local_api.py \
  --server C:/Users/pc/Documents/projects/ghost-factory/target/debug/ghost-server.exe \
  --cli C:/Users/pc/Documents/projects/ghost-factory/target/debug/ghost-cli.exe \
  --output C:/Users/pc/AppData/Local/Temp/ghost-api-new-probe
```

The probe creates disposable Git fixtures and exercises real HTTP and subprocess behavior: successful candidate verification, evidence references, malformed-input rejection without persistence, authentication rejection, cancellation, duplicate-owner refusal, and interruption/restart recovery. Its Python worker is a deterministic fixture, **not** evidence of successful model-backed coding. Read `report.json` and reconcile its checks before claiming acceptance.

## Material design decisions

- **Canonical CAS:** claims, cancellation and finalization compare the whole stored snapshot. A committed cancellation or other terminal winner is preserved. Retry only persistence of an already completed outcome, never the worker because storage failed.
- **Owned lifecycle:** serialize claim/register/spawn with stopping. Retain and join execution handles. Graceful shutdown uses durable cancellation; overdue cleanup is aborted/joined and reported with incomplete evidence rather than a fabricated completed capture.
- **Recovery boundary:** completed snapshots remain locally owned while persistence is unavailable. On permanent storage failure, warnings identify pending recovery; repair storage and restart. Startup marks orphaned active records as interrupted without replaying effects. This is not proof of power-loss durability or distributed leases.
- **Evidence provenance:** terminal-error binary patches use a separate Git index. Quarantine/publication errors remain alongside the original execution error. Exceptional API results advertise a patch only when terminal capture metadata says `captured`; incomplete/failed capture is explicit. Old or unadvertised files remain available for inspection.
- **Process supervision:** engine and runtime share process ownership. Windows Job Objects close ordinary descendants on guard drop; Unix uses process groups. Attachment races, detached descendants and hard isolation remain limitations. Output buffering is not a hard memory quota.

## Real model acceptance

`examples/workers/opencode_worker.py` speaks the existing custom worker protocol. It validates the workspace, forwards `--dir` and process-local directory hints, disables snapshots for the invocation, and rejects Windows `.cmd`/`.bat` launchers. Use its existing `--program` option with the native executable:

```bash
# Additional arguments in a ghost-cli run invocation:
--worker-arg=--program \
--worker-arg=C:/Users/pc/AppData/Roaming/npm/node_modules/opencode-ai/bin/opencode.exe
```

The installed native binary returned version `1.18.34`. This avoids passing arbitrary prompt text through a batch command processor; it does not grant extra permissions or enforce a sandbox.

`scripts/verify_model_run.py` creates a disposable slug-function coding task with public tests and a separate held-out checker. Select the executable explicitly; the harness forwards it to the worker rather than using a Windows batch launcher:

```bash
python scripts/verify_model_run.py \
  --cli C:/Users/pc/Documents/projects/ghost-factory/target/debug/ghost-cli.exe \
  --program C:/Users/pc/AppData/Roaming/npm/node_modules/opencode-ai/bin/opencode.exe \
  --model opencode/longcat-2.5-preview-free \
  --output C:/Users/pc/AppData/Local/Temp/ghost-model-new-probe
```

Choose a new output directory. The report requires public-verifier and held-out success, all 22 expected case identities and values with integer counts, final specification/verifier content equality, an unchanged primary repository, a clean committed candidate changing only `slug.py`, a terminal passing run record, and retained nonempty patch/evidence files. The held-out checker is not supplied in the worker prompt; this is not adversarial confidentiality or isolation from a host-trusted worker.

Checker results assume cooperative candidate execution. Importing `slug.py` executes candidate code in the checker process, so hostile imports can bypass or impersonate checker execution. `verification_inputs_unchanged` establishes final file-content equality only, not an authenticated execution history. Suite/schema reconciliation catches incomplete or inconsistent receipts; it is not proof against deliberate forgery by host-trusted code. Candidate-resistant evaluation needs a separate security boundary and is not claimed by this local MVP.

Earlier live probes failed (timeout/no candidate, then missing candidate despite worker exit zero). An out-of-scope generated `slug.py` was preserved in the second probe's artifact directory, not accepted or left in the integration repository. Three subsequent fresh native-executable LongCat runs passed public verification and all 22 independent held-out cases. The first predates the strengthened receipt fields and was separately inspected; the second and third satisfy the final predicate. Run 3 binds the final unchanged source/binary snapshot, and the missing-worker negative probe returns non-success with retained failure evidence. Receipts are under `C:/Users/pc/AppData/Local/Temp/ghost-001-model-native-{1,2,3}` and `ghost-001-worker-negative`. Full Rust/lint/build, Python, frozen TypeScript install/build and all 28 API checks passed; full-repository baseline formatting and remote/release gates remain open, as recorded in the milestone document.

This probe uses hosted model inference through OpenCode, not offline/local inference. It does not change the deployed model roster or global OpenCode/provider configuration. Provider availability is a runtime prerequisite: listing a model or a zero worker exit alone does not establish success.

Strong credential/filesystem/network isolation, reliable 24/7 operation, production deployment, release portability, remote CI and publication remain outside this verified-local scope. Nothing here authorizes implementation commits, pushes or deployment.
