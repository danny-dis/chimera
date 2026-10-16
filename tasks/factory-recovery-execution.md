# Factory recovery execution — researched implementation plan

## Scope and authorization

Base: `dd29cdee841f565e9fa2fa855a224ea5ecf3cdf2`, primary Factory checkout on main.
Initial authorization covered research, planning and implementation of Factory only.
On 2026-10-16 the user additionally authorized local commits and a handoff.
No push, deployment, installs or Research/REE changes are authorized.
Preserve the untracked Research plan and all other worktrees.
This extends `tasks/plan.md` T8/T9; it does not replace unfinished roadmap cards.

## Research and observed boundaries

- Temporal Activity Definition: https://docs.temporal.io/activity-definition#idempotency
  Missing acknowledgement does not prove an effect failed; arbitrary coding work
  is not safely idempotent. Preserve persistence-only retries, never replay effects.
- Tokio select: https://docs.rs/tokio/latest/tokio/macro.select.html
  Biased polling is ordered polling, not an atomic cancel/spawn transaction.
- etcd mutex: https://github.com/etcd-io/etcd/blob/main/client/v3/concurrency/mutex.go
  Ownership must be checked against current authority, not an earlier acquisition.
  This slice uses existing whole-snapshot CAS, not a new distributed lease protocol.
- Existing scheduler startup marks orphan Running records Failed/unknown without
  replay (`scheduler.rs:166–186`). Existing stable kernel locks and the same-store
  server owner remain authoritative; do not introduce a competing store/scheduler.
- `scheduler_persistence.rs:68–69` accepts any Running snapshot before execution;
  `:192–202` rebases completed output onto changed Running snapshots. Reproduce.
- `SupervisedBridge::execute` lacks a persistent-flag guard before runtime spawn.
  Add a guard; it does not prove strict atomic cancellation-vs-OS-spawn admission.

## Executable safety slice (T8a; first acceptance checkpoint)

### F1 — stale pre-execution snapshots

Acceptance: a changed Running record is not executed from its old claim; current
bytes remain unchanged; the rejected claim retains a diagnostic recovery outcome.
No fresh execution is attempted by persistence recovery.
Files: scheduler_persistence.rs, new scheduler_fencing_tests.rs, test registration.
Verify: deterministic real FileJobStore regression, then scheduler consumers.

### F2 — stale completion and shutdown fencing (depends F1)

Acceptance: an old completed outcome cannot be rebased onto a different Running
snapshot; shutdown cancellation/interruption cannot replace it either. Exact
commit-success/readback and transient-storage retries still work. Cancellation
winner evidence may attach only to the original immutable request, not a changed
job input/type/creation identity. Retain unresolved completed snapshots in memory.
Files: scheduler_persistence.rs, scheduler_lifecycle.rs, same regression module.
Verify: stale success/failure, retry, shutdown and cancellation-winner cases.
No schema change or reassignment/resume authority is introduced. This is not a
persistent attempt epoch, distributed fencing or a crash-safe reconciliation UI.

### F3 — monotonic cancellation before dispatch (depends F2)

Acceptance: when the shared cancellation flag is already true, the bridge refuses
worker execution even if the one-shot notification was previously consumed.
Keep the cancellation-first selection and existing process cleanup unchanged.
Files: scheduler.rs and same regression module.
Verify: consumed-Notify negative plus existing live worker cancellation tests.
A small flag-check/spawn race remains; do not call this linearized OS admission.

### F4 — consuming acceptance (depends F1–F3)

Run RED before production changes, then focused GREEN, complete ghost-api tests,
strict scoped Clippy, workspace tests and formatting on one unchanged snapshot.
Use one Cargo queue and Factory-owned target; preserve logs/JSON source identities
under `.agent-work/factory-recovery/`. No started/timed-out stage is acceptance.
Independent source review must distinguish current defects from later milestones.

## Subsequent milestones — not acceptance claims for this slice

