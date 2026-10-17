# Ghost Factory handoff — 2026-10-17

## Current: explicit bounded repair verified — local commit handoff

Resume directory: `C:/Users/pc/Documents/projects/ghost-factory`, branch `main`.
Accepted implementation parent: `58859c12d12c1606b059ef48caf6563c7b3f9ad7`.
The user subsequently authorized committing all completed Factory work and preparing
this handoff. The commit containing this section saves the corrected runtime,
regressions, plan and usage docs; resolve its ID with `git log -1 --oneline` and
inspect its paths before continuing. No push, Research/REE integration, model
provisioning or deployment is authorized by this closeout. Both unrelated files
retain their recorded hashes and remain outside the commit:
`tasks/todo.md` and
`.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md`.

### Whole-Factory connection, in simple English

Factory now has a usable, bounded software-building path, not a fully autonomous
idea-to-deployment service:

1. A person supplies an approved task plan, task specifications, trusted checks,
   file assignments, a clean input Git repository and an explicitly configured worker.
2. Factory validates and saves those inputs. It starts only tasks whose prerequisites
   have accepted results. It can run one builder, or two independent builders in
   separate worktrees when the operator explicitly selects two workers.
3. A builder edits its candidate. Factory checks ownership, individual requirements
   and regression tests. An explicit repair policy permits zero, one or two repair
   attempts after the initial build, using the same worker and failure feedback.
4. Parallel candidates are combined serially; each combined tree must pass the new
   task's checks and all previously accepted tasks' checks. Passing a task alone does
   not certify the combined app. Conflicts stop rather than being repaired blindly.
5. Whole-app checks qualify the retained final artifact. Saved state records its
   repository/commit and evidence. Safe checkpoints resume without rebuilding already
   accepted work. Uncertain effects stop for inspection, not automatic replay.
6. The operator receives an inspectable local artifact. Factory does not automatically
   merge it into the input branch, push it or deploy it.

For example: build task storage first, then independently build an API and UI against
that interface, combine them, test the complete task tracker, and retain the app plus
its history. The demonstrated repaired app also preserved SQLite data across restart.
Research and REE remain separately owned projects; this checkpoint neither integrates
them nor establishes an autonomous Research-to-Factory feedback loop.

### Can this be used now?

Yes, for approved **trusted-local workflows** with a configured compatible worker.
Add the top-level plan field `"repair": {"max_repairs": 1}` to allow one repair
after the first attempt (0 and 2 are also supported). Omitting the field keeps legacy
behavior. The policy is frozen: do not change it to resume an existing workflow.

Use the tested executable below, or build `ghost-cli`. Full CLI syntax, plan schema,
worker approval and abort requirements are in `docs/WORKFLOW-EXECUTION.md`.
`ghost workflow run` starts or resumes the same plan/state; `--max-workers 2` opts
into two builders, and `--step` stops at a safe partial checkpoint. Check
`ghost workflow status --state-dir <absolute-state-directory>` and the durable
`accepted` field: a partial step is not a finished app. There is no separate repair
service to start. Worker/model readiness is separate from workflow readiness.

### Next-session entry and remaining milestones

Read this current section first, then `.hermes/plans/factory-bounded-repair.md` and
`docs/WORKFLOW-EXECUTION.md`. Check live Git status and the commit containing this
section. Final source review and consuming verification are complete; delayed RED
reviews and historical running-queue notes below do not reopen resolved blockers.
Local evidence lives under `.agent-work/` and is intentionally not committed; keep
it on this machine. `commit-readback-v1.json` in the evidence root is the intended
post-commit scope/source/preservation readback, separate from runtime acceptance.

No acceptance gate remains open for this explicit-repair slice. Future work is:

- Real open-weight local-model application qualification on suitable hardware,
  including parallel generation and repair; do not infer this from fixture workers.
- Automatic plan/spec/check generation with its own approval/quality boundary.
- Conflict repair, final-app failure repair and uncertain-effect reconciliation;
  these currently stop and require inspection rather than autonomous retry.
- Resource-aware admission, stronger isolation, packaging/CI and deployment as
  separately scoped milestones. This trusted-local runner is not a hostile-code sandbox.

Do not provision models, modify Research/REE or start a new milestone merely because
old handoff sections contain TODOs. Confirm the next task with the user's next request.

### What now works

An approved plan can opt into zero, one or two repairs. Ordinary completed check
failures on a stable, in-scope candidate can request another worker attempt.
Criterion guard uncertainty instead stops before global checks or another worker,
retains the failure evidence and leaves the workflow Unknown for inspection. The
same boundary is consumed during parallel integration. Captured abnormal checker-
shell termination also stops; explicit ordinary exit 143 remains repairable.

Strict repair also detects an unchanged repair against the preceding exact worker
tree, and validates required failed-attempt history before scheduling another
worker. Original ownership, policy freezing, per-attempt archives, exact budgets,
worker-error/no-replay behavior and serial/parallel resume checks remain covered.
The stricter behavior is opt-in; public legacy entrypoints/report shapes remain
compatible. This is trusted-local execution, not hostile-code isolation or universal
interruption detection (see WORKFLOW-EXECUTION.md for observable-status limits).

### Completed acceptance — current frozen source

Evidence root: `.agent-work/bounded-repair-resume/`.

