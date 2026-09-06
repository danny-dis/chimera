# Ghost Factory

**Ghost Factory** is a universal, polyglot software-engineering factory. It builds, forks, understands, transforms, verifies, deploys, maintains, repairs and continuously improves software across languages, platforms and repositories.

It is designed to build anything from a small application to large systems such as ATHENA and ARGUS. It can also ingest an existing GitHub repository and **understand, fork, modernize, improve, migrate, repair or re-platform it**.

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
Discover → Understand → Specify → Plan → Build → Test → Verify
       → Review → Integrate → Deploy → Observe → Maintain → Improve
```

Forking, migration, modernization, repair and transformation are first-class factory operations.

## Architecture

```text
ghost-factory/
├── factory-kernel/          # Core lifecycle, jobs, state and orchestration contracts
├── agent-runtime/           # Interchangeable coding/reasoning workers
├── repository-intelligence/ # Codebase archaeology, graphs and context compilation
├── specification-engine/    # Requirements, architecture, specs and task graphs
├── factory-graph/           # Declarative/dynamic workflow execution and convergence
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

**Scaffold / architecture phase.** The original scaffold provides the initial Python package and build mode. The architecture is now being expanded toward the universal factory described above. Implementation should proceed subsystem-by-subsystem with tests and explicit verification rather than attempting to merge all upstream projects into one codebase.
