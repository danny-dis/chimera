# Ghost Factory — Architecture Decisions

## Decision 001 — Ghost Factory is the canonical software factory
Ghost Factory is the reusable software-production engine for the ecosystem. It is intended to build and maintain arbitrary software and can eventually build ATHENA, ARGUS and other projects.

## Decision 002 — Dark Factory is a profile/subset of Ghost Factory
Dark Factory is not a second independent factory. It is an ATHENA-specific deployment/profile of Ghost Factory with additional governance, memory, security, protocols and ecosystem integrations.

## Decision 003 — Factory over agent
The system is deliberately designed as a factory rather than a single autonomous coding agent. A collection of specialized workers is coordinated by deterministic factory infrastructure.

## Decision 004 — Deterministic-first orchestration
Use deterministic mechanisms for state, dependencies, capabilities, routing constraints, policy, scheduling, resource allocation, checkpoints and validation whenever they are sufficient. LLM reasoning is reserved for ambiguous/high-value reasoning tasks.

## Decision 005 — Convergent execution
A run is successful only when evidence shows that the desired state has been reached. The factory must be able to detect gaps, repair them, retest and iterate.

## Decision 006 — Independent verification
The producer of a change must not be the only authority deciding that the change is correct. Verification should use independent workers, deterministic checks and hidden/adversarial tests where appropriate.

## Decision 007 — Repository intelligence is first-class
Before major changes, the factory constructs a structured model of the repository and continuously updates it. Context selection is a subsystem, not a prompt-writing trick.

## Decision 008 — Specification is executable infrastructure
Requirements, acceptance criteria, architecture decisions and tasks are durable artifacts. Implementation, tests and evidence should be traceable back to them.

## Decision 009 — Isolation by default
Meaningful execution occurs in isolated workspaces/worktrees, with stronger sandboxing for risky operations. Parallel workers must not corrupt each other's state.

## Decision 010 — External projects are compositional sources
The factory should borrow ideas, adapters and code selectively from upstream projects. It must avoid turning the core into a tangled aggregation of unrelated repositories.

## Decision 011 — Polyglot by design
Ghost Factory is not restricted to one application language. The core may use a systems language while the factory can build, test and maintain software in many languages.

## Decision 012 — Long-running maintenance is part of the product
Ghost Factory must not stop at initial code generation. Dependency updates, regressions, security issues, test failures, migrations, performance improvements and product evolution are part of the lifecycle.

## Decision 013 — Human governance is explicit
Human approval, escalation, risk budgets and policy gates are first-class controls. Autonomy is configurable rather than binary.

## Decision 014 — Evidence is a product artifact
Every substantial factory run should retain enough provenance to explain what was requested, what was changed, which workers acted, which tools ran, what was tested and why the result was accepted.

## Decision 015 — Build the kernel before the factory surface
Implementation should proceed from stable contracts and state models outward: kernel -> execution -> repository intelligence/specification -> graph/convergence -> verification -> memory/optimization -> adapters/control plane -> profiles.

## Decision 016 — Workflow IR is canonical; DOT is an interchange format
Ghost Factory adopts Attractor's strongest principle that workflows are explicit graph artifacts, but does not make Graphviz DOT the permanent internal representation. A typed, versioned Factory Workflow IR is canonical. DOT is supported for authoring, visualization, import/export and interoperability.

## Decision 017 — Workflow compiler is a first-class subsystem
Ghost Factory does not merely execute authored workflows. It compiles intent, requirements, policy, risk, capabilities and repository state into an executable graph. Compiler passes may insert verification, evidence, resource, governance, rollback and holdout stages automatically.

## Decision 018 — The factory operates on two connected graphs
The Factory Workflow Graph describes how production work is executed. The Software World Model describes the software itself: features, modules, APIs, services, databases, tests, infrastructure, dependencies and relationships. Workflow nodes must be linkable to affected software entities so impact analysis can influence planning and verification.

## Decision 019 — Runtime graph mutation is controlled and auditable
Brownfield discovery and execution may reveal work that was not known during initial planning. The factory may expand or transform the workflow dynamically, but every mutation must be versioned, attributable, policy-checked and recorded in a Workflow Mutation Ledger. Runtime discovery cannot silently weaken the BuildContract.

