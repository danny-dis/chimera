# Ghost Factory — Implementation Roadmap
**Status:** Research-informed implementation sequence — 2026-09-15
The factory is built from the inside out: durable contracts first, then execution, then verification, then autonomy. Upstream projects are sources of proven mechanisms, not dependencies that are blindly merged.
See [`UPSTREAM-DEEP-RESEARCH-2026-09-15.md`](UPSTREAM-DEEP-RESEARCH-2026-09-15.md) for the research record.

## Phase 1 — Architectural and conformance baseline
- Preserve the Rust workspace/scaffold.
- Freeze core domain contracts and versioning rules.
- Establish CI, formatting, linting, unit/integration tests.
- Define event schema and evidence schema.
- Define BuildContract/Seed and acceptance-tree schemas.
- Define governance perimeter and protected-path semantics.
- Define benchmark harness and deterministic fixture conventions.
**Exit:** a small deterministic kernel can create, validate, persist and replay a run contract without an LLM.

## Phase 2 — Factory kernel and durable lineage
Implement:
- job/run/generation identity;
- BuildContract/Seed;
- acceptance criteria tree;
- state machines and legal transitions;
- lifecycle events;
- checkpoints;
- artifacts and provenance;
- policies and capabilities;
- budgets and quotas;
- cancellation;
- retries/backoff;
- failure taxonomy;
- append-only/event-sourced lineage;
- restart/replay semantics.
**Borrow:** Ouroboros Ledger/Seed concepts + Symphony durable coordination discipline.
**Exit:** worker processes can disappear and the factory can reconstruct run truth.

## Phase 3 — Execution substrate and worker abstraction
Implement isolated execution:
- Git worktrees;
- disposable containers;
- command execution;
- resource/time budgets;
- worker sessions;
- capability/tool permissions;
- secret brokering;
- cancellation/cleanup;
- artifact collection;
- worker adapters.
Support replaceable runtimes such as OpenHands-style workers, Codex/Claude/OpenCode-style CLIs and lightweight local workers.
**Exit:** one task can execute in an isolated workspace through a stable runtime contract independent of model/provider.

## Phase 4 — Deterministic scheduler and supervisor
Implement Symphony-derived orchestration:
- normalized work items;
- eligibility evaluation;
- deterministic priority;
- bounded concurrency;
- per-node/per-run budgets;
- queue fairness;
- in-flight-first scheduling policy;
- retry/backoff;
- rate/flood protection;
- cancellation on source-of-truth state changes;
- reconciliation;
- restart recovery;
- worker heartbeats/timeouts;
- resource accounting.
LLMs must not decide what work exists when deterministic state can answer it.
**Exit:** factory can run unattended for long periods without losing or duplicating work.

## Phase 5 — Repository intelligence and Software World Model
Build incremental repository understanding:
- language/framework detection;
- file/module inventory;
- symbol/reference graph;
- dependency graph;
- API/interface graph;
- database/schema map;
- test/coverage map;
- build/deployment map;
- configuration/environment map;
- Git history signals;
- architecture hypotheses + confidence;
- ownership/responsibility map;
- risk/hotspot detection;
- impact analysis;
- context compilation.
Maintain a distinct **Software World Model** linked to, but not merged with, the Workflow Graph.
**Exit:** workers receive targeted, reproducible context instead of repository-wide prompt dumps.

## Phase 6 — Specification and ambiguity engine
Implement Ouroboros-derived specification machinery:
- requirement extraction;
- Socratic clarification;
- ambiguity scoring;
- contradiction detection;
- ontology/domain model;
- BuildContract/Seed generation;
- acceptance criteria tree;
- architecture decisions;
- task decomposition;
- dependency-aware task graph;
- spec-to-code/test/evidence traceability;
- protected intent versioning.
**Exit:** no high-risk build begins without an inspectable intent contract and uncertainty decision.

