# Ghost Factory

**Ghost Factory** is the universal, polyglot software-production factory for the user's software ecosystem. It builds, forks, understands, transforms, verifies, deploys, maintains, repairs and continuously improves software across languages, platforms and repositories.

It is designed to build anything from a one-shot application or SaaS product to large systems such as **ATHENA** and **ARGUS**. It can ingest an existing repository and understand, fork, modernize, improve, migrate, repair or re-platform it.

## The central idea

> **Ghost Factory is not a coding agent. It is the production system surrounding coding agents.**

Agents are replaceable workers. Ghost Factory owns the intent contract, repository understanding, workflow, scheduling, isolation, verification, evidence, convergence, memory, governance and maintenance loop.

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
Intent
  → Discover / Interview
  → BuildContract + Acceptance Tree
  → Understand Repository + World Model
  → Compile Workflow
  → Schedule / Isolate
  → Build / Transform
  → Independently Verify
  → Evidence + Acceptance
  → Integrate / Deploy
  → Observe
  → Maintain
  → Improve / Evolve
       ↑
       └──── convergence / repair / regression loop
```

Ghost Factory explicitly treats mission boundaries, ambiguity reduction, independent verification, true hidden holdouts, bounded autonomous repair, adaptive workflow compilation, durable evidence, scheduled regression discovery, deterministic dispatch and stagnation detection as core requirements for trustworthy unattended software production.

## Architecture

```text
ghost-factory/
├── factory-kernel/          # Durable contracts, events, lineage, policies and lifecycle
├── agent-runtime/           # Replaceable coding/reasoning worker runtimes
├── capability-registry/     # JIT skills, tools, procedures and permissions
├── repository-intelligence/ # Codebase archaeology, graphs and context compilation
├── specification-engine/    # Interview, BuildContract, acceptance and task graphs
├── workflow-compiler/       # Intent + world model + policy → executable Workflow IR
├── factory-graph/           # Typed workflow IR, validation and execution
├── scheduler/               # Long-running dispatch, reconciliation and supervision
├── verification-engine/     # Mechanical, semantic, adversarial and security verification
├── holdout-engine/          # Protected independent acceptance scenarios
├── evidence-engine/         # Provenance, artifacts, traces and machine-readable proof
├── convergence-engine/      # Gap analysis → repair → strategy change → re-test
├── memory/                  # Project and factory learning memory
├── optimization/            # DMR-X capability/model/worker routing
├── control-plane/           # CLI, API, MCP and streaming events
├── adapters/                # GitHub, CI/CD, trackers, runtimes and external tools
├── profiles/
│   ├── general/             # Arbitrary software projects
│   └── dark-factory/        # ATHENA/Sovereign Mind specialization
└── research/                # Benchmarks and experimental integrations
```

## Canonical design documents

- [`SPECIFICATION.md`](SPECIFICATION.md) — detailed system specification.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — canonical architecture and subsystem responsibilities.
- [`docs/UPSTREAMS.md`](docs/UPSTREAMS.md) — selected upstream projects, research foundations and intended roles.
- [`docs/UPSTREAM-DEEP-RESEARCH-2026-09-15.md`](docs/UPSTREAM-DEEP-RESEARCH-2026-09-15.md) — deep 2026-09-15 cross-repo research, checks and final synthesis.
- [`docs/ATTRACTOR-LEARNINGS.md`](docs/ATTRACTOR-LEARNINGS.md) — deep translation of StrongDM Attractor and AttractorBench.
- [`docs/OUROBOROS-LEARNINGS.md`](docs/OUROBOROS-LEARNINGS.md) — deep translation of Ouroboros into Ghost Factory contracts.
- [`docs/AI-SOFTWARE-FACTORY-LEARNINGS.md`](docs/AI-SOFTWARE-FACTORY-LEARNINGS.md) — operational lessons from Cole Medin's AI Software Factory/Dark Factory work.
- [`docs/DECISIONS.md`](docs/DECISIONS.md) — locked architecture decisions.
- [`docs/ATHENA-INTEGRATION.md`](docs/ATHENA-INTEGRATION.md) — ATHENA and Dark Factory integration contract.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — research-informed implementation sequence.
- [`docs/CODE-REVIEW-RESEARCH.md`](docs/CODE-REVIEW-RESEARCH.md) — review fabric research and implementation plan.
- [`docs/GHOST-RESEARCH.md`](docs/GHOST-RESEARCH.md) — Ghost Research standalone ecosystem R&D design.
- [`docs/CAPABILITY-EVOLUTION-FABRIC.md`](docs/CAPABILITY-EVOLUTION-FABRIC.md) — portable capability evolution fabric and safety boundary.

## What Ghost Factory borrows

| Upstream | What we take | What we deliberately do not copy |
|---|---|---|
| **OpenAI Symphony** | Long-running scheduler, normalized work, isolation, reconciliation, retry/backoff, restart recovery, deterministic dispatch | Tracker-specific scope as the factory architecture |
| **StrongDM Attractor** | Declarative graph, typed handlers, routing, parallelism, checkpoints, gates, event streams, workflow validation | Treating a DOT graph as the entire factory |
| **AttractorBench** | Spec-to-system conformance, deterministic verification, granular scoring, cost/variance measurement | Using one benchmark as the only measure of software quality |
| **Cole Dark Factory** | Builder/validator separation, hidden holdouts, protected governance, budgets, rate limits, regression loop, simple dispatcher | Claiming unattended Level 5 is solved or making GitHub labels the universal state store |
| **Cole Skills** | JIT procedures, reusable workflow skills, hooks, drift/process evolution, factory bootstrapping | Permanently stuffing all skills into worker context |
| **Ouroboros** | Socratic clarification, immutable Seed/BuildContract, staged evaluation, event lineage, evolution, stagnation detection, lateral recovery, multi-runtime abstraction | Allowing evolution to weaken acceptance/governance or coupling Ghost Factory to its runtime implementation |
| **Dan Shapiro** | Level 3→4→5 maturity model | Treating the maturity model as an implementation specification |

## Core philosophy

1. **Protected intent.** Every meaningful generation runs against a versioned BuildContract/Seed and Acceptance Tree.
2. **Deterministic-first coordination.** If state can be computed deterministically, do not ask an LLM to invent it.
3. **Independent acceptance.** The builder is not the sole authority for correctness.
4. **Holdouts when needed.** Hidden acceptance scenarios protect against test gaming.
5. **Evidence over prose.** An agent saying "done" is never proof of completion.
6. **Bounded autonomy.** Every autonomous loop has budgets, quotas and termination conditions.
7. **Convergence, not repetition.** Repeated failure must trigger strategy change, escalation or stop.
8. **JIT context and skills.** Workers receive compiled task context and only the capabilities they need.
9. **Replaceable workers.** Coding agents, models and specialist tools are selected by capability requirements; DMR-X owns routing.
10. **Two linked worlds.** The Workflow Graph describes factory actions; the Software World Model describes the product.
11. **Durable lineage.** Workers are disposable; factory truth survives restarts and worker/model replacement.
12. **Continuous maintenance.** Regressions can become new work and re-enter the same factory loop.
13. **Factory self-testing.** Ghost Factory benchmarks its own ability to implement substantial systems from specifications.
14. **Dark Factory is a profile.** ATHENA gets stronger autonomy without creating a second factory core.

## Autonomy target

Dan Shapiro's model is the product maturity target:

- **Level 3:** AI produces implementation; humans review diffs.
- **Level 4:** humans specify/manage while AI performs the engineering loop.
- **Level 5:** specifications enter a software factory and working software exits without routine human implementation work.

Ghost Factory is designed for Level 5 while remaining safe and useful at Levels 3 and 4. Humans and ATHENA can remain inserted at any gate without replacing the factory machinery.

## Current status

The broad factory lifecycle is the design target, not a claim that unattended production is implemented. Usage is in [`docs/TRUSTED-LOCAL-RUN.md`](docs/TRUSTED-LOCAL-RUN.md): spec intake, an explicitly configured trusted worker, real verification, and local evidence. The integration worktree's [local 0.0.1 development milestone](docs/LOCAL-001-ACCEPTANCE.md) adds verified scheduler/restart/process handling and real hosted-model coding with separate held-out checks. Strong isolation, candidate-resistant evaluation, unattended operation and automatic deployment remain later gates. The legacy Python BUILD backend is unimplemented and must report failure rather than fabricate successful artifacts.

**Research baseline and first trusted-local execution slice implemented.** The broad factory lifecycle remains unfinished. Verified results, excluded local WIP, and remaining work are tracked in [`docs/WORK-STATUS-2026-10-11.md`](docs/WORK-STATUS-2026-10-11.md); higher-level autonomous behavior still depends on the kernel and conformance gates in the roadmap.

## Ghost Research — Standalone Ecosystem R&D

Ghost Research is the autonomous R&D laboratory for the Ghost ecosystem. It is developed alongside Ghost Factory but remains independently deployable and contractually separate.

> **Ghost Research discovers what works. Ghost Factory builds it.**

It generalizes the empirical loop demonstrated by Karpathy's autoresearch: controlled experimental surface + fixed evaluator + measurable objective + repeated keep/discard decisions. Ghost Research extends that pattern beyond model training to software-engineering methods, frameworks, models, routing, memory, security, orchestration and infrastructure.

See the canonical design in [`docs/GHOST-RESEARCH.md`](docs/GHOST-RESEARCH.md).

The independently runnable config-only CLI and its durable campaign boundaries are documented in [`docs/GHOST-RESEARCH-GR-M0.md`](docs/GHOST-RESEARCH-GR-M0.md). Current acceptance and unfinished gates are recorded in [`docs/GHOST-RESEARCH-HANDOFF.md`](docs/GHOST-RESEARCH-HANDOFF.md); the design's autonomous capabilities are not blanket implementation claims.

## Capability Evolution

Ghost Factory defines a portable Capability Evolution Fabric for evolving skills, workflows and agents, alongside normal software evolution. It generalizes the bounded experiment discipline of Karpathy AutoResearch and the trajectory-driven, validation-gated skill training approach of Microsoft SkillOpt.

The critical boundary is independence from the evaluator: candidates may mutate the capability under test, but they cannot mutate the benchmark, holdout, governance or acceptance authority used to judge improvement.

The protocol is portable and intentionally does not make ATHENA or The Agency dependencies of Ghost Factory. Each system may implement its own engine against the same semantics, or a future standalone evolution service may be used as an optional provider.

See [`docs/CAPABILITY-EVOLUTION-FABRIC.md`](docs/CAPABILITY-EVOLUTION-FABRIC.md).

### Evolution safety

Ghost Factory can generalize AutoResearch/SkillOpt-style evolution to skills, workflows, agents and memory-facing capabilities, while keeping evaluators, holdouts, governance, authorization and secrets outside the mutation surface. Secret-bearing trajectories are sanitized before replay or optimization. See [`docs/CAPABILITY-EVOLUTION-FABRIC.md`](docs/CAPABILITY-EVOLUTION-FABRIC.md).
