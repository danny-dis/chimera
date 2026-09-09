# Ghost Factory — Canonical Architecture

**Status:** Architecture baseline — September 2026

## 1. Mission

Ghost Factory is the universal software-production system behind the user's software ecosystem. It is not merely a coding agent. It is a factory that can understand, create, fork, transform, migrate, repair, verify, deploy, maintain and continuously improve software.

It must be capable of operating on greenfield applications, monorepos, legacy systems, APIs, services, libraries, infrastructure and complete platforms. It must be able to build products such as one-shot apps/SaaS, and eventually build and maintain major systems such as ATHENA and ARGUS.

## 2. Canonical relationship with ATHENA and Dark Factory

```text
                         GHOST FACTORY
                               |
              +----------------+----------------+
              |                |                |
           GENERAL          ATHENA           OTHER
           FACTORY          PROFILE         PROFILES
                               |
                         DARK FACTORY
```

Ghost Factory is the general-purpose engine. Dark Factory is an ATHENA-specific profile/subset embedded into the ATHENA ecosystem. Dark Factory must not become a competing implementation of the same core capabilities.

ATHENA supplies sovereignty, governance, memory, policies, ecosystem context and high-level objectives. Ghost Factory supplies software-production capability.

## 3. Factory lifecycle

```text
Discover
  -> Understand
  -> Clarify / Interview
  -> Specify
  -> Plan
  -> Design
  -> Schedule / Dispatch
  -> Build
  -> Test
  -> Independently Verify
  -> Review
  -> Integrate
  -> Deploy
  -> Observe
  -> Maintain
  -> Improve
       ^
       |
       +------ convergence / repair / evolution loop
```

Forking, modernization, migration, re-platforming, dependency replacement and repair are first-class operations, not special cases.

## 4. Core subsystems

- `factory-kernel`: lifecycle, job identity, state machines, contracts, policy boundaries and orchestration primitives.
- `agent-runtime`: interchangeable coding/reasoning workers and worker lifecycle management.
- `capability-registry`: task-scoped skills, procedures, tools and policies loaded just-in-time rather than permanently consuming worker context.
- `repository-intelligence`: repository archaeology, indexing, symbol/dependency graphs, architecture inference and context compilation.
- `specification-engine`: requirements, acceptance criteria, ambiguity/interview gates, architecture decisions, specifications and executable task graphs.
- `factory-graph`: declarative/dynamic workflows, dependencies, branching, checkpoints, fan-out/fan-in, human gates and convergence.
- `scheduler`: long-running work queue, eligibility, priority, bounded concurrency, retry/backoff, reconciliation, cancellation and restart recovery.
- `verification-engine`: tests, static analysis, security checks, browser verification, visual checks, AI review and adversarial evaluation.
- `review-orchestrator`: review profiles, reviewer scheduling, finding normalization/fusion, review lineage and routing to deterministic or AI reviewers.
- `holdout-engine`: independently maintained acceptance scenarios and hidden tests that are unavailable to the builder when test-gaming risk matters.
- `evidence-engine`: immutable-ish run evidence, provenance, logs, diffs, test results, screenshots, traces and acceptance reports.
- `convergence-engine`: compare desired state with actual state, identify gaps, repair, re-run verification and repeat until acceptance or escalation.
- `memory`: project memory, run history, decisions, failures, successful strategies and factory-level learning.
- `optimization`: model/agent routing, cost, latency, resource allocation, parallelism and scheduling; integrates with dmr-X.
- `control-plane`: CLI, REST/API, MCP, event streaming, UI integration and external automation.
- `adapters`: GitHub, Git providers, issue trackers, CI/CD, containers, browsers, model providers, agent runtimes and external tools.
- `profiles`: general factory plus specialized profiles such as Dark Factory.

## 5. Separation of concerns

The system must distinguish:

1. **Control plane** — intent, planning, policy, scheduling, state and observability.
2. **Execution plane** — isolated workspaces, agents, commands, builds, tests and deployments.
3. **Evidence plane** — immutable-ish artifacts, test results, diffs, logs, screenshots, traces and provenance.
4. **Memory plane** — durable project/factory knowledge and lessons.
5. **Governance plane** — protected mission, factory rules, acceptance policies, safety boundaries and immutable invariants.

No single LLM should be the system's source of truth. Deterministic state, policy, dependency, validation and scheduling mechanisms should be preferred wherever sufficient.

## 6. Worker model

Agents are workers, not the factory itself. Workers may be specialized by task: reconnaissance, architecture, implementation, debugging, testing, security, UX, documentation, migration, performance, release engineering, review, etc.

The factory may use different models and runtimes for different tasks and can run multiple workers concurrently when dependencies permit.

A worker should receive a **compiled task context**, not an indiscriminate dump of the repository or the entire factory memory. Relevant capabilities and skills are loaded just-in-time.