- `final-v1.json`: all nine verification stages completed PASS, with unchanged
  inventoried source. Format, strict engine/CLI preflight, fresh CLI build, CLI
  compatibility tests, both app journeys, Python, full Rust workspace and strict
  workspace/all-target Clippy all completed.
- `readback-final-v1.json`: independent final PASS. Verified 161 source/input paths,
  stage log identities, review hashes, frozen executable, app input/repair evidence,
  accepted app commits, saved SQLite data and preserved unrelated files.
- Rust workspace: **394 named tests**, 39 result groups, zero failed/ignored.
  This INCLUDES the **19 focused repair tests**; do not add that subset again.
  Focused receipt: `.agent-work/factory-recovery/repair-final-focused-v1.json`.
- Python: **132 tests**, zero failures/skips.
- Explicit-policy serial app: **14 unique checks**. The actual wrong POST status
  (200 instead of 201) was rejected, one repair passed, and real API/browser/reload/
  process-restart checks passed. Safe checkpoint and accepted resume did not replay
  accepted workers. `app-readback-v1.json` rechecked the accepted commit and 24
  attempt-evidence identities. `saved-data-readback-v1.json` independently read the
  completed browser task from the physical SQLite database in read-only mode.
- Separate parallel app: **28 unique checks**, including measured worker overlap,
  isolated workspaces, combined-tree checking and resume without replay. Its checks
  overlap the serial journey; do not claim 42 unique product requirements.
- Bounded source review: `review-final-v1.md` PASS, recorded by
  `review-accepted-v1.json` after parent readback of the reviewed Rust hashes.
  This static review is separate from the runtime gates above. Aggregate call-graph
  warnings remain HIGH/CRITICAL with incomplete new-symbol coverage, as recorded
  in the diagnostic history; they are not observed product failures or cleared risk.

The supervisor `proc_8c63efd4b36a` exited zero. `queue-admission-v1.json` says
`completed-and-reconciled`. No verification gate for this bounded implementation
is still running or pending. Do not restart the old queue or reuse its labels.
Any subsequent runtime/test change needs fresh, source-bound consuming evidence.

### Runnable artifacts and open work

Frozen tested CLI: `.agent-work/bounded-repair-resume/final-v1-frozen/ghost-cli.exe`.
`--version` returned `ghost 0.1.0`; help also passed. Exact SHA-256 and commands are
in `cli-probe-v1.json` and the final readback.
Repaired app: `.agent-work/bounded-repair-resume/final-v1-app/reconstructed`,
disposable app commit `0ac1c503f67ed7b163203926fc23ba03891bdc41` (not Factory main).
Run instructions: `.agent-work/bounded-repair-resume/ARTIFACT.md`.

Both app proofs use explicitly labelled scripted fixture workers, not model
inference. Real open-weight local-model qualification remains deferred for better
hardware. Automatic planning, conflict/uncertain-effect reconciliation, resource-
aware admission and deployment remain separate milestones, not unfinished gates
for this repair slice. Plan: `.hermes/plans/factory-bounded-repair.md`.

## Historical continuation investigation — superseded by completed readback above

Resume directory and Factory-only ownership remain unchanged. No push, Research/REE,
model provisioning, profile changes or deployment. Current continuation is uncommitted.
Unrelated `tasks/todo.md` and the Research plan are preserved.

Fresh reproduced RED: `.agent-work/factory-recovery/repair-guard-resume-red-v1.json`
and `.log`: the exact criterion guard regression failed with the expected message,
zero passed/one failed, unchanged source, exit 101. This supersedes neither the older
accepted baseline nor later GREEN receipts.

The typed Completed/GuardFailed correction passed all 13 original repair tests in
`repair-guard-resume-green-v1.json`: unchanged source, exit zero, log hash checked.
That narrow source snapshot is now historical because review found adjacent gaps.
`repair-noop-red-v1.json` reproduced an unchanged repair dispatching a third worker.
The correction compares exact consecutive worker trees; the exhaustion fixture now
produces distinct failing edits so its full three-call budget assertion stays useful.
`repair-noop-green-v1` was deliberately terminated through its owned process handle
before finishing because more reviewed corrections were needed. Preserve its partial
receipt/log as interrupted/superseded, not pass or product failure.

Full source review: `.agent-work/bounded-repair-resume/review-v1.md`, NEEDS_REVISION.
Additional focused regressions reproduced integration running regression after an
index-lock guard failure and missing prior attempt evidence permitting three workers
(`repair-eligibility-red-v1.log`). That diagnostic run's full source inventory drifted
only as the next independent checker tests were added/registered; it is not a frozen
acceptance receipt. `repair-checker-red-v1` tests signalled criterion/regression shells
and an ordinary exit-143 control; read its actual terminal outcome before claiming it.
Do not freeze/accept before all findings receive consuming checks.

Impact analysis: integration has one indexed direct caller/two affected processes,
HIGH risk; shared test runner has five direct callers/four affected processes, HIGH
risk. New repair helpers are unindexed (UNKNOWN coverage). The aggregate
`change-analysis.log` completed with CRITICAL reach across 22 indexed flows; its
stale line mapping also attributes unchanged neighbors, so do not equate its symbol
list with the exact source diff. Retain compatibility seams and execute the broader
consumer suites; call-graph risk is not an observed product failure.

