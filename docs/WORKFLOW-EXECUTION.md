# Durable trusted-local app workflows

`ghost workflow` is a dependency-aware consumer of the existing Rust slice runner. It defaults to one builder, with explicit opt-in to two isolated builders and serialized combined-code integration. It does not use the unsupported Python BUILD backend or create another worker protocol.

## Commands

After building `ghost-cli`:

```bash
ghost workflow run --plan C:/approved/app-plan.json --repo C:/approved/input-repo --state-dir C:/approved/app-state --worker-program C:/approved/python.exe --worker-arg C:/approved/worker.py --allow-trusted-local

ghost workflow run --plan C:/approved/app-plan.json --repo C:/approved/input-repo --state-dir C:/approved/app-state --worker-program C:/approved/python.exe --worker-arg C:/approved/worker.py --allow-trusted-local --step

ghost workflow run --plan C:/approved/app-plan.json --repo C:/approved/input-repo --state-dir C:/approved/parallel-state --worker-program C:/approved/python.exe --worker-arg C:/approved/worker.py --allow-trusted-local --max-workers 2

ghost workflow status --state-dir C:/approved/app-state
```

`--max-workers` accepts only 1 (the default) or 2. `--step` stops after one durable accepted wave: one node by default, up to two with parallel execution. Resume with the same plan, state directory and concurrency policy. Switching a parallel workflow to the weaker serial integration policy is refused. Without `--step`, execution continues until whole-artifact verification or a blocker. Exit zero from `--step` is a safe partial checkpoint, **not** completed application acceptance; inspect `accepted` in state.

Execution requires an explicitly approved absolute executable/interpreter and trusted-local acknowledgement. No discovered worker is automatically selected. This interface uses the existing bounded custom runtime bridge. Worker and verification subprocesses have host access: this is not a filesystem, credential or network sandbox.

## Plan schema

```json
{
  "schema_version": 1,
  "nodes": [
    {
      "id": "storage",
      "depends_on": [],
      "spec": "storage.md",
      "test_command": "python -B C:/approved/evaluate.py storage",
      "owns": ["storage.py"]
    },
    {
      "id": "api",
      "depends_on": ["storage"],
      "spec": "api.md",
      "test_command": "python -B C:/approved/evaluate.py api",
      "owns": ["server.py"]
    }
  ],
  "final_command": "python -B C:/approved/evaluate.py full"
}
```

Relative spec paths resolve from the plan file. Each Markdown spec requires its adjacent `.checks.json` criterion plan; see `CRITERION-ACCEPTANCE.md`. The full graph, all specs/check plans and ownership must validate before effects start. Blank/duplicate IDs, missing dependencies, cycles, unknown JSON fields and invalid ownership are rejected. There must be 1–256 nodes; inputs are size-bounded. Ownership is an exact relative path or a directory prefix ending in `/`; `..`, absolute paths and `.git` components are forbidden.

The operator approves the decomposition and checks. The file does not automatically derive trustworthy tests or architecture from arbitrary natural language. Frozen specs/check-plan bytes and the effective plan are retained in durable state; changed inputs or a mutated library Plan cannot silently weaken an existing workflow.

## Explicit bounded repair policy

**Verified trusted-local slice:** the criterion-guard regression is corrected, and
the explicit-policy path also stops on integration guard uncertainty, abnormal
checker-shell termination and missing failed-attempt evidence before repair.
Focused/full-workspace tests, strict lint, a fresh CLI and the API/browser/saved-data/
restart/resume app journeys passed. Executed evidence and scope limits are recorded
in [FACTORY-HANDOFF.md](FACTORY-HANDOFF.md). Scripted-worker app acceptance is not
real-model qualification.

An approved plan can opt into stricter repair behavior with an additional
top-level field (without changing schema version):

```json
"repair": {"max_repairs": 1}
```

`max_repairs` is required in that object and accepts only 0, 1 or 2. It counts
repairs AFTER the initial build. The policy is frozen in the effective plan and
journal; changing or removing it blocks resume. Omission preserves the legacy
slice-runner behavior and serialized old contracts, not the stricter guarantees
below. There is no separate workflow retry engine or implicit model choice.

