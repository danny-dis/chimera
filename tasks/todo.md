# Ghost Factory delivery checklist

Plan: `tasks/plan.md`, beginning with the active 2026-10-13 restart strategy. T0–T3 and Checkpoint 0 are verified complete at local main `02beae0`; historical audit sections are retained as history. User authorized restarting implementation using the existing two worker lanes. All original recovery archives remain intact. The user has now authorized committing and pushing Ghost Factory main; paid resources and deployment remain unauthorized.

## Wave 0 — consolidate the built local MVP
- [x] T0: Verify recoverable backups and disposition every inventoried worktree; preserve branch tips, staged/unstaged/untracked files. Owner integrator. No dependencies.
- [x] T1: Freeze and requalify the exact advanced integration snapshot: source-bound full Rust/Python/lint/build/TypeScript and API/worker acceptance. Depends T0.
- [x] T2: Resolve baseline formatting in approved small mechanical batches, without concurrent feature ownership or softened gates. Depends T0.
- [x] T3: Produce one reviewed coherent integration checkpoint; test the committed/exported snapshot after authorized local commit. Depends T1/T2. Push and publication require separate approval.
- [x] Checkpoint 0: All delivered local behavior is in one source-bound artifact, original work preserved, full required local quality gates green. Hosted CI not assumed.

## Wave 1 — safety and accepted throughput

Current verified status: T4a/T4b output quotas, T5 graph validation, T6 immutable criterion/evidence contract and T7 engine acceptance are complete locally. Final integrated source passed 305 Rust tests (zero failed/ignored), 92 Python tests across 13 executed files, formatting, strict Clippy and independent source review. A rebuilt immutable CLI rejected an unmet requirement, accepted bounded repair, and completed the real Beyond batching-bug repair with eight criterion checks, five independent behavioral checks and five Node regression tests. Publication is authorized for this completed work; hosted CI, deployment, research and repository-context drafts remain outside this checkpoint. Evidence and remaining trust boundaries are recorded in `docs/CRITERION-ACCEPTANCE.md` and the current top section of `tasks/plan.md`.

Historical pre-T7 status (superseded): T5 was accepted at `46fde08015f42313124c8c626c66ef38d8e7d0c7`; T4a was accepted at `aeb4b91f31f22e7e66a08f1d3b9d67e102d580c1`. The older T4b permission blocker was resolved by preserved work and final controller verification. Earlier scheduler timeout observations remain recorded without a claimed root-cause fix. Recovery archives and failed attempts remain preserved; the supervisor stayed paused.

Historical supervisor observation (2026-10-13 16:55 EAT, superseded by the current status above): existing T4a and T5 workers were running with initial regressions queued and no task acceptance claimed. Original evidence is retained at Clara `services/ghost-build/20261013-162032/supervisor-20261013-165518.json`.
- [x] T4: Explicit subprocess stdout/stderr/line/log quotas with flood/deadline/cancellation regression coverage. Depends T3.
- [x] T5: Validate missing/duplicate/cyclic dependency graphs and return fail-closed checked execution order; preserve source compatibility. Merged at `46fde080`; scheduler integration remains T9. Depends T3.
- [x] T6: Versioned immutable criterion/evidence contract and negative schema tests. Depends T3.
- [x] T7: Engine acceptance consumes T6 and rejects incomplete/tampered criterion evidence; repairs cannot weaken intent. Depends T6.
- [x] Checkpoint 1: Integrated quotas/workflow/acceptance negative tests pass; at most two disjoint coding workers and one local build queue.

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

## Next delivery overlay — adapters plus discovery

See the current `tasks/plan.md` overlay for acceptance, verification, scope and dependencies. T10c is locally qualified. T10d1's bounded explicit custom-protocol probe is implemented with focused verification; its complete integrated qualification is still pending in the active receipt. Full T10d/T10e and product milestones remain unfinished. Earlier T8–T12 tasks and separate Ghost Research work remain preserved.

