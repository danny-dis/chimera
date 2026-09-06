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
