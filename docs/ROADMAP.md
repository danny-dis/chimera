# Ghost Factory — Implementation Roadmap

## Phase 0 — Architectural baseline

- Preserve the existing Rust workspace/scaffold.
- Keep the canonical architecture and upstream map in `docs/`.
- Define stable domain contracts before adding many integrations.
- Establish CI, formatting, linting and baseline tests.

## Phase 1 — Factory kernel

Implement durable primitives for:

- job/run identity
- state machines
- lifecycle transitions
- artifacts
- events
- policies
- capabilities
- budgets
- cancellation
- retries
- checkpoints
- provenance
- deterministic dependency scheduling

## Phase 2 — Execution substrate

Implement isolated workspaces and worker execution:

- Git worktrees
- containers
- command execution
- resource/time budgets
- worker sessions
- tool permissions
- cancellation/cleanup
- artifact collection

Add adapters for multiple coding-agent runtimes rather than hard-coding one model.

## Phase 3 — Repository intelligence

Build incremental repository understanding:

- language/framework detection
- file/module inventory
- symbol graph
- dependency graph
- API/interface graph
- tests and coverage map
- build/deployment map
- configuration map
- Git history signals
- architecture summaries
- risk/hotspot detection
- context compilation

## Phase 4 — Specification engine

Implement:

- requirement extraction
- ambiguity detection
- clarification loops
- acceptance criteria
- architecture decisions
- task decomposition
- dependency-aware task graph
- spec-to-code/test traceability

## Phase 5 — Factory graph

Build the execution graph engine with:

- sequential and parallel tasks
- conditional routing
- retries
- timeouts
- checkpoints
- human gates
- policy gates
- resource-aware scheduling
- dynamic worker selection

## Phase 6 — Verification and convergence

Implement independent verification and repair:

- test execution
- static analysis
- security checks
- browser/e2e testing
- visual verification
- adversarial/hidden tests
- acceptance evaluation
- gap analysis
- automatic repair loops
- regression detection
- escalation

## Phase 7 — Memory and optimization

Add:

- project memory
- factory memory
- run/evidence history
- strategy memory
- failure memory
- model/worker performance data
- cost optimization
- latency optimization
- resource scheduling
- adaptive routing

## Phase 8 — Control plane and integrations

Expose:

- CLI
- REST/API
- MCP
- event streaming
- UI integration
- GitHub adapter
- CI/CD adapters
- browser adapter
- model-provider adapters
- external agent adapters

## Phase 9 — Profiles

### General Factory

Optimized for arbitrary software projects, SaaS, applications, libraries, services and infrastructure.

### Dark Factory

ATHENA/Sovereign Mind profile with stronger autonomy, governance, memory, security, observability and ecosystem integration.

## Phase 10 — Self-hosting

Use Ghost Factory to build increasingly large portions of itself. Every self-modification must pass the same verification, evidence and rollback rules as external projects.

## Success criteria

Ghost Factory should eventually accept a high-level software objective and autonomously progress from repository discovery/specification through implementation, verification, integration and maintenance, while remaining auditable, bounded and replaceable at every major layer.
