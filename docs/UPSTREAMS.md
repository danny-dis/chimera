# Ghost Factory Upstream & Research Map
This document is the canonical map of external projects that Ghost Factory studies, integrates, adapts, or evaluates against.

## Architecture rule
Ghost Factory is the universal software-engineering engine. Dark Factory is an ATHENA-specific profile built on Ghost Factory; it is not a separate competing factory or independent engine.
External projects are **not** blindly merged into one codebase. Each is classified as a foundation, adapter/component source, research reference, or benchmark. Borrowed ideas must be translated into Ghost Factory contracts and remain replaceable.

## Tier 1 — Foundations
| Project | Action | Ghost Factory role |
|---|---|---|
| OpenHands/software-agent-sdk | Fork/adapt | Agent runtime: agents, tools, workspaces, sessions, server/API |
| strongdm/attractor | Fork/port concepts | Declarative Factory Workflow IR lineage, typed handlers, graph execution, conditional routing, parallelism, checkpoints, event streams, human gates, goal gates, context-fidelity patterns and workflow validation |
| openai/symphony | Study/adapt | Long-running work dispatcher: tracker-driven scheduling, bounded concurrency, isolated per-work-item runs, reconciliation, retry/backoff, runtime observability |
| coleam00/Archon | Fork/adapt | Control plane, workflow UX, CLI/web/adapters, isolated runs/worktrees |
| github/spec-kit | Fork/adapt | Specification-driven development lifecycle and artifacts |
### Attractor-specific architectural lessons
Attractor is treated as a **workflow execution ancestor**, not the whole Ghost Factory. Its three published NLSpecs cover a graph-based pipeline runner, a coding-agent loop and a unified LLM client. The pipeline engine separates declarative workflow definition from execution, uses typed handlers, supports conditional routing, parallel fan-out/fan-in, checkpoints, event streams, human gates, goal gates, context-fidelity controls, model-policy stylesheets and validation.
Ghost Factory translates these ideas into a richer typed Workflow IR and workflow compiler. DOT remains an interoperability/visualization format rather than the permanent internal representation. The compiler can insert security, evidence, holdout, resource, rollback and governance stages and can safely mutate a workflow when brownfield discovery creates new work.
The companion Coding Agent Loop is treated as a worker-runtime contract: session identity, execution environment, tool registry, lifecycle events, steering, history, subagents and termination. Ghost Factory keeps the runtime replaceable and can host OpenHands, Codex-style, Claude Code-style, lightweight local or specialist workers.
The Unified LLM Client contributes provider-independent request/response/stream translation patterns. Ghost Factory does not duplicate its routing role; DMR-X owns model/provider/worker selection while factory tasks request capabilities and constraints.
Attractor's model stylesheet is generalized into capability policy. A workflow node asks for a capability, risk/reliability level, latency/cost/resource constraints and other requirements; DMR-X chooses an eligible implementation.
Attractor's supervisor loop is generalized into deterministic-first long-running worker supervision: observe, budget, steer, pause, cancel, checkpoint, restart and reconcile, with optional reasoning hooks.
The full translation is recorded in [`docs/ATTRACTOR-LEARNINGS.md`](ATTRACTOR-LEARNINGS.md).
### AttractorBench-specific lessons
**AttractorBench** is a benchmark for whether coding agents can implement substantial systems from natural-language specifications. Its current design uses deterministic mock services, language-agnostic CLI contracts, granular conformance tests, weighted scoring, cost/token tracking and tiered evaluation of the Unified LLM SDK, Coding Agent Loop and Attractor Pipeline.
Ghost Factory adopts the methodology rather than depending on the benchmark. It should have a factory conformance suite that tests its own kernel, worker runtime, workflow compiler/executor, repository intelligence, specification-to-implementation, brownfield transformations, independent verification, convergence and maintenance. Runs should be version-pinned and repeated to measure variance.