Queued final supervisor: `python -B .agent-work/bounded-repair-resume/admit.py`.
Owned background handle: `proc_8c63efd4b36a`. It checks the final review's exact Rust
source hashes and waits for the focused terminal PASS, then executes
`.agent-work/bounded-repair-resume/verify.py final-v1 repair-final-focused-v1.json`
followed by `.agent-work/bounded-repair-resume/reconcile.py final-v1`.
Admission receipt: `.agent-work/bounded-repair-resume/queue-admission-v1.json`;
queue receipt: `final-v1.json`; final readback: `readback-final-v1.json` in that root.
It gates on a source-matching focused PASS, runs format/strict scoped lint/build/CLI,
freezes a fresh executable, runs the explicit-policy serial repair app journey and
the existing parallel app journey, then Python/workspace/strict workspace lint.
Its receipt lives beside the script; per-Cargo receipts live under factory-recovery.
Final source/binary/log/test-count/app readback is still required after queue success.
Do not treat script creation, running stages or historical baseline counts as acceptance.

Current corrected-source consuming target: `repair-final-focused-v1.json` and `.log`
under factory-recovery completed PASS: **19 passed, zero failed/ignored**, unchanged
source, exit zero. The log identity was verified. Runtime source remains frozen.
The queue-admission receipt is now admitted; the final consuming queue has started.
Format, strict engine/CLI all-target preflight and the fresh CLI build completed PASS
on unchanged source. Frozen executable: `.agent-work/bounded-repair-resume/final-v1-frozen/ghost-cli.exe`.
CLI compatibility tests completed PASS. The explicit-policy serial app journey also
completed PASS: 14 unique checks, rejected seeded API defect then one accepted
repair, real HTTP/browser/reload/process-restart checks, safe checkpoint resume and
accepted resume without worker replay. Receipt: `final-v1-app/receipt.json` beside
queue; artifact: `final-v1-app/reconstructed`. This is deterministic fixture
orchestration, not inference. The independent parallel app completed 28 unique
passing checks, with measured overlapping worker lifetimes and separate workspaces.
The Python suite completed 132 tests with OK and no skips; its log hash was checked.
The full Rust workspace is running; strict workspace Clippy and final readback
remain queued. Do not infer their eventual result from these completed stages.
Scope audit: `scope-audit-latest.json` confirms 13 scoped paths, both unrelated-file
hashes retained, empty staging and no added-line credential-pattern hits.
The final static review is `.agent-work/bounded-repair-resume/review-final-v1.md`;
its final verdict is PASS for the bounded source review, not runtime acceptance.
The admission script rechecks its Rust hashes and publishes review-accepted-v1.json.
The separate process-status
investigation timed out; it is not a completed review or test pass.

Implemented follow-up corrections include an opt-in completion-aware criterion
entrypoint, legacy-compatible public `assess` and `run_tests`, shared exact-tree
no-change detection, failed-history validation before scheduling repair, and typed
guard/abnormal-checker stops in both slice and integration consumers. Output tails
and failed assessment reports are retained on abnormal completed capture. The observed
Git Bash signal representation is rejected without misclassifying ordinary exit 143.
This cannot detect a nested child signal masked by a normal shell status or external
forced termination that supplies an ordinary exit code; do not claim universal
interruption detection or a hostile-code sandbox.

## Historical checkpoint 58859c1: unfinished bounded-repair implementation

Resume directory: `C:/Users/pc/Documents/projects/ghost-factory`. Branch: `main`.
Starting commit: `ba4fe6c3078cc77c5695c6374e498af79f0b4540`. The commit containing
this addendum is a local SAVE POINT, not completed repair-milestone acceptance;
identify it with `git log -1 --oneline`. No push is authorized or performed.

The user authorized building, then explicitly requested committing completed
work and a next-session handoff. Factory only: Research/REE, model installs,
profile changes, deployment and new hosted inference remain outside scope.
`tasks/todo.md` and the unrelated Research plan remain unchanged and uncommitted.
Plan: `.hermes/plans/factory-bounded-repair.md`.

### In simple English

Factory already builds an app from approved tasks, runs two independent tasks
in separate folders, combines their work, checks the combined app and saves
progress. The previous parallel milestone is now fully verified. This new slice
strengthens its existing repair loop: explicitly limit repairs, stop out-of-scope
edits immediately and keep the failed attempts rather than overwriting them.
Most focused checks passed, but one checker-failure classification issue is still
open. The checkpoint preserves both the implementation and its pending regression
rather than calling an unfinished repair system complete.

### Last fully accepted baseline

`.agent-work/parallel/readback-final-v2.json` is PASS for the source at `ba4fe6c`:
375 named Rust workspace tests (zero failed/ignored), 132 Python tests (zero
failures/skips), 28 unique app checks, strict workspace/all-target Clippy,
format/build/CLI checks, 154 source paths and frozen executable identities.
This certifies the baseline BEFORE repair edits. Historical "still running"
statements below are superseded by this completed readback; do not rerun its
source-equality assertions against the changed repair checkpoint and interpret
expected source drift as a baseline product failure.

### Implemented in this checkpoint

