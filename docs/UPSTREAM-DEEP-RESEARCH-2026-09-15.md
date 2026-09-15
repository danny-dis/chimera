# Ghost Factory — Deep Upstream Research & Architecture Synthesis

**Date:** 2026-09-15  
**Status:** Canonical research record  
**Scope:** OpenAI Symphony, StrongDM Attractor + AttractorBench, Cole Medin's Dark Factory experiment + skills, Q00 Ouroboros, and Dan Shapiro's Five Levels.

This document records what was checked, what Ghost Factory takes from each project, what it deliberately does **not** copy, and the resulting architectural requirements.

## 1. Executive conclusion

Ghost Factory is not another coding agent and not a single workflow. It is the **production system surrounding coding agents**.

The upstreams divide the problem cleanly:

| Source | Strongest contribution | Ghost Factory destination |
|---|---|---|
| OpenAI Symphony | Long-running dispatch, reconciliation, isolated workspaces, bounded concurrency | Scheduler + run supervisor |
| StrongDM Attractor | Declarative graph/NLSpec, typed handlers, graph validation, goal gates, evented execution | Factory Workflow IR + compiler + graph runtime |
| AttractorBench | Deterministic conformance testing from large specs, granular scoring, cost-aware reproducibility | Factory conformance benchmark |
| Cole Dark Factory | Real unattended operating loop, builder/validator separation, holdouts, protected governance, dumb dispatcher, budgets, flood protection, regression loop | Dark Factory profile + reliability subsystem |
| Cole Skills | Just-in-time procedural skills, prime/plan/implement/validate/review, worktrees, hooks, drift/process evolution | Capability/skill registry |
| Ouroboros | Interview-gated specification, immutable Seed, staged evaluation, event lineage, evolutionary loop, stagnation handling, multi-runtime abstraction | BuildContract + evolution/convergence + lineage |
| Dan Shapiro | Clear autonomy maturity model | Product maturity target: Level 5 |

The key synthesis is:

```text
Human / ATHENA intent
        |
        v
Discovery + Socratic ambiguity reduction
        |
        v
Protected BuildContract / Seed + Acceptance Tree
        |
        v
Repository Intelligence + Software World Model
        |
        v
Workflow Compiler -> typed Factory Workflow IR
        |
        v
Symphony-style scheduler / supervisor
        |
        v
isolated worker runs
        |
        +---- builder
        +---- researcher
        +---- tester
        +---- security worker
        +---- reviewer
        +---- specialist tools/models
        |
        v
Independent staged verification + hidden holdouts
        |
        v
Evidence + acceptance gate
        |
        +---- PASS -> integrate -> deploy -> observe
        |
        +---- FAIL -> diagnose -> strategy change -> repair
                              |
                              v
                    convergence / evolution
                              |
                              +---- stagnation -> escalate/stop
```

## 2. OpenAI Symphony — deep extraction

### What the current specification proves

Symphony defines itself as a long-running automation service that continuously reads work from an issue tracker, creates an isolated workspace per issue, and runs a coding-agent session inside it. Its specification explicitly separates policy, configuration, coordination, execution, integration and observability layers. It emphasizes bounded concurrency, deterministic workspace identity, eligibility checks, reconciliation, exponential backoff, restart recovery and operator-visible structured logs.

### What Ghost Factory adopts

1. **Scheduler is a first-class subsystem.** It owns dispatch, eligibility, concurrency, retries, cancellation and reconciliation.
2. **Work items are normalized.** GitHub issues, Linear tickets, ATHENA tasks, regressions and API requests become a common schedulable model.
3. **Per-work-item isolation.** Every meaningful run gets a deterministic workspace/worktree and optionally a container/microVM.
4. **Reconciliation is mandatory.** The scheduler must re-check source-of-truth state rather than trusting stale queue state.
5. **Restart recovery is a design requirement.** Durable events/checkpoints reconstruct enough state to resume safely.
6. **Repository-owned workflow policy.** Project-local workflow/configuration is versioned with the repository, but privileged governance remains protected from ordinary workers.
7. **Host-side secrets stay out of worker environments where possible.** Capabilities should be brokered rather than indiscriminately inherited.
8. **Dumb dispatch.** Deterministic scheduling should decide what is eligible; LLMs should not hallucinate work items.

