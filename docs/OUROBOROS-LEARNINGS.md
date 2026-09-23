# Ghost Factory — Ouroboros Deep Learnings

**Status:** Adopted architecture guidance — September 2026
**Source:** Q00/ouroboros
**Purpose:** Translate the strongest Ouroboros concepts into Ghost Factory contracts without copying its implementation wholesale.

## 1. What Ghost Factory is taking

Ouroboros is a specification-first, local-first agent workflow/OS layer. Its central insight is that reliable agentic software delivery needs a contract around the model: clarify intent, freeze a specification, execute through replaceable runtimes, evaluate independently, record lineage, and evolve from failures. The project currently implements an interview/Seed flow, staged evaluation, evolutionary convergence, event-sourced persistence, runtime adapters, routing, resilience/stagnation handling and scoped plugin capabilities.

Ghost Factory adopts these as **factory primitives**, not as a replacement architecture.

## 2. The Build Contract / Seed

Ghost Factory introduces a canonical `BuildContract` concept derived from Ouroboros's Seed.

A BuildContract is the authoritative intent artifact for one factory job/generation. It should contain at least:

- job identity and parent lineage;
- objective and problem statement;
- explicit scope and non-goals;
- requirements;
- constraints and invariants;
- acceptance criteria;
- acceptance-criteria dependency tree;
- ontology/domain model where useful;
- architecture constraints/decisions;
- verification plan;
- holdout/hidden acceptance references without exposing protected cases to builders;
- exit/convergence conditions;
- budget/resource limits;
- autonomy and escalation policy;
- provenance and source references;
- contract version and hash.

The contract is immutable for a generation. A new generation may propose a successor contract, but it cannot silently weaken the previous contract to make a failing implementation pass.

### Important Ghost Factory extension

A BuildContract is broader than an Ouroboros Seed because Ghost Factory must govern a complete production lifecycle: repository state, deployment, security, operations, maintenance and rollback, not only an agent workflow.

## 3. Ambiguity gate

Before substantial execution, Ghost Factory should measure whether the request is sufficiently understood.

The factory should expose a deterministic, inspectable ambiguity/clarity report over dimensions such as:

- goal clarity;
- user/problem clarity;
- constraints clarity;
- acceptance clarity;
- domain/ontology completeness;
- repository understanding for brownfield work;
- operational/deployment clarity;
- security/compliance clarity.

Ouroboros uses a weighted ambiguity score and a default threshold of `<= 0.20`. Ghost Factory should **adopt the gate concept but not hard-code the exact number globally**. Thresholds should be policy/configuration based on risk. High-risk systems can require stricter clarity; low-risk prototypes can proceed with explicit force/waiver.

The result must say exactly what is unknown rather than only returning a number.

## 4. Socratic discovery

The clarification phase should ask questions that reduce uncertainty rather than simply collect preferences.

Ghost Factory should combine:

1. human answers;
2. repository archaeology;
3. issue/history analysis;
4. architecture inference;
5. existing test and runtime evidence;
6. external research when permitted;
7. project memory;
8. contradiction detection.

This produces a **Discovery Record**. The record becomes an input to BuildContract generation.

## 5. Acceptance Criteria Tree

Ouroboros decomposes acceptance criteria recursively. Ghost Factory should make this a first-class typed graph.

```text
BuildContract
  └── Acceptance Criteria
       ├── Capability A
       │    ├── A1
       │    ├── A2
       │    └── A3
       ├── Capability B
       │    ├── B1
       │    └── B2
       └── Non-functional
            ├── security
            ├── performance
            └── reliability
```

Each leaf should map to one or more verification methods and produce evidence. This enables traceability:

`objective -> requirement -> acceptance node -> task -> change -> test -> evidence -> verdict`

A parent criterion must not be marked complete merely because an agent completed its children; aggregation rules belong to the factory.

## 6. Double Diamond as an execution strategy

Ouroboros uses Discover -> Define -> Design -> Deliver as a reusable decomposition strategy.

