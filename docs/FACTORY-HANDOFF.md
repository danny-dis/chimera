# Ghost Factory handoff — 2026-10-16

## Start here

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
- The documentation closeout commit containing this file follows those commits;
  identify its full hash with `git log -3 --oneline` rather than assuming a hash.

The implementation and bounded app journeys passed their scoped acceptance.
Full-workspace qualification of the combined source was still running at this
handoff's initial write. That broader gate is not implied by either commit.
Read the latest receipts below before giving a newer status report.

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

## Immediate remaining gate: reconcile the existing verification queue

Supervisor: `proc_7212c03f6b78`, command
`python .agent-work/factory-recovery/workflow_qualification.py`.
At closeout inspection the owned supervisor PID was 6012 and its Cargo test child
was 11072, running `test --workspace --no-fail-fast --locked --offline -- --test-threads=1`.
These are provenance hints, not permission to act on a reused PID. Verify live
executable, command, creation time and parent/descendant ownership before control.

Read these exact receipts first:
- `.agent-work/factory-recovery/workflow-qualification-v1.json`: aggregate status.
- `.agent-work/factory-recovery/workflow-workspace-final-v1.json` and `.log`.
- `.agent-work/factory-recovery/workflow-workspace-clippy-final-v1.json` and `.log`
  when the serialized queue reaches lint.

Require terminal PASS, exit zero, unchanged source and matching log hashes.
A running receipt, a passing last test group or the aggregate's partially saved
stage list is not completion. The Python stage already passed even if an older
aggregate save omits it. If the supervisor dies, preserve its evidence, inspect
live ownership and the actual failure before using a fresh label for a rerun.
Do not start a second Cargo queue or rerun `workflow_qualification.py` over its
existing receipts: it intentionally refuses to overwrite them.

The installed toolchain worked; rustup proxies previously stalled. Reuse:
- `C:/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin/{cargo,rustc,rustdoc}.exe`
- Native GNU tools: `C:/msys64/mingw64/bin`.
- `CARGO_BUILD_JOBS=1`, existing Factory `target` directory.
- `.agent-work/factory-recovery/run_check.py` records source/log identities and
  sets the proven process-local toolchain environment. After the existing owner
  exits, a necessary rerun must use a NEW evidence label, for example:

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
- Workflow execution is serial. Parallel builders, resource-aware admission,
  conflict integration and distributed scheduling need their own acceptance.
- The operator still supplies the plan, specifications and acceptance checks.
  One successful app is not general arbitrary-project decomposition/autonomy.
- One hosted-model demonstration is not offline/open-weight qualification,
  general worker readiness or deterministic worker-selection policy.
- Trusted-local subprocesses have host access. No hostile-code sandbox,
  credential isolation, child-network containment or hardware power-loss claim.
- No PR automation, push, cloud CI acceptance, packaging or deployment was done.
- Original safety fault tests do not newly cover commit-success/ack-loss injection.
  Keep that hardening distinct from ordinary pre-commit storage fault tests.

Next agent: finish the existing qualification closeout before proposing another
bounded milestone. Then prioritize remaining readiness/selection and recovery
contracts with the user; do not mark all T8/T9 roadmap work complete.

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
