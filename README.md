# Ghost Factory

**Ghost Factory** is the universal, polyglot software-engineering factory for the user's software ecosystem. It builds, forks, understands, transforms, verifies, deploys, maintains, repairs and continuously improves software across languages, platforms and repositories.

It is designed to build anything from a one-shot application or SaaS product to large systems such as **ATHENA** and **ARGUS**. It can ingest an existing repository and understand, fork, modernize, improve, migrate, repair or re-platform it.

## Canonical relationship with Dark Factory

```text
                    GHOST FACTORY
                         │
          ┌──────────────┼──────────────┐
          │              │              │
       GENERAL        ATHENA         OTHER
       PROFILE        PROFILE       PROFILES
                         │
                    DARK FACTORY
```

**Dark Factory is an ATHENA-specific profile/subset of Ghost Factory, not a separate competing engine.** It reuses the Ghost Factory core while adding ATHENA/Sovereign Mind policies, governance, memory, security, agent protocols, deployment conventions and ecosystem integrations.

## Factory lifecycle

```text
Discover → Understand → Specify → Plan → Design → Build → Test → Verify
       → Review → Integrate → Deploy → Observe → Maintain → Improve
                              ↑                         │
                              └── convergence / repair ┘
```

Ghost Factory now explicitly treats **mission boundaries, real-user journeys, calibrated verification, true hidden holdouts, bounded autonomous repair, adaptive workflow compilation, durable evidence, and scheduled regression discovery** as core requirements for trustworthy unattended software production.

Forking, migration, modernization, repair and transformation are first-class factory operations.

## Architecture

```text
ghost-factory/
├── factory-kernel/          # Core lifecycle, jobs, state and orchestration contracts
├── agent-runtime/           # Interchangeable coding/reasoning workers
├── repository-intelligence/ # Codebase archaeology, graphs and context compilation
├── specification-engine/    # Requirements, architecture, specs and task graphs
├── factory-graph/           # Workflow IR, declarative/dynamic graph execution
├── verification-engine/     # Tests, security, browser, visual and adversarial verification
├── convergence-engine/      # Gap analysis → repair → re-test until acceptance
├── memory/                  # Project and factory learning memory
├── optimization/            # Model/agent routing, cost, latency and resource optimization
├── control-plane/           # Web, CLI, API, MCP and streaming events
├── adapters/                # GitHub, CI/CD, model and agent integrations
├── profiles/
│   ├── general/             # Arbitrary software projects
│   └── dark-factory/        # ATHENA/Sovereign Mind specialization
└── research/                # Benchmarks and experimental integrations
```

## Canonical design documents

- [`SPECIFICATION.md`](SPECIFICATION.md) — detailed system specification.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — canonical architecture and subsystem responsibilities.
- [`docs/UPSTREAMS.md`](docs/UPSTREAMS.md) — selected upstream projects, research foundations and intended roles.
- [`docs/ATTRACTOR-LEARNINGS.md`](docs/ATTRACTOR-LEARNINGS.md) — deep translation of StrongDM Attractor, its Coding Agent Loop/Unified LLM concepts, AttractorBench methodology, and the extensions Ghost Factory must add.
- [`docs/OUROBOROS-LEARNINGS.md`](docs/OUROBOROS-LEARNINGS.md) — deep translation of Ouroboros concepts into Ghost Factory kernel contracts.
- [`docs/AI-SOFTWARE-FACTORY-LEARNINGS.md`](docs/AI-SOFTWARE-FACTORY-LEARNINGS.md) — operational lessons adopted from Cole Medin's AI Software Factory.
- [`docs/DECISIONS.md`](docs/DECISIONS.md) — locked architecture decisions.
- [`docs/ATHENA-INTEGRATION.md`](docs/ATHENA-INTEGRATION.md) — ATHENA, Sovereign Mind/SMS and Dark Factory integration contract.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — implementation sequence and success criteria.

## Upstream and research foundations

Ghost Factory deliberately combines ideas rather than blindly merging repositories. The canonical map is in [`docs/UPSTREAMS.md`](docs/UPSTREAMS.md).

### Primary foundations

- **OpenHands Software Agent SDK** — agent/runtime substrate.
- **StrongDM Attractor** — graph-based workflow execution, typed handlers, conditional routing, parallelism, checkpoints, event streams, human gates, goal gates, context-fidelity patterns and workflow validation.
- **OpenAI Symphony** — long-running work dispatch, bounded concurrency, reconciliation and restart-aware scheduling.
- **Cole Medin Archon** — coding-workflow control plane, UI/CLI, adapters, worktree isolation and workflow authoring.
- **GitHub Spec Kit** — specification-driven development lifecycle and artifacts.

### Capability sources

- **fspec** — specification traceability and living documentation.
- **Ouroboros** — protected Build Contracts/Seeds, ambiguity reduction, acceptance trees, staged evaluation, evolutionary loops, event lineage, replayability and stagnation handling.
- **DUBSOpenHub dark-factory** — disposable workspaces and adversarial/hidden verification patterns.
- **mini-SWE-agent** — lightweight coding worker.
- **Aider** — repository mapping and code-aware editing patterns.

### Evaluation/training

- **SWE-bench**
- **SWE-bench-Live**
- **SWE-Gym**
- **BrowserGym**
- **AttractorBench** — specification-conformance methodology, deterministic verifiers, cost-aware scoring, tiered evaluation and reproducible agent benchmarking.

## Core philosophy

> **Ghost Factory is a convergent software-production system, not an autonomous coding agent.**

Agents are workers. The factory provides the repository understanding, specifications, planning, execution graph, verification, evidence, convergence, memory and optimization surrounding those workers.

The factory should prefer deterministic mechanisms when they are sufficient and invoke LLM reasoning where it adds value. Most importantly, an agent reporting success is never itself proof of success: acceptance comes from protected intent, independent verification and evidence.

A key Ouroboros-derived rule is now explicit: **every generation runs against a protected BuildContract, substantial execution requires an inspectable uncertainty gate, and evaluation can create a successor generation but cannot weaken the acceptance contract simply to obtain a pass.**

A key Attractor-derived rule is also explicit: **the workflow is a first-class versioned artifact, the runtime is replaceable, and durable checkpoints/events must make execution inspectable and resumable.** Ghost Factory extends this into a typed Workflow IR, workflow compiler, Software World Model linkage, adaptive recovery, capability-based DMR-X routing, and factory-level conformance benchmarks.

## Current status

**Scaffold / architecture phase.** The repository contains the initial Rust workspace plus the canonical architecture, upstream map, architecture decisions, ATHENA integration contract, implementation roadmap, AI Software Factory lessons, Ouroboros translation and deep Attractor translation. Implementation should proceed subsystem-by-subsystem with tests and explicit verification rather than attempting to merge all upstream projects into one codebase.