## 7. Repository understanding

Before substantial modification, Ghost Factory should build a repository model containing as applicable:

- file/module map
- language/framework inventory
- dependency graph
- symbol/reference graph
- API/interface map
- database/schema map
- configuration/environment map
- test map
- build/deployment map
- ownership and responsibility map
- architecture hypotheses with confidence
- known risks and hotspots
- historical changes when available

Repository understanding should be incrementally updated rather than rebuilt blindly after every edit.

## 8. Specification-driven development

The desired state must be represented explicitly. A factory run should be able to trace:

`objective -> requirements -> acceptance criteria -> design -> tasks -> changes -> tests -> evidence -> release`

When the request is ambiguous, the specification engine may invoke a Socratic clarification phase. The resulting specification/Seed becomes the authoritative intent artifact for the run. Specifications are living artifacts; changes that invalidate specifications or acceptance criteria must be detected.

## 9. Declarative factory graph

Factory workflows should be representable as version-controlled declarative graphs rather than only imperative agent prompts. The graph engine must support typed stages, conditional routing, parallel fan-out/fan-in, retries, checkpoints, human gates and event streams.

This follows the strongest Attractor concept: the workflow definition describes **what** the production graph is while the execution engine decides **how** to execute it. Agent/model backends remain replaceable.

## 10. Scheduler and autonomous work queue

Long-running factory operation should follow the strongest Symphony pattern without inheriting its tracker-specific scope:

- normalize work items from GitHub, issue trackers, ATHENA tasks, factory-generated regressions or APIs;
- determine eligibility deterministically;
- prioritize and dispatch with bounded concurrency;
- create deterministic isolated workspaces;
- stream worker events and resource metrics;
- reconcile work against current source-of-truth state;
- retry transient failures with backoff;
- stop work that becomes ineligible;
- recover after process restarts;
- preserve durable run/evidence history without making an LLM the scheduler.

The factory scheduler is intentionally **dumb where possible**. It should not ask an LLM what work exists when a deterministic state source can answer that question.

## 11. Isolation

Every meaningful run should have an isolated workspace/worktree or stronger sandbox. Parallel agents must not corrupt each other's state. Merges should occur through explicit integration gates.

Isolation should eventually support disposable containers/microVMs where the risk or task warrants it.

## 12. Governance perimeter

The factory must support a protected perimeter similar to the strongest pattern in Cole Medin's Dark Factory experiment:

- `MISSION`-like intent boundaries define what the project is and is not;
- `FACTORY_RULES`-like policies define how autonomous operation is allowed to occur;
- worker guidance defines coding conventions and repository-local procedures;
- critical governance files, acceptance policies and security boundaries cannot be modified by ordinary factory workers;
- attempted governance mutation is rejected before normal validation;
- privileged policy changes require an external authority such as a human or ATHENA governance decision.

The goal is not to make every file immutable. The goal is to prevent the system from quietly rewriting the rules by which it judges itself.

## 13. Verification philosophy

Verification must be independent enough to catch worker mistakes. When practical, the agent that writes a change should not be the only authority deciding that the change is correct.

Verification layers can include:

- formatting/linting
- type checking
- unit tests
- integration tests
- end-to-end tests
- browser interaction
- visual regression
- security analysis
- dependency/license checks
- performance/load tests
- mutation/adversarial tests
- hidden acceptance tests
- AI code review
- human approval gates

### Builder / validator separation

The builder and validator should be separate logical authorities for high-risk work. The validator should evaluate the **outcome against the specification and acceptance contract**, not merely judge whether the builder followed its own plan. Where test-gaming risk exists, holdout scenarios are authored before implementation and kept outside builder context.

This becomes the foundation for Level-5 operation: humans can stop reading implementation diffs because the acceptance system is independently capable of detecting failures.

## 14. Review & Verification Fabric

AI code review is a **verification capability**, not the factory's source of truth. Ghost Factory should provide a common review fabric capable of combining deterministic analyzers and multiple AI reviewer providers.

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
  lint/type/security PR-Agent/Kodus      tests/CI
  Semgrep/Sonar      OpenHands            runtime/browser
  dependency rules   Greptile*            security traces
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

External commercial services such as CodeRabbit or Greptile may be connected for benchmarking or optional review capacity, but neither is a kernel dependency.

### Review profiles

A versioned review profile defines:

- risk level and required depth;
- deterministic analyzers;
- AI reviewer classes;
- repository/context scope;
- security and compliance requirements;
- holdout requirements;
- evidence requirements;
- budget/latency limits;
- human approval policy.

Candidate profiles include `fast`, `standard`, `deep`, `security-critical`, `release`, `migration` and `autonomous-maintenance`.

### Finding contract

Every finding should be normalized with at least:

