# Ghost Factory Upstream & Research Map

This document is the canonical map of external projects that Ghost Factory studies, integrates, adapts, or evaluates against.

## Architecture rule

Ghost Factory is the universal software-engineering engine. Dark Factory is an ATHENA-specific profile built on Ghost Factory; it is not a separate competing factory or independent engine.

External projects are **not** blindly merged into one codebase. Each is classified as a foundation, adapter/component source, research reference, or benchmark. Borrowed ideas must be translated into Ghost Factory contracts and remain replaceable.

## Tier 1 — Foundations

| Project | Action | Ghost Factory role |
|---|---|---|
| OpenHands/software-agent-sdk | Fork/adapt | Agent runtime: agents, tools, workspaces, sessions, server/API |
| strongdm/attractor | Fork/port | Declarative factory graph, execution, routing, retries, checkpoints, convergence, human gates |
| openai/symphony | Study/adapt | Long-running work dispatcher: tracker-driven scheduling, bounded concurrency, isolated per-work-item runs, reconciliation, retry/backoff, runtime observability |
| coleam00/Archon | Fork/adapt | Control plane, workflow UX, CLI/web/adapters, isolated runs/worktrees |
| github/spec-kit | Fork/adapt | Specification-driven development lifecycle and artifacts |

### Symphony-specific architectural lessons

Symphony is deliberately treated as a **coordination layer**, not as the whole factory. Its strongest contribution is the idea that engineers manage a stream of work while a long-running service turns eligible work items into isolated autonomous implementation runs. The scheduler owns dispatch/retry/reconciliation state; the worker owns implementation. Repository-owned workflow configuration keeps operational policy versioned beside the code. Ghost Factory extends this with repository intelligence, multi-stage verification, evidence, convergence and factory memory.

## Tier 2 — Capability sources

| Project | Action | Ghost Factory role |
|---|---|---|
| coleam00/skills | Study/port/adapt | Skill-based AI layer: just-in-time context loading, prime/plan/implement/validate/review loop, worktree parallelism, hooks, drift checks, process-evolution review, and a factory-construction skill |
| coleam00/dark-factory-experiment | Clone/study/port patterns | Concrete autonomous repository loop: issue triage, implementation, independent PR validation, holdout scenarios, governance perimeter, deterministic dispatcher, budgets, rate/flood protection and self-generated regression issues |
| sengac/fspec | Clone/port ideas | Specification traceability, living documentation, test linkage |
| Q00/ouroboros | Clone/port ideas | Ambiguity reduction, Socratic interview, immutable Seed specifications, staged evaluation, evolutionary loops, event-sourced lineage, stagnation detection and multi-runtime execution |
| DUBSOpenHub/dark-factory | Clone/port ideas | Multi-agent factory patterns, disposable workspaces, adversarial/hidden verification |
| SWE-agent/mini-swe-agent | Fork/adapter | Lightweight coding worker for simple/medium tasks |
| Aider-AI/aider | Clone/study | Repository mapping, code-aware editing and Git workflows |

### Cole Medin Dark Factory lessons

The public experiment is especially valuable because it demonstrates an actual operating loop rather than only a conceptual architecture. It separates three layers: a deterministic workflow harness, a coding-agent runtime, and the underlying model. Its reliability boundary is encoded in files such as `MISSION.md`, `FACTORY_RULES.md` and agent guidance, with a protected governance perimeter. The validator is intentionally independent from the builder and does not receive the implementation plan. Holdout scenarios are authored before implementation and hidden from the builder to reduce test gaming. The dispatcher remains intentionally dumb/deterministic, while workflows perform the intelligent work. The experiment also demonstrates per-node budgets, bounded retries, rate limiting and regression workflows that can create new work from observed failures.

Ghost Factory adopts these mechanisms as generalized capabilities, but strengthens them: governance is represented by an immutable/policy-protected control plane; holdout evaluations become a first-class Evidence/Verification subsystem; budgets are routed by dmr-X; regression discovery feeds the convergence engine; and the deterministic dispatcher is integrated with the factory scheduler rather than tied to GitHub labels.

### Cole skills lessons

