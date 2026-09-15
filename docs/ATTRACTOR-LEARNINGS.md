# Ghost Factory — Attractor Deep Learnings

**Status:** Canonical research translation — September 2026

## 1. Purpose

StrongDM's Attractor is one of the most important upstream references for Ghost Factory. It is not treated as the Ghost Factory architecture. It is the source of several foundational mechanisms for making agentic software production explicit, inspectable, resumable and independently testable.

The upstream repository publishes three NLSpecs:

1. Attractor pipeline engine.
2. Coding Agent Loop.
3. Unified LLM Client.

Attractor's core insight is that a software workflow should be an explicit directed graph rather than an implicit sequence hidden inside one agent prompt. Nodes represent stages and edges represent transitions; the engine owns traversal, state and extensibility while worker/model implementations remain replaceable.

Ghost Factory adopts that principle and extends it into a full software-production system.

## 2. What Ghost Factory takes from Attractor

### 2.1 Workflow-as-data

The workflow must be a durable artifact. It should be inspectable, versioned, diffable, replayable and renderable.

Ghost Factory therefore requires a canonical **Factory Workflow IR**. DOT is supported as an interoperability and visualization format, but it is not the long-term internal representation because Ghost Factory needs richer typed metadata, dynamic graph mutation, evidence contracts, resource requirements, policy constraints and links into the Software World Model.

```text
PRD / intent
    -> workflow compiler
    -> Factory Workflow IR
       |-> DOT view/import/export
       |-> visual graph
       |-> execution engine
       |-> audit/evidence
```

### 2.2 Declarative versus imperative separation

A workflow declares what stages, dependencies and acceptance relationships exist. The runtime decides how to execute them using available workers, resources and policies.

This separation prevents the factory graph from becoming coupled to one model, one coding agent, one cloud provider or one machine.

### 2.3 Typed node handlers

Attractor maps node shapes/types to handlers and uses a registry so new handlers can be added without changing the core traversal engine.

Ghost Factory generalizes this into a **Capability/Worker Handler Registry**. Handler categories should include:

- reasoning/LLM task
- coding task
- repository analysis
- shell/tool execution
- test execution
- browser/UI task
- security scan
- performance benchmark
- human gate
- approval/policy gate
- parallel fan-out
- fan-in/aggregation
- supervisor loop
- deployment
- rollback
- observation/monitoring
- evidence collection
- dynamic planning

The graph engine should know the contract, not the internals of each handler.

### 2.4 Conditional routing

Attractor's edge conditions, labels and weights form a small routing language. Ghost Factory should preserve deterministic condition evaluation and expand it with typed predicates over:

- task state
- worker result
- test/evaluation results
- evidence availability
- policy state
- resource availability
- risk classification
- budget consumption
- repository state
- Software World Model facts
- convergence metrics

LLMs may propose a route when deterministic rules cannot decide, but the final routing policy must remain explicit and auditable.

### 2.5 Parallel fan-out/fan-in

Independent graph branches should execute concurrently and synchronize through explicit join semantics. Ghost Factory adds dependency-aware scheduling so parallelism is not merely a graph feature: it is also a resource-allocation decision.

```text
Architecture
   |\
   | +--> Backend
   | +--> Frontend
   | +--> Data layer
   | +--> Security model
   |
   +-----> join / reconcile / integrate
```

### 2.6 Checkpoint and resume

Attractor checkpoints after node execution. Ghost Factory turns this into a durable run-state contract.

A run must survive:

- process crash
- worker crash
- model/provider outage
- host restart
- temporary network failure
- human pause
- scheduler restart
- deployment interruption

A checkpoint should identify graph version, BuildContract version, node state, attempt number, worker identity, workspace/artifact references, evidence references, resource consumption and replay metadata.

### 2.7 Event streams

Attractor keeps the pipeline engine headless and exposes events for TUI/web/IDE consumers. Ghost Factory should make the event stream a first-class protocol, not a UI convenience.

Events should be append-only and typed, covering:

- run lifecycle
- graph transitions
- worker lifecycle
- tool calls
- resource usage
- checkpoint creation
- evidence creation
- policy decisions
- human decisions
- verification results
- convergence decisions
- retries/escalations
- merge/deploy/rollback

This event stream becomes the live control-plane feed and a source for durable lineage.

## 3. Context fidelity is a first-class runtime decision