- stable finding ID and lineage;
- reviewer/source;
- category/rule;
- severity and confidence;
- artifact/symbol/line location;
- evidence references;
- specification/requirement linkage;
- impact/exploitability where applicable;
- proposed remediation;
- lifecycle status;
- reviewer independence metadata.

AI findings should not become acceptance blockers merely because an LLM stated them. High-severity findings should carry reproducible or independently corroborated evidence where practical.

### Finding fusion

Multiple reviewers can identify the same defect. The fabric clusters findings by location, semantic signature and evidence. Deterministic high-confidence security findings should not be diluted by model disagreement; several weak AI suspicions should not automatically become a critical blocker.

### Review lineage

Review state is tied to commit/run lineage. Subsequent commits trigger incremental analysis so resolved findings are not repeatedly rediscovered while regressions and new findings remain visible.

## 15. Evidence and acceptance

A run is not complete because an agent reports success. Completion requires an evidence bundle containing, as applicable:

- specification/Seed identity and version;
- task/dependency graph;
- changed artifacts and provenance;
- commands/tests executed;
- raw and summarized results;
- holdout results where applicable;
- review findings and corroboration;
- security and policy checks;
- screenshots/traces/browser evidence;
- resource/cost/latency measurements;
- validator verdict;
- deployment/rollback state.

Acceptance should be machine-readable so the factory, ATHENA and external clients can consume it without interpreting prose.

## 16. Convergence

A successful build is not defined as “the agent stopped.” The factory must measure convergence toward an explicit target.

```text
Target State
    |
    v
Observe Actual State
    |
    v
Compute Gap
    |
    +---- no material gap ---> ACCEPT
    |
    v
Plan Repair / Evolution
    |
    v
Execute
    |
    v
Independently Verify
    |
    +---- repeat
```

The convergence engine should prevent infinite loops using budgets, repeated-failure detection, regression detection, confidence thresholds, stagnation detection and escalation to stronger workers or humans.

Review findings can generate repair work, but the repair loop must re-enter the independent verification gate before acceptance. Reviewers cannot certify their own repairs merely because the finding disappeared.

Evolutionary loops may feed evaluation results back into the next specification/plan generation, but must not permit autonomous weakening of acceptance criteria merely to declare convergence.

## 17. Continuous maintenance

Ghost Factory is intended to remain useful after initial delivery. It should monitor software, detect dependency/security/build/test drift, diagnose regressions, propose or execute repairs according to policy, and maintain an auditable history of changes.

Regression discovery can create new work items automatically. The same factory then triages, implements, validates and integrates the repair.

## 18. Interfaces

The same factory should be usable by:

- humans
- ATHENA
- Dark Factory
- Hermes Agent
- Codex-style agents
- Claude Code-style agents
- CI/CD
- external automation
- other software agents

Primary integration surfaces should include CLI, API/REST, MCP and streaming events.

## 19. Autonomy target

Dan Shapiro's five-level model is used as a product maturity target rather than an implementation dependency:

- **Level 3:** agents produce implementation; humans review diffs.
- **Level 4:** humans define specifications and review plans/outcomes while agents execute the engineering loop.
- **Level 5:** the software factory is a black box from specification to working software; humans govern intent, policy and acceptance rather than routinely writing or reviewing implementation code.

Ghost Factory is explicitly designed for the Level-5 end state, but its architecture must also operate safely at lower autonomy levels. The human can remain at any gate without changing the underlying factory graph.

## 20. Factory bootstrapping

Ghost Factory should eventually be able to create a new project's factory perimeter from a PRD/specification. This includes generating or adapting:

- mission/scope contract;
- factory rules and protected paths;
- repository-local guidance;
- skills/capabilities;
- workflow graph;
- acceptance and holdout scenarios;
- CI/test harness;
- scheduler configuration;
- observability and evidence policies.

This borrows the strongest idea from Cole Medin's `build-dark-factory` skill while generalizing it beyond one coding-agent host.

## 21. Context architecture

The factory should use layered context rather than one giant prompt:

```text
Global factory policy
        +
Project mission / specification
        +
Task-specific compiled repository context
        +
Relevant skill/capability procedures
        +
Current run state and evidence
        +
Worker-local history
        =
Task context
```

Only the minimum sufficient context should be loaded into each worker. This improves cost, latency, context stability and reproducibility while allowing the repository-intelligence system to retrieve more information on demand.

## 22. Design rule

**Do not merge upstream projects blindly.** Borrow proven ideas and implementations where compatible, preserve clean internal contracts, and maintain explicit attribution/licensing/provenance for incorporated code.

The resulting Ghost Factory should be **better than any one upstream** by composing their strongest ideas into one coherent, deterministic, evidence-driven production system rather than becoming a patchwork of copied frameworks.