- Optional approved-plan `repair: {"max_repairs": 0..2}`, frozen into the effective
  plan and workflow journal. Removing/changing it blocks resume. Omission preserves
  legacy behavior and serialized old contract shape; stricter behavior is opt-in.
- Existing worker/loop/worktree reused with fresh task IDs and failure feedback.
  Ownership is included in every prompt and checked after each completed worker,
  before verification or another worker can hide an earlier out-of-scope change.
- Separate binary-capable worker/post-verification patches, exact tree IDs,
  regression-output tails, criterion reports/outputs and available worker logs.
- Nonzero worker exits, no-change results, final verifier tree mutation and missing
  evidence stop strict repair. Worker transport/IO uncertainty is not replayed.
- Repair history validated before acceptance and during serial/parallel checkpoint
  resume, including failed-attempt patches and output presence.
- `scripts/verify_workflow_app.py --max-repairs 1` now prepares an explicit-policy
  app proof and inventories repair evidence. That NEW app journey has NOT run yet.

### Observed verification and evidence limits

`repair-resume-green-v1.json` under `.agent-work/factory-recovery/` completed PASS:
12 focused tests, zero failures/ignored, unchanged inventoried source and matching
log hash. Closeout readback rechecked that receipt/log. All production Rust files
still matched that passing source snapshot; subsequent changes only registered
and added the new guard-regression test. Do not add this subset to the older
workspace total. The twelve checks cover zero/exhausted budgets, successful repair
and patch reconstruction, scope violations on initial/repaired attempts, unhealthy
worker exit, uncertain effects fencing, verifier mutation, invalid/changed policies
and missing repair patches on serial/parallel resume.

Earlier RED/GREEN receipts are retained, not additive acceptance. The first archive
reconstruction GREEN attempt failed because Git rejected an extended Windows path
in the NEW fixture; the fixture path conversion was fixed and its next run passed.
The later `repair-guard-red-v1.json` contains NUL bytes and its log is partly damaged:
UNUSABLE evidence, not a pass or a confirmed product-test outcome. Preserve it;
no root cause for that local evidence damage has been established. Scoped Rust
source scans found no NUL bytes. No background Rust process was live at closeout
start; never trust a recorded PID without checking current provenance.

Fresh closeout command: `python -B .agent-work/factory-recovery/run_check.py repair-handoff-tests-v1 test -p ghost-engine --test workflow_repair --locked --offline -- --test-threads=1`.
Completed: **12 passed, 1 failed, 0 ignored**, exit 101. The only failure is
`repair_support::guards::criterion_guard_failure_cannot_be_hidden_by_later_checks`:
"guard failure was repaired as an ordinary test failure". This is a reproduced
product defect, not an infrastructure-only failure. Source-before/source-after
inventories match current Rust/manifests, and the completed log hash was verified.
The new target compiles, but the target as a whole FAILS; preserve the red test in
this explicitly unfinished checkpoint. No full workspace/Python/new-app pass is
claimed for the new repair source. Formatting and Python harness syntax are
checked separately during closeout.

### Known blocker: finish this first next session

Source review found `slice/acceptance.rs::AcceptanceGate::assess` turns a failed
candidate-tree guard (including Git/IO uncertainty) into failed/unverified criterion
evidence. If later captures see a stable tree, `slice/runner.rs::run_candidate`
can still classify that assessment as an ordinary repairable test failure.

Regression: `crates/ghost-engine/tests/repair_support/guards.rs`,
`criterion_guard_failure_cannot_be_hidden_by_later_checks`. Its disposable criterion
changes candidate HEAD; the global command would restore HEAD and disguise the
failure if wrongly allowed to run. Correct behavior: stop BEFORE global verification
or another worker and retain a conservative Unknown result. Do not remove/ignore
or weaken this test to obtain green.

Smallest proposed correction (NOT implemented): preserve an explicit typed
stable/completed-versus-guard-failed assessment outcome; the strict loop must stop
on guard failure before global checks or repair scheduling. Preserve legacy APIs
and distinguish ordinary nonzero test exits from execution uncertainty. The static
review is retained at
`C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_a02b6550/task-0.log`;
its verdict is NEEDS_REVISION, not PASS.

### Remaining acceptance and roadmap

1. Resolve the reproduced guard regression, then run all new repair tests again.
2. Finish source review and strict lint on the corrected frozen source.
3. Build/freeze a NEW CLI; execute the explicit-policy task-tracker app proof,
   API/browser/persistence/restart and accepted-resume checks. Never reuse the
   baseline executable as proof of new repair behavior.
4. Run consuming engine/CLI, Python and full workspace checks, reconcile source,
   binary/log identities and totals, then update this handoff with actual results.
5. Real open-weight local-model qualification and real-model parallel generation
   remain deferred for hardware. Automatic planning, conflict/uncertain-effect
   reconciliation, resource-aware admission and deployment remain separate work.

Proven Windows GNU toolchain: prepend
`C:/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin` and
`C:/msys64/mingw64/bin` to process PATH; use `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`,
`CARGO_BUILD_JOBS=1`, existing `target`, `--locked --offline`, and ONE Cargo queue.
Use direct native toolchain executables if a rustup/npm shim stalls. Check headroom
before broad compilation; do not delete source, evidence or other agents' caches.
The focused receipt runner explicitly sets RUSTC/RUSTDOC/CARGO_TARGET_DIR.

