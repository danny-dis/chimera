# Per-requirement acceptance — trusted-local contract

Ghost's trusted-local runner requires explicit checks for the original acceptance criteria. A worker's “done” message and a passing global test command are not requirement evidence.

## Operator inputs

Keep the Markdown specification outside the candidate worktree. Beside `task.md`, supply `task.md.checks.json`:

```json
{
  "schema_version": 1,
  "policy_id": "trusted-local-my-task-v1",
  "checks": [
    {
      "criterion_id": "criterion-1",
      "criterion_text": "result.txt contains hello",
      "evaluator_id": "local-content-check-v1",
      "command": "grep -qx hello result.txt"
    }
  ]
}
```

`criterion_text` must exactly match the corresponding parsed Markdown acceptance criterion. IDs are `criterion-1`, `criterion-2`, and so on, in declaration order. Every criterion needs exactly one nonblank check and evaluator identity. Missing, duplicated, unknown, mismatched, blank or unsupported-version inputs are rejected; unknown JSON fields are not silently ignored.

The operator is responsible for choosing commands that actually test each requirement. Merely declaring `true` does not make a meaningful evaluator. This is an explicit trusted-local policy, not automatic interpretation of arbitrary prose.

## Execution and acceptance

The existing CLI and scheduler use the same slice runner. No second acceptance authority or new job engine is introduced.

1. Freeze the original specification, check plan, base Git commit and policy identity.
2. Let the worker change a separate candidate worktree; ignore its prose as acceptance evidence.
3. Capture the candidate Git tree and execute each trusted check against that candidate.
4. Retain controller-generated criterion results and evaluator output references. Require a passing result for every declared criterion using the existing core contract validator.
5. Require the global regression command, unchanged original inputs, stable evaluated Git tree, and candidate-finalization checks as well.
6. Repair within the existing attempt limit without reloading weaker requirements. Retain unsuccessful attempts rather than deleting their work.

Non-passing jobs return a nonzero CLI result or a failed scheduled-job status. The existing run-log vocabulary may say `fail` or `escalated`; neither means done. Checklist receipts distinguish successful assessment from failed or incomplete evidence. A terminal error must not leave a final passing checklist.

## Inspectable artifacts

The run log identifies the retained candidate worktree. Alongside `<job>.jsonl`, inspect:

- `<job>.contract.json`: original immutable requirement/base/policy snapshot.
- `<job>.attempt-<N>.acceptance.json`: attempt-local criterion results and command receipts.
- `<job>.acceptance.json`: final acceptance status.
- Per-criterion output files referenced by those receipts.
- `<job>.patch` and `<job>.evidence.md`: retained change/evidence views.

A candidate commit is local only. There is no automatic merge, push or deployment.

## Reproduce the negative/repair journey

After building the intended source snapshot:

```bash
python scripts/verify_criterion_run.py --cli C:/absolute/path/to/ghost-cli.exe --output C:/fresh/path/to/proof
```

This harness creates a three-requirement task. Its first scripted worker leaves one requirement unmet while emitting an optimistic final message and while the global command succeeds. It asserts rejection and no accepted candidate commit. A second job repairs the missing requirement within the bounded loop and asserts all criterion results, unchanged original inputs, retained evaluator outputs, and equality of the accepted commit's tree with the evaluated tree.

This deterministic demonstration is not a live-model benchmark. A useful brownfield job must additionally reproduce a defect in existing committed source, invoke a real coding worker through the integrated runner, and independently check the retained candidate.

## Custom-worker output limits

`CustomRuntime::new` retains the existing registry/protocol API and applies independent defaults: 8 MiB stdout, 8 MiB stderr, 8 MiB normalized event log, and 1 MiB per stdout line. The additive Rust `CustomRuntime::with_output_limits` constructor accepts `CustomOutputLimits`; this does not introduce new CLI quota flags.

Raw stream bytes count cumulatively. Line quotas include LF/CRLF delimiters; normalized log quotas include the appended newline. Each job/task log starts fresh. Exact limits are allowed; exceeding a limit fails execution and terminates owned processes. Stderr remains binary-safe and is checked even after stdout closes. A worker's final message cannot override a later overflow.

## Verified local checkpoint

The final integrated T7/T4b source passed 305 Rust tests (zero failed/ignored), all 15 Rust integration-test files, and 92 Python tests across 13 executed test files. Workspace formatting, strict all-target Clippy and the independent final source review passed.

The rebuilt CLI snapshot has SHA-256 `633d1a5e5e317fac90f49066aec2970ee11673b0e62faec88f58dc5c414d3f4f`. Its three-requirement journey rejected one unmet requirement and accepted bounded repair against unchanged inputs and the exact evaluated Git tree.

The same binary ran a real coding job on Beyond's existing batching bug. Hermes Agent used `gpt-5.6-terra` via the `openai-codex` subscription route through Ghost's custom-worker protocol. Eight criterion checks, five independent behavioral checks and five Node regression tests passed. The original project stayed unchanged; the retained clean candidate commit is `2eaeec9fea5052b1b9047793a62bf2dfd4d0dc31`, with tree `b9d91e53317bae92ade88f19314a88c29a806515`. This proves the scoped batching utility repair, not the whole Expo application or arbitrary-project correctness.

Git repositories using SHA-1 object IDs are the supported contract scope. SHA-256-format repository compatibility remains optional future work. These are local execution results, not a claim of passing hosted CI, a release or deployment.

## Trust boundary

Workers, commands, repositories and Git hooks are operator-trusted host code. Git worktrees and process guards are not security sandboxes. The binding is to Git-tracked candidate contents and the frozen declared checking policy; it is not cryptographic attestation of execution history or protection from a malicious worker with host access. External evaluator programs remain trusted inputs. Strong isolation and tamper-resistant evaluation belong to a later plan gate.