The skills repository demonstrates that a large always-on instruction document is inferior to a compact index plus task-specific, just-in-time procedures. Ghost Factory should therefore support a **capability/skill registry** where worker context is loaded by task, with reusable procedures for repository priming, planning, implementation, validation, review, worktrees, hooks, drift detection, process retrospectives and factory evolution. The `build-dark-factory` pattern is particularly useful as a factory bootstrapping capability: a PRD can be transformed into the governance, workflow and validation perimeter needed to operate a new project autonomously.

## Tier 2A — Review and verification sources

| Project | Action | Ghost Factory role |
|---|---|---|
| CodeRabbit | Study/benchmark/optional adapter | Context-rich PR review, incremental review, custom checks, review chat, planning, triage and review-to-fix loops |
| The-PR-Agent/pr-agent | Adapter/reference | Open-source PR review commands, configurable review automation and provider-flexible review workflows |
| kodustech/kodus-ai | Adapter/reference | Model-agnostic review, BYOK, self-hosting, custom rules, review memory/learning and review cadence |
| Greptile | Study/optional adapter | Repository-aware review, CLI workflow and public review/fix/re-review skill patterns |
| augmentcode/review-pr | Optional adapter/reference | GitHub Action integration, custom review guidelines and full-repository review context |
| Semgrep | Verification adapter | Deterministic static/security rules and high-confidence findings |
| SonarQube | Verification adapter | Deterministic quality/security analysis and policy gates |

### Review-source rule

Review systems are **capability providers**, not the factory architecture. Ghost Factory owns review jobs, profiles, evidence, finding normalization, acceptance, convergence and provenance. External reviewers can be swapped without changing the factory's domain model.

### CodeRabbit lessons

CodeRabbit's current documentation describes automated context-aware PR review, incremental reviews, interactive review conversations, coding plans, custom checks, repository/team knowledge, linked issues, optional multi-repository context and MCP knowledge sources. These are strong product patterns, but Ghost Factory should implement them as general capabilities over its existing repository-intelligence, specification, evidence and convergence layers rather than copying a hosted product boundary.

### PR-Agent lessons

PR-Agent is a useful open-source reference for PR-native AI review. It should remain an adapter/reference implementation because Ghost Factory's scope includes non-PR tasks, continuous maintenance, generated work items, repository transformations and multi-stage verification.

### Kodus lessons

Kodus demonstrates model/provider independence, BYOK, self-hosting, custom rules and persistent learnings. Its repository uses AGPL-3.0 for non-enterprise code while enterprise paths are separately commercially licensed. Ghost Factory may study and adapt compatible ideas, but enterprise-licensed code must remain outside the project unless separately authorized.

### OpenHands review relationship

OpenHands is primarily a coding-agent runtime rather than a review product. Its Software Agent SDK is MIT licensed and exposes agents, tools, conversations, workspaces and remote execution. Ghost Factory should use it through the worker-runtime adapter and let the verification layer decide when an OpenHands worker is appropriate for review or repair.

### Greptile lessons

Greptile's public skills demonstrate useful review automation patterns including local CLI review and a review/fix/re-review loop. Ghost Factory should generalize these into its convergence engine with explicit budgets, independent validation, evidence and regression protection.

## Tier 3 — Evaluation and training infrastructure

| Project | Action | Ghost Factory role |
|---|---|---|
| SWE-bench/SWE-bench | Clone | Standard software-engineering evaluation suite |
| microsoft/SWE-bench-Live | Clone | Fresh/continually updated real-world evaluation |
| SWE-Gym/SWE-Gym | Clone | Executable training/evaluation environments and trajectories |
| ServiceNow/BrowserGym | Clone | Browser, web-app and UI-agent evaluation |

## Tier 4 — Research / operating-model foundations

| Source | Action | Ghost Factory role |
|---|---|---|
| Dan Shapiro — *The Five Levels* | Adopt as maturity model | Defines the autonomy target: Level 4 = specification-led engineering team; Level 5 = software factory where specifications enter and working software exits without routine human code writing/review |

Shapiro's model is **not an implementation blueprint**. It is the operating target. Ghost Factory's engineering problem is to make the Level-5 boundary reliable through deterministic orchestration, protected specifications/policies, independent evaluation, evidence, convergence, isolation, rollback and continuous maintenance.