GitNexus impact before edits flagged HIGH/CRITICAL shared runner/checkpoint paths.
Its index can be stale for new repair modules; changed-symbol analysis is not full
coverage or product acceptance. The earlier FTS-index inconsistency was repaired
using the supported `analyze --repair-fts --index-only` path, followed by index-only
analysis. Do not alter another worktree or another agent's indexing processes.

## Historical local implementation checkpoint: bounded parallel builders

Base: `903f7eb`, `main`, same resume directory below. User initially authorized
implementation and subsequently requested local commits of completed Factory work.
Push, Research/REE changes, model installs, profile changes and new hosted
inference remain outside scope. Local inference is deferred pending
better hardware; it is not claimed qualified. Unrelated task notes and Research
plan are preserved.

Plan: `.hermes/plans/factory-parallel-execution.md`.
Implementation adds an explicit `--max-workers 2` policy, isolated dependency-ready
waves, a multi-attempt unresolved-effect fence, deterministic serial integration,
and exact combined-tree requalification of all accepted nodes. Default remains
one worker; serial APIs/old journals remain compatible. Parallel `--step`
checkpoints one admitted wave and must resume with the same policy.

Current verification is **in progress**, not milestone acceptance. The initial
legacy workflow tests exited zero, but source changed during that run;
`parallel-initial-v1.json` is therefore not a source-bound acceptance. The first
parallel focused run was deliberately stopped after review found a missing-proof
retention gap; preserve its partial log, not as a product regression or a pass.
`parallel-provenance-red-v1.json` reproduces resume wrongly accepting a missing
original worker report. The correction extracts common evidence validation and
traverses retained source/previous-integration proof history. All three deletion
regressions passed on unchanged source in `parallel-provenance-green-v1.json`.
Follow-up static review returned PASS in
`C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_c4cbcf56/task-0.log`.
Historical evidence contracts/output presence are checked, not cryptographically
immutable historical bytes or hostile-controller authenticity.

The `final-v1` queue passed format/build/CLI checks, then its app harness failed
because this Python runtime's coarse monotonic clock gave an equal start/end
value for a short storage write. The API/UI wave itself had all nodes Accepted,
but full app acceptance had not completed. The fixture now uses explicitly labelled
`perf_counter_ns` timestamps; the strict overlap/lifetime assertions remain.
Preserve the failed app/log/queue. No Rust source changed for this harness fix.

Current consuming queue: `python .agent-work/parallel/verify_pipeline.py final-v2 parallel-provenance-green-v1.json`.
Read `.agent-work/parallel/final-v2.json` before any rerun. It records each completed
format/build/CLI/app/Python/workspace/Clippy stage and freezes the rebuilt executable.
Only terminal PASS with unchanged source, verified logs and the completed app
receipt accepts this slice.

Latest observed stages: format, build, CLI, app and Python **passed**. The app
receipt `.agent-work/parallel/final-v2-app/receipt.json` contains 28 unique passing
checks: independent API/browser/SQLite/restart checks, separate API/UI worker
processes/workspaces from the same storage checkpoint, real traced overlap, and
accepted resume without replay. This is explicitly deterministic fixture
acceptance, not AI-generated code or actual model inference. Reconstructed app:
`.agent-work/parallel/final-v2-app/reconstructed`, disposable app commit
`08704501b18e007436759e02a64a70c83113ee7f` (not a Factory-main commit).
The Python suite completed 132 tests with OK and no skips. Readback matched all
154 inventoried source paths, both frozen executable hashes, app source/input
hashes, Python log hash and both unrelated preserved-file hashes.

Workspace compilation finished and tests have reached the new `workflow_parallel`
target at the latest observation; strict workspace Clippy is queued after them.
Original background handle: `proc_b94603e18071`.
An observation wait timed out while that process remained running; this is not a
failed command and does not authorize starting another Cargo queue. The final
reconciliation script `.agent-work/parallel/reconcile.py` is written but **has not
run**. After the queue terminates with PASS, execute
`python -B .agent-work/parallel/reconcile.py final-v2` and inspect the resulting
`.agent-work/parallel/readback-final-v2.json` before reporting a workspace total or
milestone acceptance. Preserve any failure evidence and diagnose rather than
rerunning blindly. Local commit closeout is now authorized; push is not.

This commit is a reviewed, scoped implementation checkpoint, **not full parallel
milestone acceptance**. Completed scoped checks are read back independently by
`.agent-work/parallel/checkpoint_readback.py`, which writes
`.agent-work/parallel/checkpoint-readback-v1.json`; the pending full-queue readback
above is a different gate. Source, executable, completed-stage logs, app inputs,
the provenance-regression receipt and staged source bytes are checked. Broader
Rust failure/recovery regressions and workspace lint remain pending until their
actual completed receipts are observed. Preserve the running queue.

Fresh pre-commit static review returned PASS with no actionable blockers:
`C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_cdc2c992/task-0.log`.
Added-line credential/security scans and staged whitespace checks found no hits.
GitNexus staged changed-symbol analysis ran successfully: HIGH risk at shared
workflow/CLI entrypoints, ten affected indexed flows. New modules are missing from
the earlier index; this is incomplete call-graph coverage, not cleared risk or an
observed product defect. Nothing was pushed. The commit includes only the scoped
Factory implementation, tests, app harness, plan and documentation; unrelated
task notes and the Research plan remain outside staging.

