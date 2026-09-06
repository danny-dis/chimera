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

Forking, migration, modernization, repair and transformation are first-class factory operations.

## Architecture

```text
ghost-factory/
├── factory-kernel/          # Core lifecycle, jobs, state and orchestration contracts
├── agent-runtime/           # Interchangeable coding/reasoning workers
├── repository-intelligence/ # Codebase archaeology, graphs and context compilation
├── specification-engine/    # Requirements, architecture, specs and task graphs
├── factory-graph/           # Declarative/dynamic workflow execution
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
- [`docs/DECISIONS.md`](docs/DECISIONS.md) — locked architecture decisions.
- [`docs/ATHENA-INTEGRATION.md`](docs/ATHENA-INTEGRATION.md) — ATHENA, Sovereign Mind/SMS and Dark Factory integration contract.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — implementation sequence and success criteria.

## Upstream and research foundations

Ghost Factory deliberately combines ideas rather than blindly merging repositories. The canonical map is in [`docs/UPSTREAMS.md`](docs/UPSTREAMS.md).

### Primary foundations

- **OpenHands Software Agent SDK** — agent/runtime substrate.
- **StrongDM Attractor** — graph-based workflow execution, routing, checkpoints and convergence patterns.
- **Cole Medin Archon** — coding-workflow control plane, UI/CLI, adapters, worktree isolation and workflow authoring.
- **GitHub Spec Kit** — specification-driven development lifecycle.

### Capability sources

- **fspec** — specification traceability and living documentation.
- **Ouroboros** — ambiguity reduction and evolutionary development loops.
- **DUBSOpenHub dark-factory** — disposable workspaces and adversarial/hidden verification patterns.
- **mini-SWE-agent** — lightweight coding worker.
- **Aider** — repository mapping and code-aware editing patterns.

### Evaluation/training

- **SWE-bench**
- **SWE-bench-Live**
- **SWE-Gym**
- **BrowserGym**

## Core philosophy

> **Ghost Factory is a convergent software-production system, not an autonomous coding agent.**

Agents are workers. The factory provides the repository understanding, specifications, planning, execution graph, verification, evidence, convergence, memory and optimization surrounding those workers.

The factory should prefer deterministic mechanisms when they are sufficient and invoke LLM reasoning where it adds value.

## Current status

**Scaffold / architecture phase.** The repository now contains the initial Rust workspace plus the canonical architecture, upstream map, architecture decisions, ATHENA integration contract and implementation roadmap. Implementation should proceed subsystem-by-subsystem with tests and explicit verification rather than attempting to merge all upstream projects into one codebase.