1. T8b: persisted attempt identity/ownership, explicit unknown-effect reconciliation
   authority and cancel-vs-actual-spawn admission; define version/legacy contracts.
2. T9a: pure dependency-ready frontier over validated graphs and durable accepted
   outcomes; diamond/failure/cancel/missing/unknown tests. Never topological order
   alone or worker exit as prerequisite success.
3. T9b: wire frontier into canonical execution with resource/file ownership limits,
   serial candidate integration, restart/stale-result tests and final graph checks.
4. A1–A3: narrow immutable app contract, multi-slice task-tracker build, real app
   boot/UI/API/persistence acceptance, seeded failure/repair and reconstruction.

## Dependency-execution research and acceptance contract

Airflow's default dependency rule waits for every upstream task to succeed:
https://airflow.apache.org/docs/apache-airflow/stable/core-concepts/dags.html
Ghost must be stricter: use canonical, criterion-accepted task outcomes, not worker
exit codes, topological position or an unpersisted completion. Temporal's replay
model reconstructs orchestration from recorded history rather than treating a
rerun of effects as recovery: https://docs.temporal.io/workflow-execution#replay
Neither source justifies adding its framework to this Rust process.

For T9, freeze the graph and criterion-to-node mapping before dispatch. Reuse
existing checked graph validation; invalid/duplicate/missing/cyclic nodes start
nothing. A pure frontier returns only Pending nodes whose every prerequisite has
durable accepted success, in stable order. Failed/cancelled/missing/unknown
prerequisites block; resource limits filter the frontier without changing it.
Required integration tests are a diamond join, one failed branch, cancellation,
completion-before-persistence interruption, stale completion after ownership
change, resource contention and final whole-artifact verification. Library
frontier tests alone do not accept integrated dependency scheduling.

## Results

Implemented F1–F3 in the scheduler, persistence and lifecycle modules with six
new deterministic regressions. Evidence: `.agent-work/factory-recovery/`.

- `f2-red-1`: real stale-success overwrite reproduced (one failing test).
- `f2-green-1`: focused correction passed on unchanged source.
- `safety-red-2`: five additional safety failures reproduced; the earlier fix passed.
- `safety-green-2`: all six new tests passed, zero failures/ignored, source unchanged.
- API consumers passed 47 tests on the six-regression snapshot; strict workspace
  Clippy and formatting passed there too. Independent source review passed with
  nonblocking coverage suggestions. These v1 receipts predate added test coverage.
- A separate metadata/identity test module now covers timestamp-only conflicts in
  dispatch, failed completion, shutdown and interruption; it also checks every
  cancellation identity field. No runtime behavior changed after source review.
- Final v2 verification completed: all eight focused tests, formatting, strict
  workspace Clippy, full workspace tests and binary build passed on unchanged
  source. Frozen executable identity, 92 Python tests and real authenticated
  API/restart/cancel qualification also passed. The authoritative completed
  receipt is `.agent-work/factory-recovery/acceptance-final-v2.json`.
  This qualifies the original fencing snapshot, not the later workflow source.
- The serial workflow continuation and separate deterministic/real-model app
  journeys are recorded in `factory-workflow-execution.md`. See
  `../docs/FACTORY-HANDOFF.md` for the current checkpoint and open gates.
- Additional future test-hardening: explicit commit-then-ack-error fault injection;
  the current fault store injects pre-commit faults. Existing exact-readback logic
  is preserved, but that separate failure mode is not newly qualified here.

The new fences retain unresolved completed snapshots rather than changing a
foreign/current record. Retention is in memory plus existing on-disk evidence;
this does not add durable attempt epochs, ABA prevention, root-wide reconciliation
or safe automatic replay. Running snapshots are treated as immutable; a metadata
edit is a conflict too. Cancellation matching allows terminal status/timestamp
changes only for the same original request. The dispatch flag check is not an
atomic OS-spawn/cancel gate. These boundaries must remain explicit at closeout.