## Phase 7 — Factory Workflow IR, compiler and graph runtime
Build Attractor-derived graph machinery:
- typed versioned Workflow IR;
- sequential/parallel execution;
- conditional routing;
- goal/acceptance gates;
- bounded retries;
- timeouts;
- checkpoints;
- human/policy gates;
- resource-aware scheduling;
- dynamic graph expansion;
- event stream;
- graph linting;
- capability requirements;
- evidence/holdout obligations;
- rollback requirements;
- Software World Model references.
Compiler passes should be able to inject mandatory security, evidence, holdout, resource, governance and rollback nodes.
**Exit:** unsafe/incomplete workflows fail compilation before execution.
### Phase 6A — Review Fabric MVP
Before optimizing AI review UX, establish the factory-level contracts:
1. `ReviewJob` and `ReviewRun` lifecycle.
2. `ReviewProfile` policy/configuration.
3. `Reviewer` adapter contract.
4. `Finding` and `EvidenceRef` schemas.
5. Finding severity/confidence normalization.
6. Review lineage across commits.
7. Deterministic analyzer adapters.
8. One model-agnostic AI reviewer adapter.
9. Independent acceptance gate.
10. Bounded review -> repair -> re-test -> re-review convergence.
### Phase 6B — Reviewer ecosystem
Add replaceable adapters/reference integrations:
- OpenHands worker adapter.
- PR-Agent reference adapter.
- Kodus reference/adapter where licensing permits.
- optional CodeRabbit benchmark/adapter.
- optional Greptile benchmark/adapter.
- Semgrep/Sonar-style deterministic verification adapters.
### Phase 6C — Advanced verification
Add:
- holdout test generation and isolation;
- adversarial review;
- cross-reviewer corroboration;
- finding deduplication and semantic clustering;
- review-specific security policies;
- repository-aware review context compilation;
- review memory and false-positive learning;
- dmr-X reviewer/model routing;
- evidence quality scoring.

## Phase 8 — Capability/skill registry
Implement Cole Skills-derived JIT capability loading:
- compact skill index;
- task/risk matching;
- versioned procedures;
- permission declarations;
- context-size limits;
- compatibility constraints;
- evidence expectations;
- repository priming;
- planning;
- implementation;
- validation;
- review;
- worktree/hooks;
- drift detection;
- process retrospectives;
- factory bootstrapping/evolution.
**Exit:** workers load only the procedures required for their current task.

## Phase 9 — Independent verification and holdouts
Implement Cole + Ouroboros verification model:
### Stage A — mechanical
- build;
- formatting/lint;
- type checking;
- unit/integration/e2e tests;
- static/security checks;
- dependency/license checks.
### Stage B — semantic
- specification coverage;
- behavioral validation;
- architecture/invariant checks;
- browser/visual checks where applicable.
### Stage C — adversarial/expensive
- hidden holdouts;
- mutation/adversarial tests;
- independent reviewer(s);
- consensus for high-risk changes;
- human/ATHENA escalation.
Validator context must be independent from builder intent when leakage creates gaming risk.
**Exit:** builder success claims are never sufficient for acceptance.

## Phase 10 — Evidence and acceptance
Implement a machine-readable evidence bundle:
- contract/Seed identity;
- graph/version;
- repository snapshot;
- changed artifacts;
- commands and raw results;
- test results;
- holdout results;
- security/policy verdicts;
- screenshots/traces;
- cost/latency/resource metrics;
- validator verdict;
- deployment/rollback state;
- provenance and lineage.
**Exit:** ATHENA, humans and external systems can decide acceptance from evidence rather than agent prose.

## Review benchmark gate
Before treating the review fabric as production-grade, benchmark the same repository changes against multiple providers and deterministic analyzers. Track:
- actionable precision
- seeded-defect recall
- false positives
- severity calibration
- evidence quality
- time to useful finding
- repair convergence time
- regression rate
- token/model cost
- latency
- reviewer agreement/independence
- percentage of changes accepted without routine human diff review
The goal is not to maximize comment count. The goal is correct acceptance decisions with auditable evidence.

