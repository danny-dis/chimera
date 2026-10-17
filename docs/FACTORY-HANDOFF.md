# Ghost Factory handoff — 2026-10-16

## Resume here: unfinished bounded-repair implementation checkpoint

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
