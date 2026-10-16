# Durable trusted-local app workflows

`ghost workflow` is a serial, dependency-aware consumer of the existing Rust slice runner. It does not use the unsupported Python BUILD backend and does not create another worker protocol or acceptance authority.

## Commands

After building `ghost-cli`:

```bash
ghost workflow run --plan C:/approved/app-plan.json --repo C:/approved/input-repo --state-dir C:/approved/app-state --worker-program C:/approved/python.exe --worker-arg C:/approved/worker.py --allow-trusted-local

ghost workflow run --plan C:/approved/app-plan.json --repo C:/approved/input-repo --state-dir C:/approved/app-state --worker-program C:/approved/python.exe --worker-arg C:/approved/worker.py --allow-trusted-local --step

ghost workflow status --state-dir C:/approved/app-state
```

`--step` stops after one durable accepted node; a later invocation uses the same plan and state directory. Without `--step`, the runner continues until whole-artifact verification or a blocker. Exit zero from `--step` means a safe partial checkpoint, **not** a completed application; inspect `accepted` in state.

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

## Execution and artifact

Only a Pending node whose every prerequisite has a persisted, criterion-accepted result is ready. Missing, running, failed and unknown outcomes do not qualify. Ready nodes are selected in declaration order; there is one builder/integrator at a time. This intentionally trades concurrency for a simple conflict-free integration boundary.

Each slice starts at the previous accepted candidate HEAD, so the final candidate contains all accepted changes. Admission verifies its exact parent, clean worktree, evaluated Git tree and changed-file ownership. Every accepted checkpoint is checked again before further execution/resume. Missing criterion output or final-check evidence invalidates acceptance.

The original repository branch is never advanced by this command. `state.json` identifies the retained final `current_repo` and `current_commit`. Whole-artifact success additionally requires the final command and stable candidate/inputs. Logs remain in the state directory. No push, PR, deployment or merge into the operator's branch occurs.

## Crash and reconciliation policy

An OS-owned lock excludes concurrent workflow owners sharing the Git common directory; a state-directory lock prevents independent repositories concurrently overwriting the same journal. Lock files remain stable and must not be deleted to bypass authority.

Before effects, the journal records Running with a fresh attempt ID and writes a common-directory unresolved-effect marker bound to that ID. The marker is cleared only after the exact attempt has a durable Accepted/Failed checkpoint. An old restored state cannot clear a newer attempt's marker.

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

The 2026-10-16 local qualification also completed a separate explicitly configured
live-Hermes run, using hosted inference rather than a local model. It passed the
independent HTTP, browser and restart checks on a reconstructed accepted commit.
That is one bounded real-model application demonstration, not generic worker
readiness or an offline capability. Current evidence and remaining gates are in
[`FACTORY-HANDOFF.md`](FACTORY-HANDOFF.md).
