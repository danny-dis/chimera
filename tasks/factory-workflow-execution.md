# Factory workflow continuation

Scope: Factory only, base dd29cde plus the accepted F1–F4 snapshot-fencing patch. Preserve Research/REE, worker lanes, unrelated plans and tasks/todo.md edits. The user authorized local commits and handoff on 2026-10-16; no push/deployment, installs, profile changes or paid inference fallback is authorized by that closeout request.

## Acceptance contract

Extend the canonical Rust slice runner, not the unsupported Python BUILD backend. A JSON app plan contains dependency-validated node IDs, immutable spec/check-plan bytes, per-node verification commands and file ownership, plus a whole-artifact command. The operator approves this bounded contract; automatic trustworthy requirement decomposition is not claimed.

1. Validate the complete graph and all spec/check plans before starting a worker. Pure deterministic frontier requires persisted Accepted outcomes for every prerequisite; Failed/Unknown/Running/missing prerequisites never qualify.
2. Hold an OS-owned workflow execution lock across execution. Persist a unique attempt ID and Running snapshot before invoking the canonical slice runner. Interrupted attempts become Unknown and block further execution; no replay or synthetic success. Resume only at durable accepted checkpoints. An explicit abort closes an unresolved workflow without accepting its output.
3. Serial integration: each node starts from the last accepted clean candidate commit. Capture and validate the next commit's parent, tree, ownership and acceptance report before making it canonical in the durable workflow state. Original repository branch is never advanced; final artifact is an explicit retained candidate worktree/commit.
4. Freeze specs and criterion check plans, preserve their bytes in state and reject drift on resume. Recheck candidate commit/cleanliness and contract before/after final verification. Whole-app success is separate from per-node success. Record actual bounded stdout/stderr and failures.
5. Add an explicit trusted-local CLI command using the existing custom runtime bridge. No discovered CLI is automatically dispatched. Process supervision is not sandboxing; hosted/paid/offline capability must not be conflated.
6. Exercise a small persistence-backed task-tracking app through real boot/API/restart checks and, if available, browser UI interaction. Seed an implementation defect and prove bounded repair; reconstruct from the accepted commit and rerun acceptance. Label deterministic fixture orchestration separately from real-model generation.

## Sequence and evidence

Tracer bullet: two dependent real slice executions must carry accepted first-node bytes into the second candidate; re-opening completed state must invoke no workers. Then negative tests for graph validation, failed branch/join, interrupted attempt, changed contract, ownership, final failure and mutation. Evidence is append-only under `.agent-work/factory-recovery/workflow-*`; use the installed Windows GNU toolchain and one Factory Cargo queue.

GitNexus: run_controlled has HIGH upstream impact (2 direct callers, 4 flows, 2 modules). Keep it unchanged; add a consumer. CLI main/Commands impact is LOW (no upstream callers indexed). New modules are not indexed until refresh. Source review and strict lint precede expensive final acceptance. No accepted claim based on a start notification.

## Open boundaries

The existing API job scheduler remains a single-job interface with conservative orphan failure. Workflow attempt records do not retrofit distributed leases into it. No strict atomic cancellation-versus-OS-spawn transaction, hostile evaluator protection, power-loss guarantee, PR automation, deployments or arbitrary-app autonomy is claimed. These need separate acceptance and cannot be erased by a passing app fixture.

## Results

Implemented: serial dependency execution through the existing slice runner; immutable contracts; durable attempt/checkpoint ownership; fail-closed Unknown outcomes; explicit operator abort; CLI run/status/abort with trusted-local consent; final whole-artifact acceptance. The original branch is preserved. The four review regressions were reproduced and fixed; the follow-up static review returned PASS.

Completed current-source checks:
- `workflow-all-green-v2.json`: 14 workflow tests passed across four integration targets.
- `workflow-cli-green-v2.json`: two CLI tests passed.
- `workflow-clippy-v2.json`: strict engine/CLI all-target Clippy passed.
- `workflow-format-final-v1.json` and `workflow-build-final-v1.json`: formatting and CLI build passed.
- `workflow-python-final-v1.json`: 92 Python tests passed.
- `workflow-app-final-v1.json`: deterministic storage/API/UI, seeded failure/repair, checkpoint resume, exact-commit reconstruction, real HTTP/browser/process-restart acceptance passed.
- `.agent-work/workflow-real/app-v1/receipt.json`: the separate live Hermes app build passed independent API/browser/restart checks. This used hosted inference, not a local/offline model. Accepted artifact commit: `b9cd59b334e2afbd2b694079a381ec98bf289396` in the disposable proof repository, not Factory main.
- `workflow-crash-v2/receipt.json`: independent controller termination, owned-child exit, restart-to-Unknown, cross-state fence, no redispatch, explicit abort acknowledgement, no synthetic acceptance and unchanged origin branch passed. The v1 crash-harness assertion failed only because Windows wrote CRLF; v2 compares lines without assuming LF. No runtime fix was needed.
- `workflow-workspace-final-v1.json`: full workspace suite completed with 356 Rust tests passed, zero failed/ignored. This includes the focused tests above; do not add their counts again.
- `workflow-workspace-clippy-final-v1.json`: strict workspace/all-target Clippy passed with warnings denied. Test/lint receipts both record exit zero and unchanged source; closeout readback checked current source and log hashes. `workflow-qualification-v1.json` completed PASS with all six stages.

Qualification evidence is retained under `.agent-work/factory-recovery/` unless an alternative path is given above. Stage receipts record actual commands, source identities and log hashes. The earlier `acceptance-final-v2.json` remains historical F1–F4 acceptance, not acceptance of this continuation. The continuation's full-workspace tests and lint are now accepted from the completed `workflow-qualification-v1.json`, superseding earlier pending reports. See `../docs/FACTORY-HANDOFF.md` for remaining product boundaries and resume instructions.
