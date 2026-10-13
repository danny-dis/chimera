# Ghost Factory delivery checklist

Plan: `tasks/plan.md`. These are future execution tasks, not work completed by this status/planning audit. Existing `.hermes` plans and all dirty worktrees remain intact. No source implementation, commit, push, spend, deployment or worktree cleanup was performed by this planning pass.

## Wave 0 — consolidate the built local MVP
- [x] T0: Verify recoverable backups and disposition every inventoried worktree; preserve branch tips, staged/unstaged/untracked files. Owner integrator. No dependencies.
- [x] T1: Freeze and requalify the exact advanced integration snapshot: source-bound full Rust/Python/lint/build/TypeScript and API/worker acceptance. Depends T0.
- [x] T2: Resolve baseline formatting in approved small mechanical batches, without concurrent feature ownership or softened gates. Depends T0.
- [ ] T3: Produce one reviewed coherent integration checkpoint; test the committed/exported snapshot after authorized local commit. Depends T1/T2. Push and publication require separate approval.
- [ ] Checkpoint 0: All delivered local behavior is in one source-bound artifact, original work preserved, full required local quality gates green. Hosted CI not assumed.

## Wave 1 — safety and accepted throughput
- [ ] T4: Explicit subprocess stdout/stderr/line/log quotas with flood/deadline/cancellation regression coverage. Depends T3.
- [ ] T5: Validate missing/duplicate/cyclic dependency graphs before spawning; preserve source compatibility. Depends T3.
- [ ] T6: Versioned immutable criterion/evidence contract and negative schema tests. Depends T3.
- [ ] T7: Engine acceptance consumes T6 and rejects incomplete/tampered criterion evidence; repairs cannot weaken intent. Depends T6.
- [ ] Checkpoint 1: Integrated quotas/workflow/acceptance negative tests pass; at most two disjoint coding workers and one local build queue.

## Wave 2 — resumable execution and real project tasks
- [ ] T8: Ownership/fencing/checkpoint/unknown-effect policy and canonical-store contract tests. Depends T3 and stable policy contract.
- [ ] T9: Dependency-ready, resource-aware admission and safe checkpoint recovery; fault/lease/duplicate/cancel tests. Depends T5/T8.
- [ ] T10a: Bounded manifest/test/protected-path repository context with reproducible fixture receipts. Depends T3.
- [ ] T10b: One second eligible worker adapter passes the same conformance and real CLI test; only approved/free/subscription routes. Depends stable runtime contracts and readiness probe.
- [ ] Checkpoint 2: Representative brownfield journeys pass; record accepted throughput, memory, queue time, retries and conflicts before scaling above two coding workers.

## Wave 3 — isolated operation and approved delivery
- [ ] T11a: Discover and qualify supported isolated backend, capacity, permissions and costs; no assumed Docker/WSL/remote availability.
- [ ] T11b: Implement isolated worker/evaluator boundary in small scoped cards after T11a.
- [ ] T11c: Secret/filesystem/egress/holdout/adversarial conformance demonstrates actual enforcement.
- [ ] T12a: Authorized GitHub push plus real Linux/Windows CI gate verification; zero current runs is not CI success.
- [ ] T12b: Clean-environment source-bound package/release qualification.
- [ ] T12c: Commit/artifact-bound approval, separately authorized publication and rollback journey.
- [ ] T12d: Observation-to-repair and extended bounded unattended fault benchmark.
- [ ] Final checkpoint: Only measured, independently accepted low-risk profiles graduate to unattended operation. Wider dashboard/research/evolution capabilities remain separately scoped.

## Standing acceptance rules
- [ ] Every implementation task has exact base SHA, exclusive writable files, versioned shared contracts, acceptance criteria and expected test-file manifest.
- [ ] Repository-correct upstream impact analysis before symbols; warn on HIGH/CRITICAL. Change-scope verification before authorized commits.
- [ ] Exact client/provider/model real-tool readiness established before worker launch; no unauthorized paid fallback.
- [ ] Final consuming build/tests run after final integration edit; source and immutable binary hashes bind acceptance probes.
- [ ] One Cargo build/link/test pipeline, initially CARGO_BUILD_JOBS=1. Never overlap worktrees on unqualified shared binaries.
- [ ] Preserve user apps/services and work; explicit approval for paid resources, external publication or deletion.