- [x] T10c: Bounded deterministic OpenCode/Hermes discovery through PATH/approved locations; resolved path and unqualified adapter hints; version remains null and readiness unprobed. No disk crawl, arbitrary launch or model call. Qualified on Windows GNU: 318 Rust tests, 92 Python tests, fmt, strict Clippy, source review and fresh immutable CLI proof.
- [x] T10c extension: All 16 known coding CLI entries are locally qualified as non-executing inventory, including Claude Code, Codex, Pi, OpenClaw, Cursor and Grok Build alongside OpenCode/Hermes and the other documented entries. Generic `agent` remains ambiguous, editor launchers are excluded, new adapter hints stay null, common home roots and Windows wrapper variants are covered. Final source: 322 Rust tests, all 17 integration targets, 17 discovery/catalog tests; 92 Python tests; fmt, strict Clippy, build, independent source review and immutable CLI proof passed. Twelve entries have specific-name candidates, one is ambiguous, three were not found in searched locations. No installation/dispatch/push; readiness remains T10d.
- [x] T10d1 implementation: Explicit trusted-local `workers probe`; consent and exact executable/arguments, retained challenge workspace, deadline/output caps, typed tool/final evidence and artifact rejection. Ten focused integration tests, 14 admission checks, four process-cleanup cases, fmt, strict Clippy and separate spec/quality source reviews passed. Readiness remains unqualified.
- [ ] T10d1 final integrated qualification: Complete current-source workspace suite, binary build and full Python rerun; use Clara cache `ghost-t7/t10d2-qualification.json`, not a partial log or the earlier failed timing run.
- [ ] T10d: Explicit readiness receipts plus common adapter conformance; start with OpenCode/Hermes; distinguish installed/supported/unprobed/ready/blocked and reject stale identity. T10d1 alone does not complete this. Depends T10c/T10b.
- [ ] T10e: Deterministic policy-bound selection; honor project/user pins, capabilities, cost and readiness; fail closed rather than blind fallback. Depends T10d.
- [ ] Checkpoint D: Same bounded task passes through either qualified OpenCode or Hermes with identical factory acceptance rules.

## Product milestone — spec to a working app

- [ ] A1: One narrow app profile; inspectable immutable contract, complete criterion/check mapping and valid dependency/file-ownership plan; ambiguity rejected/escalated. Depends T6/T7; context uses T10a.
- [ ] A2: Factory-owned multi-slice scheduling and serial integration with safe checkpoints, fencing and final whole-app verification; no manual product stitching. Depends A1/T8/T9 and runtime/context readiness.
- [ ] A3: Build/boot and independently test real UI/API/data/migrations, negative cases and persistence after restart; seeded defect rejected/repaired. Depends A2/T7; untrusted execution requires T11.
- [ ] A4: Repeatable clean-input/clean-environment artifact and measured outcomes; deployment/rollback separately approved under T11/T12. Depends A3 and applicable operational gates.
- [ ] Checkpoint A: A small persistence-backed task-tracking app exits the full Ghost-managed journey as runnable software with source-bound evidence. Not arbitrary-app or unattended production certification.

## Product milestone — sustained PR backlog handling

- [ ] P1: Durable paginated PR intake, head-bound identity, event deduplication/reconciliation, allowlisted repos and bounded rate-limit recovery. Depends T8/canonical store; untrusted execution requires T11.
- [ ] P2: Independent review → bounded repair → current-head/base CI → authorized merge-or-close with external readback and unknown-write reconciliation. Depends P1/T7/T9/T11 and applicable T12 approvals.
- [ ] P3: Proposed 10 → 25 → 100 backlog benchmarks, followed by separately authorized real pilot/soak; measure acceptance, regressions, escalations, retries, cost and throughput. Depends P2/measured capacity. Simulated work items are not real merged PRs.
- [ ] Checkpoint P: Proven small-batch lifecycle and then sustained measured backlog processing. No claimed hundreds-per-day rate or hundreds of simultaneous workers; retain two coding workers/one build queue until evidence supports expansion.

The original overlay was planning only; subsequent authorization covered T10c inventory, T10d1 implementation with deterministic worker fixtures, bounded review/documentation subagents and local commits. It does not authorize installation, new live-model readiness probes, paid resources, push or deployment. Prioritize T8/T9/T10a and one app journey after the small discovery/qualification cards; more adapters and research/dashboard expansion do not substitute for integration and product acceptance.

## Standing acceptance rules
- [ ] Every implementation task has exact base SHA, exclusive writable files, versioned shared contracts, acceptance criteria and expected test-file manifest.
- [ ] Repository-correct upstream impact analysis before symbols; warn on HIGH/CRITICAL. Change-scope verification before authorized commits.
- [ ] Exact client/provider/model real-tool readiness established before worker launch; no unauthorized paid fallback.
- [ ] Final consuming build/tests run after final integration edit; source and immutable binary hashes bind acceptance probes.
- [ ] One Cargo build/link/test pipeline, initially CARGO_BUILD_JOBS=1. Never overlap worktrees on unqualified shared binaries.
- [ ] Preserve user apps/services and work; explicit approval for paid resources, external publication or deletion.