## Decision 020 — Retry is not the recovery strategy
Bounded retry is only one recovery action. Failure handling must classify the failure and may select retry/backoff, context recompilation, environment repair, worker/model replacement, task decomposition, architecture revision, rollback, strategy rotation or escalation.

## Decision 021 — Event stream is a durable execution protocol
Attractor's event-stream separation is promoted to a core Ghost Factory protocol. Typed lifecycle events feed UI/control-plane consumers, evidence lineage, debugging, replay/reconciliation and factory analytics. Presentation layers must not own execution state.

## Decision 022 — Context fidelity is adaptive
Workers receive compiled task context rather than indiscriminate repository dumps. Context fidelity may vary from minimal to full/reconstructed based on task risk, complexity, worker capability, budget and failure history.

## Decision 023 — DMR-X owns model/worker routing
Ghost Factory adopts Attractor's provider abstraction and model-policy ideas but does not create a competing routing layer. Workflows request capabilities and constraints; DMR-X selects eligible models, agents, deterministic tools and runtime workers.

## Decision 024 — Acceptance is stronger than pipeline completion
A graph reaching its exit node is not sufficient evidence of correctness. Required goals compile into an Acceptance Contract linked to the BuildContract and Acceptance Criteria Tree. Independent verification must satisfy the contract before the factory may declare success.

## Decision 025 — Ghost Factory has its own conformance benchmark
AttractorBench's deterministic, tiered, language-agnostic conformance methodology is adopted as a pattern for benchmarking Ghost Factory itself. Factory benchmarks must test kernel, worker, graph, repository, specification, verification, convergence and maintenance capabilities while tracking quality, cost, latency, intervention and variance.

## Decision 026 — Stagnation is a first-class failure state
The factory must detect repeated failures, oscillating patches, no meaningful improvement, retry storms and diminishing returns. Stagnation triggers strategy rotation, stronger workers, rollback, clarification or escalation rather than blind repetition.

## Decision 027 — Supervisor loops are deterministic-first
Long-running worker supervision should be implemented primarily as a state machine enforcing budgets, lifecycle, steering, cancellation, checkpointing and reconciliation. LLM reasoning is optional and invoked only where observation alone cannot resolve the situation.

## Decision 028 — Review is a factory capability, not the factory
AI code review is a first-class verification capability inside Ghost Factory. The factory must not be reduced to a PR-review product or depend on any single reviewer/vendor.

## Decision 029 — Reviewer providers are replaceable
CodeRabbit, PR-Agent, Kodus, Greptile, OpenHands-based reviewers and future systems are capability providers. Ghost Factory owns the review job, profile, finding, evidence, lineage and acceptance contracts.

## Decision 030 — Evidence-backed review findings
AI review findings must be normalized and, for high-severity acceptance decisions, supported by reproducible or independently corroborated evidence where practical. Reviewer prose alone is insufficient authority for critical acceptance decisions.

## Decision 031 — Finding fusion before acceptance
Multiple deterministic and AI reviewers may identify overlapping issues. Ghost Factory will fuse and deduplicate findings while preserving source provenance and reviewer independence. Deterministic high-confidence findings retain their authority; weak model agreement does not automatically create a blocker.

## Decision 032 — Review participates in convergence
Review findings may create bounded repair work, but every repair must return through independent verification and acceptance. A reviewer cannot certify its own repair merely because its previous comment disappeared.

## Decision 033 — dmr-X routes review work
Reviewer/model selection is an optimization/routing concern. dmr-X may select deterministic tools, local models, external providers or multiple independent reviewers based on risk, repository context, cost, latency, privacy and task characteristics.

## Decision 034 — OpenHands is a worker substrate, not the factory
OpenHands and similar coding-agent runtimes should plug into `agent-runtime`. They provide execution capabilities; Ghost Factory remains responsible for orchestration, verification, evidence, convergence, governance and acceptance.

## Decision 035 — Licensing/provenance are architecture concerns
External code may be incorporated only when its license is compatible and its provenance is recorded. Hosted proprietary systems may be benchmarked or accessed through adapters without being treated as source dependencies. Enterprise-licensed upstream code must not be copied without authorization.