With the explicit policy, every worker prompt carries the original ownership.
Factory checks the full candidate delta after each worker completes, before
running checks or allowing a repair. An unowned edit stops immediately; a later
worker cannot hide it by undoing the edit. Only ordinary completed check failures
on stable candidates with retained evidence can trigger repair. Nonzero worker
exit, no changes, verifier mutation or missing evidence stop. No-change detection
compares consecutive exact worker trees, not only the cumulative patch against
HEAD. The failed-attempt evidence prefix is checked before scheduling another
repair. IO, transport, timeout and interrupted effects remain conservative Unknown,
never replayed. Criterion and integration guard uncertainty stop before global
checks; captured abnormal checker-shell termination also withholds execution.
Normal shell exits (including an explicit exit 143) remain distinct from a shell
that itself reports signal termination. A child signal masked by a normal shell
exit, or external forced termination reporting an ordinary exit code, cannot be
proven from process status alone; this is not universal interruption detection.

The same configured worker repairs the same retained candidate with a fresh task
ID and previous failure feedback. Each attempt keeps binary-capable worker and
post-verification patches, exact Git tree IDs, regression-output tails, criterion
outputs/reports and available worker logs. Required attempt history is checked
before acceptance and again on serial/parallel resume. This validates recorded
trees/contracts and evidence presence, not cryptographically immutable historical
bytes or hostile-controller authenticity. A worker transport error retains the
existing terminal candidate/evidence and does not get another attempt.

Keep trusted test/evaluator source outside writable ownership; approved tests and
frozen spec/check-plan inputs must not be weakened to make a repair pass. Workers
and checks still have host access: ownership validation is not a security sandbox.
Successful local repair still goes through existing exact-tree acceptance and,
with two workers, independent combined-tree integration checks. Persisted failed
nodes, whole-app failures, integration conflicts and Unknown effects do not get
automatic repair or autonomous reconciliation.

Exercise the explicit policy through the real CLI, app, API, browser and restart
fixture:

```bash
python scripts/verify_workflow_app.py --cli C:/absolute/frozen/ghost-cli.exe --output C:/fresh/retained/repair-proof --max-repairs 1
```

This is a scripted-worker orchestration proof, not model inference qualification.
Read the latest handoff for completed versus pending verification.

## Execution and artifact

Only a Pending node whose every prerequisite has a persisted, criterion-accepted result is ready. Missing, running, failed and unknown outcomes do not qualify. Ready nodes are selected in declaration order. A fixed wave admits at most the configured number of builders; later waves wait until the current wave is drained and integrated. This is bounded concurrency, not an adaptive/distributed scheduler.

Each wave starts from the previous accepted candidate HEAD. Builders use separate retained worktrees. Admission verifies each exact parent, clean worktree, evaluated Git tree and changed-file ownership. Parallel wave members with overlapping ownership are rejected before dispatch, including conservative case aliases and file/directory ancestor collisions. Resolve the ownership or declare the required dependency; no automatic conflict repair occurs.

With `--max-workers 2`, both builders finish before integration, regardless of completion order. The controller integrates qualified candidates one at a time in declaration order into fresh retained worktrees. For every integration it reruns **all previously accepted nodes' criterion and regression checks**, plus the new node's checks, against the exact combined tree. Only complete success advances the canonical artifact and rebinds accepted-node evidence to that combined commit. Original worker evidence and integration provenance remain under `runs/` and `integrations/`.

A known failed candidate blocks downstream/final execution; a successful sibling can still be independently integrated and retained. An uncertain builder withholds the whole wave's integration and keeps its unresolved fence. Known conflicts/combined-code regressions never advance the canonical artifact. There are no automatic retries of failed workflow nodes.

Every accepted checkpoint is checked again before further execution/resume. Parallel checkpoints must identify the current combined artifact and retain integration provenance, criterion output and regression output. Missing required outputs or final-check evidence invalidates acceptance. Accepted worktrees are never edited to integrate a sibling.

The original repository branch is never advanced by this command. `state.json` identifies the retained final `current_repo` and `current_commit`. Whole-artifact success additionally requires the final command and stable candidate/inputs. Logs remain in the state directory. No push, PR, deployment or merge into the operator's branch occurs.

