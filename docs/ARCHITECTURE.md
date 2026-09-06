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
  -> Specify
  -> Plan
  -> Design
  -> Build
  -> Test
  -> Verify
  -> Review
  -> Integrate
  -> Deploy
  -> Observe
  -> Maintain
  -> Improve
       ^
       |
       +------ convergence / repair loop
```

Forking, modernization, migration, re-platforming, dependency replacement and repair are first-class operations, not special cases.

## 4. Core subsystems

- `factory-kernel`: lifecycle, job identity, state machines, contracts, policy boundaries and orchestration primitives.
- `agent-runtime`: interchangeable coding/reasoning workers and worker lifecycle management.
- `repository-intelligence`: repository archaeology, indexing, symbol/dependency graphs, architecture inference and context compilation.
- `specification-engine`: requirements, acceptance criteria, architecture decisions, specifications and executable task graphs.
- `factory-graph`: declarative/dynamic workflows, dependencies, branching, checkpoints and convergence.
- `verification-engine`: unit/integration/e2e tests, static analysis, security checks, browser verification, visual checks and adversarial evaluation.
- `convergence-engine`: compare desired state with actual state, identify gaps, repair, re-run verification and repeat until acceptance or escalation.
- `memory`: project memory, run history, decisions, failures, successful strategies and factory-level learning.
- `optimization`: model/agent routing, cost, latency, resource allocation, parallelism and scheduling.
- `control-plane`: CLI, REST/API, MCP, event streaming, UI integration and external automation.
- `adapters`: GitHub, Git providers, CI/CD, containers, browsers, model providers, agent runtimes and external tools.
- `profiles`: general factory plus specialized profiles such as Dark Factory.

## 5. Separation of concerns

The system must distinguish:

1. **Control plane** — intent, planning, policy, scheduling, state and observability.
2. **Execution plane** — isolated workspaces, agents, commands, builds, tests and deployments.
3. **Evidence plane** — immutable-ish artifacts, test results, diffs, logs, screenshots, traces and provenance.
4. **Memory plane** — durable project/factory knowledge and lessons.

No single LLM should be the system's source of truth. Deterministic state, policy, dependency, validation and scheduling mechanisms should be preferred wherever sufficient.

## 6. Worker model

Agents are workers, not the factory itself. Workers may be specialized by task: reconnaissance, architecture, implementation, debugging, testing, security, UX, documentation, migration, performance, release engineering, etc.

The factory may use different models and runtimes for different tasks and can run multiple workers concurrently when dependencies permit.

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

Specifications are living artifacts. Changes that invalidate specifications or acceptance criteria must be detected.

## 9. Convergence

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
Plan Repair
    |
    v
Execute
    |
    v
Verify
    |
    +---- repeat
```

The convergence engine should prevent infinite loops using budgets, repeated-failure detection, regression detection, confidence thresholds and escalation to stronger workers or humans.

## 10. Isolation

Every meaningful run should have an isolated workspace/worktree or stronger sandbox. Parallel agents must not corrupt each other's state. Merges should occur through explicit integration gates.

Isolation should eventually support disposable containers/microVMs where the risk or task warrants it.

## 11. Verification philosophy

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
- human approval gates

## 12. Continuous maintenance

Ghost Factory is intended to remain useful after initial delivery. It should monitor software, detect dependency/security/build/test drift, diagnose regressions, propose or execute repairs according to policy, and maintain an auditable history of changes.

## 13. Interfaces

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

## 14. Design rule

**Do not merge upstream projects blindly.** Borrow proven ideas and implementations where compatible, preserve clean internal contracts, and maintain explicit attribution/licensing/provenance for incorporated code.