Attractor explicitly recognizes that sending the same amount of context to every node is undesirable. Its pipeline supports context-fidelity modes and thread reuse.

Ghost Factory should generalize this into **Context Compilation Policy**.

Possible levels:

- `minimal`: task and immediate constraints only
- `compact`: task + relevant repository summaries + current evidence
- `targeted`: selected files/symbols/decisions/tests
- `full`: complete relevant task/session history
- `reconstruct`: rebuild context from durable evidence and repository state

The context compiler should select fidelity based on task complexity, uncertainty, worker capability, cost budget and failure history.

This connects directly to repository intelligence and NOESIS without making NOESIS a mandatory runtime dependency.

## 4. Model stylesheet becomes Worker Policy

Attractor's model stylesheet lets graph authors express model/provider defaults by node or class. Ghost Factory should preserve the idea but route actual worker selection through DMR-X.

```text
Workflow requirement
       -> capability requirements
       -> DMR-X policy query
       -> eligible workers/models/tools
       -> selected execution plan
```

The workflow should request capabilities and constraints rather than hard-code a vendor whenever possible.

Example:

```text
security_review {
    capability = security-analysis
    risk = high
    multimodal = optional
    min_reliability = 0.95
}
```

DMR-X can then choose an appropriate model, local specialist, deterministic scanner or combination.

## 5. Human gates become governance primitives

Attractor's human interviewer pattern should be separated into three kinds of gates:

1. **Human preference gate** — asks which acceptable option the user prefers.
2. **Human approval gate** — requires explicit authorization for a consequential action.
3. **Governance gate** — policy/ATHENA can approve or reject an operation, with human escalation where required.

The graph must be able to pause and resume without losing state.

## 6. Goal gates become acceptance contracts

Attractor can mark nodes as goal-gated so a pipeline cannot exit without required success. Ghost Factory generalizes this into an explicit acceptance contract.

A graph should not be able to declare success merely because the last node completed.

```text
run complete
   -> acceptance evaluator
      -> required goals satisfied?
         yes -> accept
         no  -> repair/retry/escalate
```

Acceptance must be linked to the protected BuildContract and Acceptance Criteria Tree.

## 7. Retry is not enough: adaptive recovery

Attractor supports bounded retries and retry targets. Ghost Factory expands this into **Recovery Strategy Selection**.

After a failure the factory should classify it before retrying:

```text
failure
  -> classify
     |-> transient -> retry/backoff
     |-> tool failure -> repair environment
     |-> context failure -> recompile context
     |-> implementation failure -> repair
     |-> architecture failure -> revisit design
     |-> worker weakness -> switch worker/model
     |-> specification ambiguity -> clarification gate
     |-> acceptance failure -> targeted remediation
     |-> repeated failure -> strategy rotation/escalation
```

Repeatedly executing the same failed node with the same conditions is not considered progress.

## 8. Supervisor loops

Attractor includes a supervisor-loop concept for observe/steer/wait cycles. Ghost Factory should use this for long-running work, but keep supervision deterministic where possible.

A supervisor may:

- observe child worker state;
- enforce time/resource budgets;
- inject steering instructions;
- pause or cancel a worker;
- restart from checkpoint;
- spawn a specialist;
- trigger verification;
- escalate to a human or ATHENA;
- terminate a stalled run.

The supervisor is not another always-on LLM. It is primarily a state machine with optional reasoning hooks.

## 9. Transformations and graph compilation

Attractor's transform/extensibility idea suggests that workflows should be transformable before execution.

Ghost Factory should support compiler passes such as:

- expand reusable workflow templates;
- insert mandatory security gates for high-risk projects;
- add evidence collectors;
- insert hidden-holdout verification;
- add checkpoint boundaries;
- insert cost/resource guards;
- parallelize independent tasks;
- serialize conflicting tasks;
- add rollback paths;
- specialize workers through DMR-X;
- attach ATHENA governance gates;
- add brownfield reconnaissance stages.

This is the beginning of a **Workflow Compiler**, not merely a parser.

## 10. Graph linting should become factory static analysis

Attractor validates missing start/exit nodes, broken references, orphaned nodes and invalid attributes. Ghost Factory should add a compiler/linter that checks:

- unreachable stages;
- dead-end stages;
- cycles without bounded exit/retry semantics;
- missing acceptance gates;
- missing rollback paths for destructive operations;
- conflicting workspace ownership;
- impossible resource requirements;
- unbounded fan-out;
- retry storms;
- governance bypasses;
- evidence gaps;
- workers without required capabilities;
- acceptance criteria without verification;
- verification without provenance;
- deployment without rollback/observation policy.

The graph should fail compilation before execution when a structural invariant is violated.

## 11. The most important extension: two connected graphs

Attractor primarily models the **production workflow graph**.

Ghost Factory needs a second graph: the **Software World Model**.

```text
Factory Workflow Graph                 Software World Model
-----------------------                --------------------
Research                               Feature
   |                                     |
Design                                  API
   |                                     |
Build                                   Service
   |                                     |
Test                                    Database
                                         |
Review                                  Deployment
```

The two graphs must be linked.

Example:

```text
workflow node: migrate-auth
        |
        +--> changes: auth-service, users-table
        +--> affects: login-api, mobile-client
        +--> verification: auth-e2e, migration-test
```

This lets the factory reason about impact rather than blindly executing a task list.

## 12. Dynamic graphs

DOT-style workflows are excellent for authored plans, but Ghost Factory must support runtime graph expansion.

A worker can discover a dependency that did not exist in the original plan:

```text
Research
   -> discover payment provider dependency
   -> compile new task
   -> security review
   -> implementation
   -> integration
```

Dynamic graph mutation must be controlled, versioned and evidence-backed. The factory should record who/what caused a graph mutation and why.

A mutated workflow must remain inside the protected BuildContract and policy perimeter.

## 13. AttractorBench lessons for Ghost Factory

AttractorBench is especially valuable because it evaluates whether coding agents can implement large systems from natural-language specifications. It uses deterministic mock services, language-agnostic CLI contracts, granular conformance tests, weighted scoring and explicit cost tracking. Its tiers separately test the Unified LLM SDK, Coding Agent Loop and Attractor Pipeline.

Ghost Factory should adopt the methodology rather than depend on the benchmark.

### Factory conformance benchmark

Create a Ghost Factory benchmark suite with tiers such as:

- Tier 0: factory plumbing
- Tier 1: kernel contracts
- Tier 2: worker runtime
- Tier 3: workflow compiler/executor
- Tier 4: repository intelligence
- Tier 5: specification-to-implementation
- Tier 6: brownfield migration
- Tier 7: independent verification/convergence
- Tier 8: long-running maintenance
- Tier 9: complete product build

Every tier should expose deterministic interfaces and independent verifiers.

Track at minimum:

- acceptance score
- requirement coverage
- defect escape rate
- verification false-negative/false-positive rate
- cost
- token usage
- wall-clock time
- retry count
- worker diversity
- recovery success
- regression rate
- human intervention rate
- evidence completeness

### Reproducibility

Benchmark runs should pin factory version, worker/model versions, benchmark version, environment and configuration. Multiple attempts should report variance instead of treating one successful run as definitive.

## 14. Attractor's NLSpec idea should influence Ghost Factory's specifications

A major upstream lesson is that a specification can be written for direct consumption by coding agents and independently validated against a Definition of Done.

Ghost Factory should formalize:

```text
Human intent
   -> BuildContract
   -> Acceptance Criteria Tree
   -> implementation task graph
   -> machine-readable DoD
   -> evidence requirements
   -> independent verifier
```

A BuildContract should contain:

- objective;
- scope and non-scope;
- domain ontology;
- constraints;
- invariants;
- acceptance criteria;
- evidence requirements;
- resource budget;
- risk budget;
- allowed capabilities;
- prohibited operations;
- termination conditions;
- rollback requirements;
- generation lineage.

## 15. Coding Agent Loop lessons

The companion coding-agent specification demonstrates that a coding worker needs more than an LLM call. It needs session state, tools, execution environment, event lifecycle, steering, error handling and potentially subagent orchestration.

Ghost Factory therefore treats the agent runtime as a **worker protocol** with:

```text
Session
  + identity
  + workspace
  + capability grants
  + context
  + model/worker selection
  + tool registry
  + event stream
  + steering channel
  + checkpoint
  + resource accounting
  + termination state
```

The runtime must be replaceable. A Ghost Factory worker may be OpenHands, Codex-style, Claude Code-style, a lightweight local agent, a specialist model, or a deterministic program.