## Cross-project synthesis

The projects above contribute different pieces of the factory rather than competing architectures:

```text
                 HUMAN / ATHENA INTENT
                          |
                    SPEC / PRD / GOAL
                          |
                +---------v----------+
                |  SPECIFICATION     |
                |  + AMBIGUITY GATE  |  <-- Ouroboros
                +---------+----------+
                          |
                 DECLARATIVE FACTORY GRAPH
                          |                  <-- Attractor
                 +--------v--------+
                 | DISPATCH / QUEUE |  <-- Symphony
                 +--------+--------+
                          |
                isolated workspaces
                          |
             +------------+------------+
             |                         |
          WORKER                    WORKER
      plan/build/etc.           test/research/etc.
             |                         |
             +------------+------------+
                          |
                 INDEPENDENT VERIFY
                  + HOLDOUT TESTS       <-- Dark Factory experiment
                          |
                 +--------v--------+
                 | EVIDENCE + GATE |
                 +--------+--------+
                          |
                   CONVERGENCE LOOP
                          |
                  merge/deploy/observe
                          |
                  maintenance + learning
```

## Review & verification synthesis

```text
                 SPECIFICATION / TARGET
                          |
                 REPOSITORY INTELLIGENCE
                          |
                 +--------v--------+
                 | REVIEW PROFILE  |
                 +--------+--------+
                          |
        +-----------------+------------------+
        |                 |                  |
 deterministic       AI reviewers       evidence
 analyzers           / agents           collectors
        |                 |                  |
  Semgrep/Sonar     PR-Agent/Kodus      tests/CI
  lint/type         OpenHands           runtime/browser
  security          Greptile*           security traces
                    CodeRabbit*
        |                 |                  |
        +-----------------+------------------+
                          |
                    FINDING FUSION
                          |
                  INDEPENDENT GATE
                    /          \
                ACCEPT         REPAIR
                                  |
                             re-test/review
                                  |
                              CONVERGENCE
```

`*` External commercial services are optional adapters, not architectural dependencies.

## Core design principles

1. Agents are workers; Ghost Factory is the production system around them.
2. Deterministic execution is preferred wherever deterministic mechanisms are sufficient.
3. LLM agents are invoked where reasoning adds value.
4. Repository context is compiled from code structure, dependencies, history, tests, documentation and runtime evidence rather than dumped wholesale into prompts.
5. Skills/capabilities are loaded just-in-time instead of bloating every worker's context.
6. Every substantial change should produce verification evidence.
7. The builder must not be the sole authority for acceptance; independent validation is preferred.
8. Hidden/holdout acceptance scenarios should be supported when gaming risk exists.
9. Completion means convergence against functional, architectural, security, performance, UX, maintainability and specification-fidelity requirements.
10. Forking, migration, modernization, repair, improvement and continuous maintenance are first-class operations.
11. Factory memory records outcomes so future routing, planning and verification improve.
12. Governance boundaries, acceptance criteria and critical invariants must be harder to mutate than ordinary project code.
13. Long-running work should use bounded concurrency, deterministic dispatch, retry/backoff, reconciliation and restart recovery.
14. Budgets, rate limits and resource policy belong to the factory scheduler, not to individual LLM prompts.
15. Dark Factory reuses Ghost Factory capabilities and adds ATHENA/Sovereign Mind policies, memory, governance and integration conventions.
16. External upstream projects remain attributable and replaceable; Ghost Factory should preserve clean boundaries around borrowed components.
17. Reviewers are replaceable providers; review state, findings, evidence and acceptance belong to Ghost Factory.
18. AI review findings should be evidence-backed and normalized before they can influence acceptance.

## Current status

The repository is currently a scaffold. The upstream map now covers coordination, graph-orchestration, specification, ambiguity-reduction, autonomous-loop, skill-system, review, validation, convergence and Level-5 operating-model patterns needed for the next implementation phase.

See [`docs/CODE-REVIEW-RESEARCH.md`](CODE-REVIEW-RESEARCH.md) for the detailed review-system research and implementation plan.