## Phase 11 — Convergence, resilience and evolution
Implement Ouroboros-derived adaptive recovery:
- desired-vs-actual gap analysis;
- failure classification;
- repair loops;
- strategy rotation;
- lateral personas/capabilities: researcher, simplifier, architect, contrarian, debugger;
- stagnation detection;
- oscillation detection;
- repeated-failure detection;
- diminishing-return detection;
- budget exhaustion;
- rollback;
- escalation;
- successor-generation creation.
**Hard rule:** evolution can change implementation strategy, not weaken protected acceptance/governance.
**Exit:** the factory changes strategy when stuck rather than repeating the same agent loop.

## Phase 12 — DMR-X routing and optimization
Integrate DMR-X as the capability-routing substrate:
- model/provider selection;
- worker/runtime selection;
- deterministic-tool preference;
- cost/latency/resource constraints;
- multimodal/specialist routing;
- quota management;
- fallback/retry;
- escalation/downgrade;
- performance history.
Ghost Factory requests capabilities and constraints; DMR-X selects eligible implementations.
**Exit:** no factory workflow is hard-wired to one model, vendor or coding-agent runtime.

## Phase 13 — Continuous maintenance and regression factory
Implement scheduled and event-triggered maintenance:
- dependency drift;
- security drift;
- CI/build drift;
- test regressions;
- runtime/production observations;
- browser regression journeys;
- performance regressions;
- automatic issue/work-item creation;
- triage and priority;
- repair;
- independent validation;
- rollback.
Use the Cole pattern: observation can create work that re-enters the same factory loop.
**Exit:** Ghost Factory can maintain software after initial delivery, not merely build it once.

## Phase 14 — Control plane and integrations
Expose:
- CLI;
- REST/API;
- MCP;
- streaming event protocol;
- UI/control dashboard;
- GitHub and other Git providers;
- issue trackers;
- CI/CD;
- browser;
- artifact stores;
- external agent runtimes;
- review-provider adapters;
- ATHENA/Dark Factory adapter.
Keep execution state in the factory, not in a UI.

## Phase 15 — Factory conformance benchmark
Build a language-agnostic benchmark inspired by AttractorBench:
- deterministic mock providers/services;
- pinned specifications;
- granular Definition-of-Done checks;
- weighted scoring;
- cost/token accounting;
- wall-time accounting;
- variance/repeatability measurement;
- worker/model/environment version pinning;
- regression thresholds.
Benchmark Ghost Factory at kernel, runtime, graph, repository, spec-to-code, brownfield, verification, maintenance and self-build levels.

## Phase 16 — Profiles
### General Factory
Universal software production for applications, SaaS, libraries, services, platforms, migrations, forks and legacy systems.
### Dark Factory
An ATHENA-specific profile/subset with stronger autonomy, governance, memory, security, observability and ecosystem integration.
The Dark Factory must reuse Ghost Factory machinery rather than becoming a second implementation.

## Phase 17 — Self-hosting and factory evolution
Use Ghost Factory to build and improve increasingly large portions of itself.
Self-modification rules:
- same BuildContract discipline;
- same governance perimeter;
- same independent validation;
- same holdouts where applicable;
- same evidence requirements;
- same rollback/recovery;
- benchmark before/after;
- no self-modification may silently weaken factory acceptance/governance.

## Success criteria
Ghost Factory is successful when it can take a high-level objective and reliably progress from discovery/specification through implementation, verification, integration, deployment and long-term maintenance with bounded human involvement.
The ultimate product target is **Level 5**: humans/ATHENA govern intent, policy, resources and acceptance while the factory handles routine software production. The system must remain safe and useful at Levels 3 and 4 while climbing toward Level 5.