Ghost Factory should support this as one strategy among several:

- Discover — gather repository/domain evidence;
- Define — lock the problem and acceptance boundary;
- Design — choose architecture and implementation approach;
- Deliver — execute bounded implementation and verification.

Other task types may use repair, migration, incident, refactor or research strategies. The graph engine chooses the appropriate strategy from the BuildContract rather than forcing every job through one template.

## 7. Three-stage evaluation

Ghost Factory adopts the ordering:

### Stage 1 — Mechanical

Cheap, deterministic checks first:

- format/lint;
- typecheck;
- compile/build;
- unit/integration tests;
- dependency checks;
- policy/perimeter checks.

### Stage 2 — Semantic

Determine whether the result actually satisfies the BuildContract:

- acceptance criteria evaluation;
- behavior checks;
- architecture/spec fidelity;
- UX/product semantics;
- runtime journey checks.

### Stage 3 — Consensus / adversarial escalation

Only when risk or uncertainty warrants it:

- independent models/agents;
- security specialists;
- adversarial validators;
- browser/visual judges;
- hidden holdouts;
- human/ATHENA governance.

The factory should not spend expensive model calls when deterministic checks already prove failure.

## 8. Builder and evaluator separation

The builder should not be the final authority on its own work.

For high-risk work, the evaluator receives:

- BuildContract;
- relevant repository state;
- output artifact;
- evidence;
- acceptance criteria;

but not the builder's private plan or assumptions when those could bias evaluation.

This complements Ghost Factory's existing holdout-engine design.

## 9. Event-sourced factory lineage

Ouroboros's event-sourced state model is particularly valuable for Ghost Factory.

Every significant lifecycle transition should produce an append-only event:

```text
JOB_CREATED
DISCOVERY_STARTED
CONTRACT_CRYSTALLIZED
PLAN_CREATED
TASK_DISPATCHED
WORKSPACE_CREATED
WORK_STARTED
ARTIFACT_CHANGED
TEST_EXECUTED
EVALUATION_COMPLETED
REPAIR_REQUESTED
GENERATION_CREATED
MERGE_APPROVED
DEPLOYED
ROLLED_BACK
JOB_CONVERGED
JOB_ESCALATED
```

Events should reference immutable IDs/hashes and external artifacts rather than duplicating large bodies. Checkpoints/snapshots can accelerate recovery while preserving the event lineage.

The lineage must make a run replayable enough to answer: **what happened, why did it happen, what evidence existed, and what changed the decision?**

## 10. Replayability and restart recovery

The execution engine must reconstruct current state from durable lineage/checkpoints after process or machine failure.

Workers remain disposable. The factory state survives them.

A resumed run must not accidentally repeat a completed side effect. Side-effecting operations need idempotency keys or durable completion records.

## 11. Evolutionary loop

Ghost Factory adopts the Ouroboros loop:

```text
Contract -> Execute -> Evaluate -> Reflect -> Next Generation
                    ^                         |
                    +-------------------------+
```

However, Ghost Factory defines evolution more broadly than ontology convergence. A generation may change:

- implementation;
- task decomposition;
- architecture proposal;
- worker assignment;
- model selection;
- verification strategy;
- context retrieval;
- resource allocation.

It may **not** autonomously lower acceptance requirements, remove evidence, bypass protected holdouts or mutate governance to force success.

## 12. Convergence and stopping

A factory loop needs an explicit stopping policy.

Ghost Factory should combine:

- acceptance coverage;
- evidence quality;
- contract satisfaction;
- regression status;
- repeated-failure detection;
- stagnation detection;
- diminishing returns;
- budget limits;
- time limits;
- maximum generations;
- risk thresholds.

Convergence is therefore a policy decision over evidence, not merely semantic similarity.

## 13. Stagnation detection

Ouroboros distinguishes failure patterns such as spinning, oscillation, no meaningful drift and diminishing returns. Ghost Factory should implement these as deterministic signals.