## 16. Unified LLM lessons, but DMR-X owns routing

Attractor's Unified LLM Client demonstrates the value of a stable provider-independent interface and separate request/response/stream translation.

Ghost Factory should preserve those clean adapter boundaries but delegate routing and provider selection to DMR-X. This avoids creating a second model-routing subsystem.

The Ghost Factory contract should be capability-oriented:

```text
Factory task
  -> capability request
  -> DMR-X
  -> provider/model/runtime/tool plan
  -> execution
```

## 17. New Ghost Factory concepts derived from the synthesis

### 17.1 Workflow IR

Canonical typed intermediate representation between authored intent and runtime execution.

### 17.2 Workflow compiler

Transforms templates and generated plans into policy-compliant executable graphs.

### 17.3 Software World Model

Structured representation of the software being changed, independent from the workflow graph.

### 17.4 Acceptance Contract Compiler

Turns requirements and acceptance criteria into executable verification obligations.

### 17.5 Recovery Planner

Chooses repair, retry, context recompilation, worker replacement, rollback or escalation based on failure evidence.

### 17.6 Evidence Ledger

Append-only references connecting intent, graph transitions, workers, commands, artifacts, tests, decisions and acceptance.

### 17.7 Factory Conformance Suite

A deterministic benchmark and regression suite for Ghost Factory itself.

### 17.8 Workflow Mutation Ledger

Every runtime graph change records its source, reason, policy authorization, affected nodes and resulting graph version.

### 17.9 Capability contracts

Workers advertise capabilities and constraints. Workflows request capabilities. DMR-X resolves eligible implementations.

### 17.10 Stagnation detector

The factory recognizes repeated identical failures, oscillating changes, diminishing improvement and excessive cost without convergence.

## 18. What NOT to copy

Ghost Factory should not inherit the following as hard constraints from Attractor:

- DOT as the only internal representation;
- one provider/client stack;
- one coding-agent implementation;
- one model-selection mechanism;
- simple retry as the universal recovery strategy;
- pipeline completion as equivalent to software correctness;
- human gates as the only governance mechanism;
- static workflows as the only workflow mode;
- a workflow engine that knows nothing about the software's actual architecture.

## 19. Canonical relationship

```text
                    GHOST FACTORY
                          |
             +------------+-------------+
             |                          |
     Software World Model       Factory Workflow IR
             |                          |
             +------------+-------------+
                          |
                   Workflow Compiler
                          |
                    Policy Compiler
                          |
                    Scheduler
                          |
                        DMR-X
                          |
                   Worker Runtime
                          |
                    Verification
                          |
                  Evidence Ledger
                          |
                    Convergence
                          |
                 Merge / Deploy
                          |
                     Observe
                          |
                    Maintenance
```

Attractor supplies a strong foundation for the right-hand workflow side. Ghost Factory's innovation is the system around it: software understanding, protected intent, capability routing, independent verification, evidence, adaptive recovery, convergence, continuous maintenance and factory-level learning.

## 20. Implementation priorities

1. Define `Workflow IR` and versioning.
2. Define typed node/edge/handler contracts.
3. Implement deterministic graph validation/linting.
4. Implement checkpoint/recovery semantics.
5. Implement event protocol and evidence references.
6. Implement capability-aware worker dispatch through DMR-X.
7. Implement parallel scheduling and bounded resource allocation.
8. Implement goal/acceptance gates.
9. Implement adaptive recovery and stagnation detection.
10. Connect graph nodes to Software World Model entities.
11. Add workflow compiler passes.
12. Build Ghost Factory conformance benchmark.
13. Add dynamic graph mutation with a mutation ledger.
14. Add long-running supervisor/reconciliation loops.
15. Add continuous maintenance workflows.

## 21. Bottom line

Attractor should become a **major internal ancestor of Ghost Factory's orchestration layer**, not the whole factory.

The key transformation is:

```text
Attractor:
    explicit workflow graph -> execute stages -> checkpoint -> route

Ghost Factory:
    understand software + protected intent
      -> compile adaptive workflow
      -> allocate workers/resources
      -> execute in isolation
      -> collect evidence
      -> independently verify
      -> repair/converge
      -> integrate/deploy
      -> observe/maintain
      -> learn and improve the next run
```

That is the difference between a graph-based agent orchestrator and the autonomous software-production system Ghost Factory is intended to become.