Delayed review results have been reconciled: the initial design review described
the preimplementation base and its hazards; the missing-provenance finding was
fixed and followed by the scoped static PASS referenced above. Two writing tasks
timed out, so their completion notifications are not passes; delivered files were
inspected and the app/Python consuming checks above executed independently. The
full Rust consuming result remains pending.

Evidence roots: `.agent-work/parallel/` and uniquely named `parallel-*.json/.log`
under `.agent-work/factory-recovery/`. The app harness is
`scripts/verify_parallel_workflow_app.py`. No real-model parallel inference claim
is authorized by a deterministic fixture pass. Automatic planning, conflict repair,
uncertain-effect reconciliation, resource-aware/distributed scheduling, isolation
and deployment remain outside this slice.

## Latest checkpoint: local-worker qualification

Previous committed checkpoint: `30c8024`. The user subsequently authorized
"Commit done work and advice on next step". The commit containing this addendum
checkpoints the completed Factory-only local-worker implementation, tests and
plan; identify its hash with `git log -1 --oneline`. No push, installation or
deployment is included. Research/REE and the unrelated task-note/Research-plan
edits remain untouched and outside the commit.

What is now implemented:
- A native Ollama custom worker with explicit numeric-loopback endpoint, exact
  installed model/digest, local GGUF/completion metadata checks and refusal of
  declared cloud/remote-backed entries. No installs/downloads, proxy, redirect,
  credentials, hosted fallback or implicit model choice.
- Bounded explicit-file JSON generation through the existing Factory worker
  boundary. Model text never selects shell commands. Traversal, unsafe Windows
  names, symlinks/junctions and existing hardlinks are rejected.
- Ordered qualification of explicitly supplied models through real Factory
  coding acceptance and separate held-out checks. Only an accepted candidate
  earns a selected digest-pinned recipe. No persistent/global readiness claim.
- Timeouts requiring inspection stop selection instead of trying another model;
  changed/missing qualification inputs block dispatch/selection.

Current consuming verification: `.agent-work/local-worker/verification-v3.json`
is PASS, **132 Python tests**, zero failures/skips, unchanged recorded source,
matching log hash and the previously frozen CLI hash. The suite includes a real
Factory/scripted-loopback-Ollama integration: wrong code rejected, error worker
rejected, good candidate accepted with all 22 separate held-out checks; input
repositories and verification files remained unchanged. The service is a
scripted fixture, **not actual model inference**. The initial hardlink regression
was reproduced and fixed; v1/v2 receipts are historical, superseded by v3.
Principal receipts, selected recipes and acceptance reports now explicitly label
scripted-fixture versus unverified-local-service provenance; neither attests real
inference. Ollama reports correctly name the Python interpreter, not OpenCode.
Follow-up review returned PASS before these final reporting corrections; its log
is `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_179d5780/task-0.log`.

Actual local attempt: `.agent-work/local-worker/actual-local-attempt-v3/qualification.json`
is correctly BLOCKED with `selected: null` and `URLError`. No local runtime was
running, standard local ports were closed, and `.ollama/models` was empty.
The requested example candidate was not served or qualified. Nothing was
installed or started. The milestone "real local model builds/verifies an app and
resumes" remains **open**. Loopback metadata alone never attests offline execution,
open-weight licensing or hostile-code isolation (`offline_attested` stays false).

Resume with `docs/LOCAL-WORKER-QUALIFICATION.md` and
`.hermes/plans/factory-local-worker-qualification.md`. Provision an explicitly
approved open-weight local model/runtime, run fresh coding qualification, then
extend the proven serial app journey to that worker and test resume. Do not
repeat the unchanged Rust build: this continuation changed Python only and
reused the exact frozen tested CLI. Earlier Rust counts below remain historical.

Commit closeout rechecked all v3 source/interpreter/CLI hashes and the test-log
hash; no implementation changed after the 132-test pass. The Git index was
reviewed for exact scope and secret patterns; new modules remain outside the
historical GitNexus index, so changed-symbol analysis is incomplete for them.

Next milestone: qualify an actual local open-weight coding model, then build a
small app and prove stop/resume without repeating accepted work. Recheck machine
headroom before provisioning: at closeout this host had about 8 GiB total RAM,
1.8 GiB available RAM and 6.8 GiB free disk. Start with a small quantized model,
not a large-model download. Model licensing and real inference must be checked
separately; none was qualified by the scripted fixture.

## Historical serial-workflow checkpoint

The following records the earlier accepted serial implementation, not fresh
verification of the parallel continuation. Prefer the current addendum above for
source identity, live queue status and remaining gates.

Resume directory: `C:/Users/pc/Documents/projects/ghost-factory`.
Branch: `main`. Starting base: `dd29cdee841f565e9fa2fa855a224ea5ecf3cdf2`.

User scope: Factory only. Research and REE belong to other agents. The user
explicitly authorized committing completed work and preparing this handoff.
No push, merge of other branches, deployment, installation, profile change or
new hosted inference run is authorized by that closeout request.

Implementation commits:
- `39dc089`: stale scheduler claim, completion, shutdown and cancellation fencing.
- `c7c9ac9`: durable serial workflows, CLI controls, regression tests and an
  independently evaluated task-tracker journey.
