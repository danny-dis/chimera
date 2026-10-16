# Factory bounded parallel execution

Base: main / 903f7eb. Scope: Factory only. Implementation initially excluded commits; the subsequent user request "Commit all done work" authorizes local closeout commits. Push, installation, profile changes and new hosted inference remain unauthorized. Preserve tasks/todo.md and the unrelated Research plan.

## Contract

- Existing execute/step and RunOptions stay compatible and serial by default.
- New execute_with_limit/step_with_limit accept 1..=2 workers. CLI --max-workers defaults to 1. With two workers, --step checkpoints one ready wave (at most two nodes). Parallel execution policy is frozen in the workflow contract; do not resume that workflow through the weaker serial policy.
- Only durable Accepted prerequisites admit work. Wave members start from the same immutable accepted head, using the existing slice runner's isolated worktrees and bounded runtime. Drain both before any integration; integrate in declaration order, not completion order.
- Reject intersecting ownership (case-insensitive conservatively, including directory/file ancestor collisions) among admitted wave members before dispatch. No automatic conflict resolution.
- Persist every Running attempt, then one unresolved marker containing ALL wave attempts before dispatch. Release only when every exact attempt is durably concluded, or explicit contained-effects abort. Legacy single-attempt markers remain readable. Interrupted or uncertain effects block replay and alternate state roots.
- Individually qualify each candidate's parent, ownership and exact-tree evidence. Integration occurs in a fresh retained worktree, never by editing an accepted checkpoint or advancing the input branch.
- For each integrated candidate, independently rerun the criterion and regression commands of all accepted nodes plus that candidate on the exact combined tree. Publish new exact-tree evidence and atomically advance all accepted node references only after complete success. Keep original worker and integration provenance/evidence.
- Known conflicts/regressions fail without advancing the canonical artifact. Execution/IO uncertainty stays Unknown. No downstream/final dispatch after any failed/unknown wave member. Successful independently qualified siblings may be retained; no silent retries.
- Whole-app acceptance, unchanged inputs, retained evidence and accepted-resume no-replay remain required. Trusted local execution is NOT hostile-code isolation, resource auto-detection, distributed scheduling or real-model qualification.

## Verification

1. Refresh/disambiguate GitNexus; run upstream impact before changing existing symbols and report risk.
2. Add focused tests for true overlap with a barrier, separate workspaces/shared starting head, concurrency cap, deterministic integration, accepted dependency join, overlapping ownership zero dispatch, combined-code regression, failure sibling drain/no downstream, dropped parallel attempt Unknown and stale marker release prevention, checkpoint/resume and missing integrated evidence.
3. Execute focused engine tests; keep original assertions unchanged. Review before broad builds. Run CLI argument acceptance.
4. Freeze the built CLI and execute a parallel task-tracker app fixture with proven overlapping independent builders, API/browser/persistence/restart checks and stop/resume. Label deterministic fixture versus real inference honestly. No hosted-model substitution.
5. Run consuming engine/CLI tests, formatting, strict Clippy and workspace verification as justified on frozen sources; reconcile receipts and preserve failures. One Cargo queue and the proven GNU toolchain/cache.
6. Update WORKFLOW-EXECUTION.md and FACTORY-HANDOFF.md with runnable commands, exact receipts and remaining gates. Implementation originally left changes uncommitted; the subsequent closeout request authorizes a reviewed local checkpoint while explicitly distinguishing completed scoped checks from the running broad queue. No push.

## Acceptance boundary

Complete: working bounded concurrent builder + serialized requalification integration and independently exercised app. Separate pending gates: actual local inference, real-model parallel generation, automatic conflict repair/reconciliation, automatic planning, resource-aware admission and deployment.
