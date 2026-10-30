# Complete Python verification

CI and local verification use the same entrypoint:

```text
python -m pip install --requirement requirements-test.txt
python -B scripts/verify_python_suite.py --output .agent-work/NEW-python-suite
```

Use an isolated environment for local dependency installation. CI specifies Python 3.11 on Linux and Windows. Running locally on Windows is not evidence that the hosted Linux job passed.

The output directory must be new and outside every test root. All six roots are mandatory:

- `tests/python`
- `research/context-selection/tests`
- `research/proposer/tests`
- `research/benchmarks/tests`
- `research/qualification/tests`
- `research/factory-bridge/tests`

Each root runs in a separate bounded pytest child, with the repository restored as its working directory and third-party plugin autoload disabled. This collects both unittest TestCase methods and pytest functions/parametrization; installing pytest while retaining unittest-only discovery is insufficient.

## Retained evidence and acceptance

The terminal `result.json` records per-group and aggregate collected/executed/passed/failed/error/skipped counts, commands, source identities before/after and refusal reasons. Per-group evidence includes:

- Static test-file inventory and exact collected/started node IDs.
- Setup/call/teardown outcomes for every case.
- JUnit XML reconciled to exact class/name identities, declared totals and outcomes.
- Bounded raw stdout/stderr, readable copies and the existing capture primitive's process receipt.

Missing dependencies, zero/omitted file collection, deselection, malformed/mismatched reports, incomplete execution, failed tests and source drift cannot pass. Skips are counted and retained; a passing process with skips does not prove the skipped capabilities. Inspect and disposition their reasons before claiming a broader acceptance gate.

Source identity covers Git-visible tracked/untracked source and configuration, excluding execution evidence/caches. Do not edit source, tests, configuration or documentation during a full run. Existing evidence is never overwritten. Aggregate counts combine the six disjoint groups, not overlapping focused runs.

## Limits

This is trusted-local test execution, not a hostile-code sandbox. The reused process capture bounds streams/deadlines and records uncertainty; parent termination does not prove all descendants stopped. A timed-out or otherwise uncertain run is failed evidence, not permission to replay unknown effects. Preserve it and inspect owned child activity before another expensive run.

`--timeout` bounds each capture, not the complete six-stage suite. CI's job deadline applies separately. Collection manifests, test assertions and JUnit reconciliation improve coverage accounting; they do not prove that all requirements have adequate behavioral tests.