- `8c659ea`: initial documentation closeout and handoff.
- A follow-up documentation commit records the completed workspace qualification;
  identify it with `git log --oneline` rather than assuming its hash.

The implementation and bounded app journeys passed their scoped acceptance.
The formerly pending combined-source qualification has now completed PASS:
356 Rust tests, zero failures/ignored, and strict workspace/all-target Clippy.
Readback verified unchanged source, log hashes and the frozen executable hash.
No broad verification gate for this implemented slice remains pending. The
unbuilt/unproven product capabilities below remain separate milestones.

## In simple English: what works

- An old worker or result cannot overwrite a newer version of the same job.
- An already-recorded cancellation is checked before worker dispatch, even if
  its notification was consumed. This is not an atomic OS-spawn transaction.
- An approved app plan can run several coding steps in dependency order.
  A prerequisite counts only after Factory accepts and saves its result.
- Each step extends the previous accepted candidate. File ownership, criterion
  evidence and the exact evaluated Git tree are checked. The input branch is
  not moved; the accepted artifact stays in a separate candidate repository.
- Factory can checkpoint after one accepted step and resume without repeating
  it. Changed plans, candidate files or missing required evidence block resume.
- If execution is interrupted and Factory cannot prove what happened, it records
  Unknown and refuses to repeat the work. Another state directory cannot bypass
  the unresolved-effect fence for the same Git common directory.
- An operator can explicitly abort after inspecting and containing uncertain
  work. Abort preserves evidence; it neither undoes effects nor accepts output.
- The completed app must pass a final check in addition to its individual steps.

Usage and plan schema: [WORKFLOW-EXECUTION.md](WORKFLOW-EXECUTION.md).
Implementation/research contracts:
[tasks/factory-recovery-execution.md](../tasks/factory-recovery-execution.md) and
[tasks/factory-workflow-execution.md](../tasks/factory-workflow-execution.md).

## What actually passed

Evidence below is retained locally, not committed build output. Paths are
relative to this checkout unless stated otherwise. Preserve failed/superseded
receipts too; do not overwrite them with a new run.

1. Original safety patch: `.agent-work/factory-recovery/acceptance-final-v2.json`
   is completed PASS. Eight focused regressions, full workspace tests, strict
   workspace Clippy, formatting, binary build, 92 Python tests and frozen-program
   live API/restart/cancellation checks passed. This is historical acceptance of
   the safety snapshot, not the later workflow snapshot.
2. Current workflow source: `workflow-all-green-v2.json` records 14 tests across
   workflow execution/frontier/recovery/review targets; `workflow-cli-green-v2.json`
   records two CLI tests. Both passed with unchanged source. Files are under
   `.agent-work/factory-recovery/`.
3. `workflow-clippy-v2.json`: strict engine/CLI all-target Clippy passed.
   `workflow-format-final-v1.json` and `workflow-build-final-v1.json`: formatting
   and CLI build passed. `workflow-python-final-v1.json`: 92 Python tests passed.
4. `workflow-app-final-v1.json`: deterministic worker assembled storage, API and
   UI; a seeded wrong HTTP status was rejected and repaired; checkpoint/resume,
   reconstruction from the exact accepted commit, actual HTTP requests, browser
   task creation/completion, reload and database/process restart passed.
   This fixture proves orchestration, not AI generation.
5. Separate real-model journey: `.agent-work/workflow-real/app-v1/receipt.json`
   is PASS. The task-scoped `.agent-work/workflow-real/hermes_worker.py` invoked
   Hermes using hosted `gpt-6.1-sol` through `openai-codex`. Storage/API/UI nodes
   are all Accepted; independent HTTP/browser/restart checks passed. Accepted
   resume invoked no workers. No seeded-defect claim applies to this run.
6. Abrupt-controller-exit harness: `.agent-work/factory-recovery/workflow-crash-v2/receipt.json`
   is PASS. It bound handles to the original owned processes, terminated the
   controller, proved owned worker/descendant exit, resumed to Unknown, rejected
   a different state-root bypass and proved no redispatch. Abort required an
   explicit containment acknowledgement and never produced acceptance. Origin
   HEAD was preserved. The v1 failure was a CRLF-only harness assertion; only the
   harness comparison was corrected, not runtime behavior.
7. Follow-up independent source review returned PASS, static review only:
   `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_ed4e2618/task-0.log`.
   The earlier NEEDS_REVISION findings were reproduced and fixed with regressions;
   do not count the initial red test as a current regression.
8. `workflow-workspace-final-v1.json`: 356 Rust tests passed across 35 test-result
   groups, zero failed or ignored. This includes the focused tests above; do not
   add their counts again. `workflow-workspace-clippy-final-v1.json`: strict
   workspace/all-target Clippy passed with warnings denied. Both exited zero,
   retained unchanged source, and their recorded log hashes were checked.
   `workflow-qualification-v1.json` records all six stages completed PASS.

Closeout readback matched the passing receipts to current source and log hashes.
The frozen CLI hash, worker adapter hash, app input identities and reconstructed
app HEAD were checked independently. No runtime source was edited during closeout.

### Runnable real-model-produced artifact