### What Ghost Factory adds beyond Symphony

Symphony intentionally does not try to be a general workflow engine, validation system, knowledge system or multi-tenant control plane. Ghost Factory does.

Ghost Factory therefore keeps Symphony's scheduler narrow and places richer reasoning in the specification engine, workflow compiler, repository intelligence, verification engine and convergence engine.

## 3. StrongDM Attractor — deep extraction

Attractor is an NLSpec-driven software-factory foundation. The repository exposes separate specifications for the pipeline engine, coding-agent loop and unified LLM client. The important architectural lesson is not a particular implementation language; it is the separation between declarative workflow, execution runtime and model/provider abstraction.

### Concepts adopted

- typed workflow nodes and handlers;
- explicit start/exit semantics;
- conditional routing;
- sequential and parallel execution;
- goal/acceptance gates;
- retries with bounded semantics;
- checkpoints and resumability;
- event streams;
- human gates;
- context-fidelity controls;
- replaceable coding-agent runtime;
- provider-neutral model client concepts;
- workflow validation before execution.

### Ghost Factory transformation

Attractor's graph becomes the **Factory Workflow IR**, but Ghost Factory makes it richer:

```text
Attractor graph
      |
      +--> Factory Workflow IR
             |
             +--> governance obligations
             +--> evidence obligations
             +--> holdout obligations
             +--> resource/budget constraints
             +--> rollback requirements
             +--> capability requirements
             +--> Software World Model references
             +--> convergence semantics
```

DOT remains a useful authored/interchange/visualization format, not the canonical runtime state representation.

### Important boundary

The workflow graph and the software-state graph are distinct:

- **Workflow Graph:** how the factory changes software.
- **Software World Model:** what the software currently is.

Nodes in the workflow reference entities in the World Model. This enables impact-aware planning and verification without collapsing both concepts into one graph.

## 4. AttractorBench — deep extraction

AttractorBench is particularly important because it evaluates **implementation from a large natural-language specification**, not just isolated bug fixing. It uses language-agnostic contracts, deterministic mock services, granular conformance tests, weighted scoring and cost/token tracking. Its published tiers cover LLM SDK, coding-agent loop and pipeline behavior.

### Ghost Factory benchmark requirements

Ghost Factory must benchmark itself at multiple levels:

| Tier | Ghost Factory capability |
|---|---|
| 0 | Kernel/plumbing smoke tests |
| 1 | Worker runtime and capability contracts |
| 2 | Workflow IR/compiler/executor conformance |
| 3 | Repository understanding and context compilation |
| 4 | Spec -> implementation -> independent verification |
| 5 | Brownfield migration/fork/repair |
| 6 | Continuous maintenance and regression recovery |
| 7 | Factory self-build/self-repair |

Each benchmark run should capture:

- acceptance/conformance;
- requirements coverage;
- escaped defects;
- verification precision/recall where measurable;
- token and monetary cost;
- wall-clock time;
- retries;
- worker/model changes;
- human intervention;
- evidence completeness;
- regression rate;
- run-to-run variance.

Benchmark specifications and fixtures must be pinned by version/commit so scores remain reproducible.

## 5. Cole Medin Dark Factory — deep extraction

Cole's current public experiment is valuable because it demonstrates the **operating system of an unattended factory**, not merely a prompt.

### Reliability mechanisms Ghost Factory adopts

#### 5.1 Builder and validator are separate authorities

The builder creates the change. The validator judges the outcome against the issue/specification and acceptance contract. The validator must not be given the builder's implementation plan when that would leak information that makes test gaming easier.

#### 5.2 Holdout scenarios

Acceptance scenarios can be authored before implementation and hidden from the builder. This is a direct defense against an agent optimizing specifically for visible tests.