Examples:

- same failure repeated N times;
- two fixes alternately reintroduce each other's defects;
- tests improve but acceptance score does not;
- code changes increase while evidence does not improve;
- repeated model escalation produces identical output;
- the system keeps modifying files outside the causal surface.

When stagnation is detected, the factory can:

1. change strategy;
2. invoke a specialist;
3. re-run discovery;
4. widen repository research;
5. rollback to the last good generation;
6. escalate to a stronger model via dmr-X;
7. request human/ATHENA intervention.

## 14. Progressive model routing

Ouroboros's PAL Router reinforces an existing Ghost Factory principle: spend intelligence where it matters.

Ghost Factory delegates model selection to dmr-X. The factory supplies task complexity, risk, budget, latency target and evidence requirements; dmr-X selects a suitable worker/model and can escalate after failure.

Typical policy:

```text
cheap deterministic tool
      -> small/local model
      -> capable coding model
      -> frontier/reviewer
      -> specialist/human
```

Success can permit downgrade. Failure/risk can trigger escalation. Routing decisions become part of the evidence lineage.

## 15. Resilience and lateral thinking

When a task is stuck, do not repeatedly send the same prompt to the same worker.

Ghost Factory should support controlled strategy rotation such as:

- Hacker — attack assumptions and find exploit paths;
- Researcher — seek missing information;
- Simplifier — remove unnecessary complexity;
- Architect — reconsider system structure;
- Debugger — isolate the smallest causal failure;
- Contrarian — challenge the current interpretation.

These are **roles/strategies**, not necessarily separate permanent agents.

## 16. Capability and plugin boundary

Ouroboros's separation between a stable core, runtime adapters and user-level plugins is useful for Ghost Factory.

Ghost Factory should keep:

- factory kernel contracts stable;
- agent runtimes replaceable;
- domain capabilities installable;
- permissions explicit;
- audit/provenance automatic.

A capability should declare:

```yaml
name: browser.verify
inputs: [url, journey]
outputs: [trace, screenshots, verdict]
permissions: [network:sandbox]
risk: medium
cost_class: standard
```

Workers request capabilities; they do not receive unrestricted tool access by default.

## 17. Context and hot-reload principles

The useful Ouroboros lesson is not its exact command system. It is the principle that procedures and agents can be discovered and loaded on demand.

Ghost Factory should maintain a capability registry and compile only the procedures relevant to the current task. Updating a capability should not require rewriting the factory kernel.

## 18. Brownfield awareness

Ouroboros explicitly supports brownfield detection. Ghost Factory should make repository classification an early deterministic step:

- detect language/build systems;
- identify package managers;
- discover test commands;
- identify CI;
- detect monorepo/workspaces;
- locate architecture docs;
- inspect deployment manifests;
- identify generated code;
- identify protected paths;
- classify repository health.

The resulting repository profile informs the BuildContract and execution strategy.

## 19. What Ghost Factory deliberately does NOT copy

Ghost Factory should not become a clone of Ouroboros.

Do not make these mandatory dependencies:

- Ouroboros's Python/Pydantic implementation;
- its CLI/TUI command vocabulary;
- its exact ambiguity weights;
- its exact ontology similarity threshold;
- its specific runtime adapters;
- its SQLite schema;
- its model-provider choices;
- its plugin packaging model.

Ghost Factory is already designed as a polyglot Rust-centered factory with stronger repository intelligence, isolation, scheduling, evidence, holdouts, deployment and continuous maintenance.

## 20. Final synthesis

The Ouroboros contribution to Ghost Factory is best summarized as:

> **Every autonomous build needs a protected intent contract, an explicit uncertainty gate, an acceptance tree, staged independent evaluation, durable lineage, bounded evolutionary loops and a way to detect when the system is merely spinning.**

These concepts become Ghost Factory kernel contracts and should be testable independently of any particular LLM or coding-agent runtime.