Artifact: `.agent-work/workflow-real/app-v1/reconstructed`.
Disposable artifact-repository commit: `b9cd59b334e2afbd2b694079a381ec98bf289396`.
This is not a Factory-main commit.

Frozen tested CLI:
`.agent-work/factory-recovery/workflow-frozen-v1/ghost-cli.exe`.
SHA-256: `f9463861393a87806c34840a95e4f583f5b88042eebc1a7b4004ff5b6add091f`.

The real app proof directory retains `receipt.json`, `state/state.json`, command
logs, accepted candidate evidence and `app-browser.png`. The explicit hosted
worker adapter and scratch crash harness are local qualification artifacts, not
shipped generic discovery/readiness adapters. Do not silently substitute template
bytes or a hosted model when qualifying an offline/local model.

## Completed verification queue and future reruns

Completed supervisor: `proc_7212c03f6b78`, exit zero, command
`python .agent-work/factory-recovery/workflow_qualification.py`.
The workspace test and lint stages both completed, not merely started. Historical
PIDs were supervisor 6012, Cargo test 11072 and Cargo Clippy 10180; none is a live
ownership claim or permission to act on a reused PID.

Read these exact receipts first:
- `.agent-work/factory-recovery/workflow-qualification-v1.json`: aggregate PASS.
- `.agent-work/factory-recovery/workflow-workspace-final-v1.json` and `.log`: PASS.
- `.agent-work/factory-recovery/workflow-workspace-clippy-final-v1.json` and `.log`
  are also PASS.

Readback checked terminal PASS, exit zero, unchanged source and matching log
hashes. The aggregate contains formatting, CLI build, app fixture, Python tests,
workspace tests and workspace Clippy. The earlier running status is superseded.
Do not rerun the completed queue just because an older handoff said pending.
Preserve these receipts; `workflow_qualification.py` refuses to overwrite them.
Any later code change requires new source-bound acceptance with fresh labels.

The installed toolchain worked; rustup proxies previously stalled. Reuse:
- `C:/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin/{cargo,rustc,rustdoc}.exe`
- Native GNU tools: `C:/msys64/mingw64/bin`.
- `CARGO_BUILD_JOBS=1`, existing Factory `target` directory.
- `.agent-work/factory-recovery/run_check.py` records source/log identities and
  sets the proven process-local toolchain environment. First check that no other
  owner is building; a necessary future rerun must use a NEW label, for example:

```bash
python .agent-work/factory-recovery/run_check.py handoff-workspace-v1 test --workspace --no-fail-fast --locked --offline -- --test-threads=1
python .agent-work/factory-recovery/run_check.py handoff-clippy-v1 clippy --workspace --all-targets --locked --offline -- -D warnings
```

Disk headroom was low at closeout (roughly 300 MB observed, not a permanent system
fact). Recheck it before building. No deletion of other worktrees, caches, source,
app databases or evidence is authorized. Tool timeout is not a compiler failure.

## What is still not built or not proven

- No automatic reconciliation/adoption of uncertain effects. Unknown requires
  inspection and explicit operator action; no retry-as-recovery shortcut.
- No distributed lease/epoch protocol or atomic cancellation-versus-OS-spawn
  guarantee. The existing single-job API scheduler remains separate from the
  workflow coordinator; do not run both on the same active input repository.
- At this earlier checkpoint workflow execution was serial. The parallel
  continuation above supersedes that implementation boundary; resource-aware
  admission, automatic conflict repair and distributed scheduling remain separate.
- The operator still supplies the plan, specifications and acceptance checks.
  One successful app is not general arbitrary-project decomposition/autonomy.
- One hosted-model demonstration is not offline/open-weight qualification,
  general worker readiness or deterministic worker-selection policy.
- Trusted-local subprocesses have host access. No hostile-code sandbox,
  credential isolation, child-network containment or hardware power-loss claim.
- No PR automation, push, cloud CI acceptance, packaging or deployment was done.
- Original safety fault tests do not newly cover commit-success/ack-loss injection.
  Keep that hardening distinct from ordinary pre-commit storage fault tests.

Next agent: start from the completed qualification, not a duplicate build queue.
Prioritize remaining readiness/selection and recovery contracts with the user;
do not mark all T8/T9 roadmap work complete just because this slice passed.

## Scope, Git and preservation checks

Before committing, staged scope, diff whitespace, source/receipt identities and
secret patterns were checked; credentials and ignored build/evidence files were
not staged. No hook bypass, amend, force push or branch integration was used.

GitNexus `detect_changes` ran for all changes and each code commit's staged scope.
The existing index was stale (664a346 versus starting dd29cde) and new workflow
modules were unindexed. It flagged scheduler/CLI entrypoint flows as HIGH; the
combined report was CRITICAL. These are broad indexed-callgraph warnings, not
new test failures; coverage is explicitly incomplete. Source review and executed
checks remain necessary. The canonical `run_controlled` implementation was not
modified by this continuation.

Intentionally left outside this closeout's commits:
- Existing `tasks/todo.md` working-tree edits (preserved, not reverted or staged).
- Untracked `.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md`.
- All Research/REE worktrees and their branches.
- Ignored `.agent-work/` evidence, frozen executables and proof repositories.

The scoped Factory implementation is committed; the entire checkout is not
claimed pristine because those unrelated/preserved files remain. No push occurred.