Ghost Factory generalizes this into a Holdout Engine with:

- protected scenario storage;
- builder-context exclusion;
- independent execution;
- provenance and versioning;
- calibrated reveal policy;
- anti-leakage checks.

#### 5.3 Protected governance perimeter

Mission, factory rules, agent guidance and other critical policy files must not be ordinary worker-editable files. The worker cannot rewrite the rules by which its own work is judged.

Ghost Factory strengthens this by representing governance in the control/governance plane and enforcing it before integration, not merely by hoping a workflow prompt is respected.

#### 5.4 Deterministic dispatcher

Cole's dispatcher is intentionally simple. This is a major lesson: coordination should not become another LLM hallucination surface. Ghost Factory's scheduler should remain deterministic-first.

#### 5.5 Finish in-flight work before starting endless new work

Scheduling policy must prevent the factory from continuously triaging new work while existing implementation/validation work starves.

#### 5.6 Flood/rate protection

Autonomous intake must be bounded. The factory needs quotas by project, source, actor, time window, cost and risk class.

#### 5.7 Per-node budgets

Every expensive workflow node needs an explicit budget envelope. Budgets are inherited and narrowed through the workflow rather than discovered after spend occurs.

#### 5.8 Self-generated regressions

Scheduled comprehensive tests can create new work items when the product regresses. This closes the loop from observation -> issue -> factory execution.

### Important maturity qualification

Cole's experiment is not proof that unrestricted Level 5 is solved. Its own documentation describes a Level-4 boundary and a protected human-authored perimeter. Ghost Factory treats it as evidence for **specific reliability mechanisms**, not as proof that fully autonomous software engineering is solved.

## 6. Cole Skills — deep extraction

The skills project provides a different lesson: capability should be **loaded just in time**.

Ghost Factory therefore needs:

```text
Capability Registry
  |
  +-- compact index
  |
  +-- discovery metadata
  |
  +-- task/risk matching
  |
  +-- permission requirements
  |
  +-- versioned procedure
  |
  +-- evidence expectations
  |
  +-- compatibility constraints
```

Canonical procedural families:

- repository priming;
- planning;
- implementation;
- validation;
- review;
- worktree management;
- hooks;
- drift detection;
- process retrospectives;
- factory construction/evolution.

A skill is a procedure/capability contract, not a permanently loaded persona.

## 7. Ouroboros — deep extraction

Ouroboros currently frames itself as an Agent OS with a stable kernel around Seed, Ledger, Runtime, MCP and safety boundaries. It explicitly supports interview -> seed -> execute -> evaluate -> evolve, replayable event lineage, staged evaluation, stagnation detection and many replaceable coding-agent runtimes.

### Ghost Factory adopts

1. **Socratic ambiguity gate** before substantial execution.
2. **Immutable BuildContract/Seed** for each generation.
3. **Acceptance Criteria Tree** that traces requirements to tests/evidence.
4. **Staged evaluation:** cheap mechanical -> semantic -> expensive consensus/adversarial/human.
5. **Event-sourced lineage** so disposable workers do not contain the system's memory.
6. **Evolutionary generations** where evaluation can produce a successor strategy/specification.
7. **Stagnation detection** for spinning, oscillation, no-progress and diminishing returns.
8. **Lateral recovery strategies** such as researcher, simplifier, architect, contrarian and debugger.
9. **Progressive routing**: cheap/deterministic first, stronger capability on justified escalation.
10. **Multi-runtime abstraction** so the factory contract is not coupled to one coding agent.

### Ghost Factory deliberately changes one important idea

Ouroboros can evolve a seed/specification. Ghost Factory allows evolution only inside a protected intent/governance envelope. An evaluation failure may produce a new generation, but the system cannot lower an acceptance threshold, delete a required scenario or rewrite a security invariant merely to obtain convergence.

## 8. Dan Shapiro — operating model

The Five Levels are used as a maturity model:

- Level 0: autocomplete.
- Level 1: discrete task execution.
- Level 2: pair programming.
- Level 3: AI developer with human review.
- Level 4: AI engineering team where humans specify/manage and agents execute.
- Level 5: software factory where specifications enter and working software exits without routine human implementation work.

Ghost Factory is designed for Level 5, but must support safe operation at Levels 3 and 4. The human/ATHENA can remain inserted at any gate without replacing the underlying machinery.

## 9. Cross-project design rules now locked

1. Agents are workers; Ghost Factory is the factory.
2. Deterministic coordination beats LLM coordination when the state can be computed deterministically.
3. Intent, execution state and evidence are different kinds of truth.
4. Protected intent cannot be weakened by the worker being evaluated.
5. Builder and acceptance authority should be independent for consequential work.
6. Hidden holdouts are first-class when visible tests can be gamed.
7. Every meaningful run has an evidence bundle.
8. Every autonomous loop has a budget and termination condition.
9. Repeated failure changes strategy; repeating the same prompt is not convergence.
10. Source-of-truth reconciliation beats stale queue state.
11. Disposable workers must not hold durable factory truth.
12. Capabilities and skills are discovered/loaded just in time.
13. Model/provider/runtime selection is a capability-routing concern, delegated to DMR-X.
14. Workflow graphs are typed, versioned and validated before execution.
15. Workflow and software-world graphs remain distinct but linked.
16. Brownfield work begins with repository archaeology and risk discovery.
17. Rate limits and intake quotas are part of factory operations.
18. In-flight work must not starve behind endless new intake.
19. Regression discovery can create new work, closing the maintenance loop.
20. Self-improvement can optimize implementation strategy, but not the acceptance contract.
21. All borrowed upstream components remain replaceable behind Ghost Factory contracts.
22. Benchmarking the factory itself is a product requirement.
23. The architecture must remain useful even when NOESIS/memory is unavailable; memory improves the factory but is not required for basic correctness.
24. Dark Factory is a Ghost Factory profile embedded into ATHENA, not a second factory core.

## 10. Resulting Ghost Factory capability map

```text
                           GHOST FACTORY
                                |
        +-----------------------+-----------------------+
        |                       |                       |
   CONTROL/GOVERNANCE      SOFTWARE UNDERSTANDING   EXECUTION
        |                       |                       |
   BuildContract           Repository model        Scheduler
   Policy perimeter        World model             Workspaces
   Budgets                 Context compiler        Worker runtime
   Human/ATHENA gates      Impact analysis          DMR-X routing
        |                       |                       |
        +-----------------------+-----------------------+
                                |
                          FACTORY GRAPH
                                |
                   typed IR + compiler + runtime
                                |
                +---------------+---------------+
                |                               |
           VERIFICATION                    EVIDENCE
                |                               |
       staged evaluation                  provenance
       hidden holdouts                    events
       security                           artifacts
       adversarial                        traces
                |                               |
                +---------------+---------------+
                                |
                         CONVERGENCE
                                |
             repair / strategy change / rollback
                                |
                         MAINTENANCE LOOP
                                |
                      regression -> new work
                                |
                         FACTORY LEARNING
```

## 11. Implementation consequence

The next implementation sequence is not "build a giant coding agent." It is:

1. freeze kernel contracts;
2. implement event/lineage and BuildContract primitives;
3. implement isolated worker execution;
4. implement deterministic scheduler/reconciliation;
5. implement typed Workflow IR + compiler + validator;
6. implement repository intelligence + context compiler;
7. implement capability registry/JIT skills;
8. implement staged independent verification + holdouts;
9. implement evidence/acceptance;
10. implement convergence/stagnation/strategy rotation;
11. integrate DMR-X capability routing;
12. add maintenance/regression scheduling;
13. add control-plane APIs/events/UI;
14. build the conformance benchmark;
15. self-host Ghost Factory and use it to improve itself.

The product should be built in this order because the factory's reliability comes from the **contracts and verification system around workers**, not from choosing a more powerful coding model.
