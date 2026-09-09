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

## Decision 016 — Review is a factory capability, not the factory

AI code review is a first-class verification capability inside Ghost Factory. The factory must not be reduced to a PR-review product or depend on any single reviewer/vendor.

## Decision 017 — Reviewer providers are replaceable

CodeRabbit, PR-Agent, Kodus, Greptile, OpenHands-based reviewers and future systems are capability providers. Ghost Factory owns the review job, profile, finding, evidence, lineage and acceptance contracts.

## Decision 018 — Evidence-backed review findings

AI review findings must be normalized and, for high-severity acceptance decisions, supported by reproducible or independently corroborated evidence where practical. Reviewer prose alone is insufficient authority for critical acceptance decisions.

## Decision 019 — Finding fusion before acceptance

Multiple deterministic and AI reviewers may identify overlapping issues. Ghost Factory will fuse and deduplicate findings while preserving source provenance and reviewer independence. Deterministic high-confidence findings retain their authority; weak model agreement does not automatically create a blocker.

## Decision 020 — Review participates in convergence

Review findings may create bounded repair work, but every repair must return through independent verification and acceptance. A reviewer cannot certify its own repair merely because its previous comment disappeared.

## Decision 021 — dmr-X routes review work

Reviewer/model selection is an optimization/routing concern. dmr-X may select deterministic tools, local models, external providers or multiple independent reviewers based on risk, repository context, cost, latency, privacy and task characteristics.

## Decision 022 — OpenHands is a worker substrate, not the factory

OpenHands and similar coding-agent runtimes should plug into `agent-runtime`. They provide execution capabilities; Ghost Factory remains responsible for orchestration, verification, evidence, convergence, governance and acceptance.

## Decision 023 — Licensing/provenance are architecture concerns

External code may be incorporated only when its license is compatible and its provenance is recorded. Hosted proprietary systems may be benchmarked or accessed through adapters without being treated as source dependencies. Enterprise-licensed upstream code must not be copied without authorization.