## Tier 2 — Capability sources
| Project | Action | Ghost Factory role |
|---|---|---|
| coleam00/skills | Study/port/adapt | Skill-based AI layer: just-in-time context loading, prime/plan/implement/validate/review loop, worktree parallelism, hooks, drift checks, process-evolution review, and a factory-construction skill |
| coleam00/dark-factory-experiment | Clone/study/port patterns | Concrete autonomous repository loop: issue triage, implementation, independent PR validation, holdout scenarios, governance perimeter, deterministic dispatcher, budgets, rate/flood protection and self-generated regression issues |
| sengac/fspec | Clone/port ideas | Specification traceability, living documentation, test linkage |
| Q00/ouroboros | Clone/port ideas | Specification-first Build Contracts/Seeds, Socratic ambiguity reduction, acceptance criteria trees, staged evaluation, evolutionary generation loops, convergence/stagnation detection, event-sourced lineage, replay/restart semantics, progressive model routing, resilience strategy rotation and replaceable runtime/capability boundaries |
| DUBSOpenHub/dark-factory | Clone/port ideas | Multi-agent factory patterns, disposable workspaces, adversarial/hidden verification |
| SWE-agent/mini-swe-agent | Fork/adapter | Lightweight coding worker for simple/medium tasks |
| Aider-AI/aider | Clone/study | Repository mapping, code-aware editing and Git workflows |
### Ouroboros-specific architectural lessons
Ouroboros is treated as a **kernel-mechanics source**, not as the Ghost Factory runtime. Its central lesson is that autonomous coding needs a protected contract around the model: clarify intent, crystallize an immutable Seed, execute through replaceable runtimes, evaluate independently, persist lineage, and evolve from failures. Ghost Factory generalizes this into a production BuildContract that also covers deployment, operations, rollback, maintenance, security and resource policy.
Ghost Factory adopts these concepts:
1. **BuildContract / Seed:** immutable per-generation intent containing goal, constraints, acceptance criteria, ontology/domain information, exit conditions, budget and verification requirements.
2. **Ambiguity gate:** quantify and expose uncertainty before substantial execution; risk policy determines the threshold rather than blindly copying Ouroboros's default.
3. **Socratic discovery:** ask questions that reduce unknowns and contradictions, combined with repository archaeology and evidence.
4. **Acceptance Criteria Tree:** recursively decompose desired outcomes and trace leaves to tasks, tests and evidence.
5. **Double Diamond:** Discover → Define → Design → Deliver as one execution strategy among repair/migration/refactor/research strategies.
6. **Three-stage evaluation:** cheap mechanical checks → semantic contract evaluation → expensive consensus/adversarial/human escalation.
7. **Builder/evaluator separation:** the implementation worker is not the sole authority deciding correctness; protected holdouts remain outside builder context where needed.
8. **Event-sourced lineage:** append-only lifecycle events, durable checkpoints and artifact references make runs auditable and restartable.
9. **Evolutionary loops:** evaluation findings become inputs to the next generation, but acceptance criteria and governance cannot be weakened to manufacture convergence.
10. **Convergence/stagnation detection:** detect repeated failures, oscillation, no meaningful progress and diminishing returns; then change strategy, escalate or stop.
11. **Progressive routing:** deterministic tools and cheap workers first, stronger models only when complexity/risk/failure justifies them; Ghost Factory delegates model routing to dmr-X.
12. **Resilience roles:** Hacker, Researcher, Simplifier, Architect, Debugger and Contrarian strategies can break repetitive failure loops without requiring permanent agents.
13. **Capability/runtime separation:** stable factory contracts sit above replaceable workers and task-scoped capabilities with explicit permissions.
14. **Brownfield classification:** detect languages, package managers, CI, tests, monorepo structure, deployment and protected paths before modifying an existing repository.
The exact Ouroboros Python implementation, CLI/TUI, thresholds, database schema, runtime adapters and provider choices are **not** Ghost Factory dependencies. The full translation is recorded in [`docs/OUROBOROS-LEARNINGS.md`](OUROBOROS-LEARNINGS.md).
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
| strongdm/attractorbench | Study/adapt methodology | Deterministic conformance evaluation, language-agnostic interfaces, tiered benchmarks, weighted scoring, cost/token accounting, run variance and reproducibility discipline |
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
                |  DISCOVERY         |  <-- Ouroboros ambiguity/Socratic gate
                +---------+----------+
                          |
                +---------v----------+
                | BUILD CONTRACT     |  <-- Ouroboros Seed generalized
                | + ACCEPTANCE TREE  |
                +---------+----------+
                          |
                  WORKFLOW COMPILER       <-- Attractor concepts generalized
                          |
                  FACTORY WORKFLOW IR
                          |
                +---------v----------+
                | SOFTWARE WORLD     |
                | MODEL LINKAGE      |
                +---------+----------+
                          |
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
                 +--------v--------+
                 | STAGED EVALUATE  |  <-- Ouroboros + holdouts
                 | mechanical       |
                 | semantic         |
                 | consensus/holdout|
                 +--------+---------+
                          |
                 +--------v--------+
                 | EVIDENCE + GATE |
                 +--------+---------+
                          |
                   CONVERGENCE LOOP  <-- Ouroboros + Ghost Factory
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
17. Every generation must have a protected intent contract and an explicit reason for being allowed to proceed.
18. Evolution can improve implementation and strategy but must never weaken acceptance or governance merely to reach a passing verdict.
19. Durable factory state must survive disposable workers, process restarts and model replacement.
20. Stagnation is a first-class failure mode; repeating the same worker/prompt is not progress.
21. The canonical workflow is typed and versioned; DOT is an interchange and visualization layer.
22. Workflow compilation may insert mandatory verification, evidence, governance, rollback and resource stages.
23. Workflow and software-state graphs are linked so factory actions can be impact-aware.
24. Dynamic workflow mutation is allowed only when attributable, policy-compliant and recorded.
25. DMR-X owns model/provider/worker selection; Ghost Factory owns capability requirements and task contracts.
26. Factory conformance is itself a product requirement; the factory must continuously benchmark its own ability to build software from specifications.
17. Reviewers are replaceable providers; review state, findings, evidence and acceptance belong to Ghost Factory.
18. AI review findings should be evidence-backed and normalized before they can influence acceptance.

## Current status
The repository is currently a scaffold. The upstream map now covers coordination, graph-orchestration, specification, ambiguity-reduction, autonomous-loop, skill-system, review, validation, convergence and Level-5 operating-model patterns needed for the next implementation phase.

See [`docs/CODE-REVIEW-RESEARCH.md`](CODE-REVIEW-RESEARCH.md) for the detailed review-system research and implementation plan.