## Crash and reconciliation policy

An OS-owned lock excludes concurrent workflow owners sharing the Git common directory; a state-directory lock prevents independent repositories concurrently overwriting the same journal. Lock files remain stable and must not be deleted to bypass authority.

Before effects, the journal records every admitted node Running with a fresh attempt ID, then writes one common-directory unresolved-effect marker covering **all** wave attempts. The marker is cleared only after every exact attempt has a durable Accepted/Failed checkpoint. One completed sibling cannot release another's unresolved authority. Legacy single-attempt markers remain readable. An old restored state cannot clear a newer attempt's marker.

Interrupted Running attempts become Unknown. Execution/transport errors also remain conservative Unknown. These block resuming that workflow and block new workflows using a different state directory under the same Git common directory. They are not replayed to guess what happened. This is conservative crash recovery, not autonomous reconciliation of an uncertain external effect.

After inspecting/stopping uncertain children and containing their effects, the operator can close the workflow:

```bash
ghost workflow abort --repo C:/approved/input-repo --state-dir C:/approved/app-state --reason "inspected retained candidate and contained children" --acknowledge-effects-contained
```

Abort records that attestation, retains evidence, releases the unresolved marker and never marks the workflow accepted or retries its attempt. It does not undo changes or itself prove children have exited. Inspect effects before using the acknowledgement. An aborted workflow cannot resume.

The lock/marker coordinates `ghost workflow` consumers, **not** every arbitrary Git process or the separate single-job API scheduler. Do not run those against the same active input repository. Single-job API orphan handling remains conservative failure. No distributed leases, hardware power-loss guarantee or strictly atomic cancellation-versus-OS-spawn transaction is claimed.

## Executable task-tracker journey

```bash
python scripts/verify_workflow_app.py --cli C:/absolute/frozen/ghost-cli.exe --output C:/fresh/retained/proof
```

The harness supplies a deliberately deterministic protocol worker. Factory performs storage → HTTP API → browser UI slices; it checkpoints in one CLI process and resumes in another. A seeded wrong HTTP creation status must fail its frozen check before bounded repair succeeds. It then reconstructs the exact accepted commit into a fresh checkout, boots real HTTP processes, exercises API validation and database persistence across process restart, and uses an installed Playwright Chromium for UI create/complete/reload/restart checks. Missing browser support fails rather than installing or skipping UI acceptance. Output includes `receipt.json`, command logs, source identities, retained state and a screenshot.

This fixture tests orchestration and real-app acceptance. It is **not** evidence that an AI model generated the code. A real-model app journey requires an independently qualified explicitly configured worker; arbitrary-app autonomy, adversarial isolation, hosted CI, packaging and deployment remain separate gates.

## Parallel task-tracker journey

```bash
python scripts/verify_parallel_workflow_app.py --cli C:/absolute/frozen/ghost-cli.exe --output C:/fresh/retained/parallel-proof
```

This separate deterministic fixture checkpoints storage, concurrently builds API and UI against the agreed interface, checkpoints that wave, then resumes whole-app acceptance. The API and UI workers rendezvous through controller-owned scratch traces outside the candidates. Independent trace checks require overlapping worker lifetimes, different processes/workspaces, the same storage base commit and no sibling output at dispatch. Static UI checks let the UI qualify without needing its concurrent API sibling. Full API/browser/SQLite/reload/process-restart checks run on a fresh reconstruction of the final accepted commit. Accepted resume must produce no new worker dispatches or changed run/integration evidence.

The fixture does not perform inference, downloads, installation or publication. A real-model parallel generation run and actual Ollama qualification remain separate gates. The concurrency cap is operator-selected, not automatic RAM/CPU admission control. Process/worktree separation is not hostile-code isolation.

The 2026-10-16 local qualification also completed a separate explicitly configured
live-Hermes run, using hosted inference rather than a local model. It passed the
independent HTTP, browser and restart checks on a reconstructed accepted commit.
That is one bounded real-model application demonstration, not generic worker
readiness or an offline capability. Current evidence and remaining gates are in
[`FACTORY-HANDOFF.md`](FACTORY-HANDOFF.md).
