# Capability Evolution Fabric

**Status:** Architecture baseline  
**Important boundary:** This is a protocol and subsystem contract, not a shared runtime dependency. ATHENA, The Agency and Ghost Factory remain independent systems. Each may implement its own compatible Evolution Engine, or use a separately deployed implementation later.

## Purpose

Provide a generalized, bounded mechanism for evolving **skills, workflows, agents and software** from real execution evidence.

The design combines:

- Karpathy AutoResearch's bounded hypothesis → experiment → measurement → keep/revert discipline.
- Microsoft's SkillOpt treatment of a skill document as trainable external state, using trajectory feedback, bounded edits, validation gates, rejected-edit memory and slow/meta updates.
- SkillOpt-Sleep's offline harvest → mine → replay → consolidate cycle.
- The emerging SkillOpt-Lite/HarnessOpt direction: the same optimization discipline can apply to agent harnesses and editable system components, not only Markdown skills.

The objective is not unrestricted self-modification. It is **measurable capability improvement with protected evaluators and governed promotion**.

## Independence rule

The three systems must not depend on one another to evolve.

~~~text
                 EVOLUTION PROTOCOL
          (portable contract / shared semantics)
                /          |          \
               /           |           \
          ATHENA      THE AGENCY    GHOST FACTORY
          own impl.    own impl.      own impl.
~~~

A future standalone Evolution service is allowed, but it must remain an optional provider. It is not a prerequisite and must never become a hidden control plane.

## Capability classes

### Skills

Natural-language or procedural artifacts that change how a frozen agent performs a task.

Examples: coding, research, browser/UI, debugging, database, security, domain procedures.

### Workflows

Executable plans/graphs describing ordering, routing, parallelism, retries, recovery, verification depth and escalation.

### Agents

Versioned agent packages whose bounded evolution surface may include skills, prompts/instructions within policy, tool selection, workflow bindings, retrieval/context strategy and non-privileged configuration.

Identity, ownership, authorization, policy, secrets and safety boundaries are not self-modifiable.

### Software

Ordinary source-code evolution remains a Ghost Factory responsibility, but uses the same experiment/evaluation/provenance contracts where useful.

## Canonical evolution loop

~~~text
observe
  ↓
collect trajectories / failures / outcomes
  ↓
form hypothesis
  ↓
generate bounded candidate mutation
  ↓
sandbox execution
  ↓
independent evaluation
  ↓
protected holdout / acceptance
  ↓
accept / reject
  ↓
record provenance + lineage
  ↓
shadow / canary / promotion
  ↓
observe again
~~~

For repeated runs, the engine should maintain an explicit experiment ledger and avoid silently discarding rejected evidence.

## AutoResearch principles generalized

1. **Protected evaluator:** the optimizer cannot modify the benchmark, evaluator, holdout data or acceptance policy.
2. **Fixed budget:** every run has explicit time, compute, token and/or monetary limits.
3. **Comparable experiments:** use stable benchmark versions and environment metadata.
4. **Reversibility:** every accepted candidate has a prior known-good version.
5. **Commit/variant lineage:** candidate states are attributable to an experiment.
6. **Objective discipline:** advancement requires measured improvement, not persuasive prose.
7. **Stagnation response:** repeated failure must change strategy or escalate.

## SkillOpt principles generalized

A skill has an optimization surface separate from the model weights.

~~~text
student/frozen agent → rollout → scoring
                              ↓
                       optimizer/reflection
                              ↓
                     bounded skill edit
                              ↓
                      validation split
                              ↓
                     best validated skill
~~~

The engine should support:

- edit-size limits analogous to learning rate;
- mini-batch and epoch semantics over replayable tasks;
- rejected-edit buffers;
- held-out validation;
- slow/meta skill updates;
- cross-model and cross-harness transfer tests;
- compact, human-auditable artifacts.

No deployment-time optimizer call is required.

## Workflow evolution

Workflows are optimized against protected scenario suites.

Search dimensions can include:

- node ordering;
- fan-out/fan-in;
- routing rules;
- retry strategy;
- model/worker requirements;
- context compilation;
- verification depth;
- tool choice;
- timeout and recovery policy.

The evaluator should score at least task success, correctness, safety, latency, cost and reliability where applicable.

## Agent evolution

Agent Factory systems can evolve bounded capability state.

Allowed surfaces are policy-defined and may include:

- skill set;
- non-privileged instructions;
- routing preferences;
- context/retrieval policy;
- workflow bindings;
- tool selection;
- specialist composition;
- resource preferences.

Protected surfaces include:

- identity;
- ownership;
- authorization;
- secret access;
- governance;
- security policy;
- protected evaluators;
- lifecycle authority.

Use shadow/canary comparison before replacing a production version.

## Multi-objective optimization

Use a vector rather than a single raw score:

~~~text
quality, safety, reliability, latency, cost, resource_use
~~~

Policies can define primary objectives, hard constraints, tie-breakers and Pareto exploration.

**Safety and governance are constraints, not tradeable rewards.**

## Sleep / offline evolution

A background cycle may harvest real sessions and turn recurring failures into replayable experiments:

~~~text
harvest → mine patterns → replay → propose bounded updates
→ held-out validation → stage candidate → future adoption
~~~

Dream/replay runs must be clearly marked as synthetic or offline evidence and must not be mixed with production evidence without provenance.

## Provenance

Every experiment records:

- experiment id;
- capability kind and id;
- base version and candidate version;
- hypothesis;
- proposer/optimizer;
- target model/runtime;
- benchmark and evaluator versions;
- holdout version;
- metrics and constraints;
- resource/cost consumption;
- decision;
- evidence references;
- parent experiment;
- artifact/Git lineage where applicable.

## Promotion

~~~text
candidate
 → local validation
 → independent validation
 → holdout
 → shadow
 → canary
 → governed promotion
 → production
~~~

Rollback must be deterministic and version-based.

## Safety invariants

- No optimizer modifies its evaluator.
- No optimizer approves its own privileged changes.
- No capability may broaden its own authority through the evolution loop.
- No change to security/governance boundaries is automatically promoted.
- A failed candidate remains attributable.
- All autonomous loops have budgets and termination conditions.
- Deterministic policy remains authoritative.
- Human escalation remains available.


## NOESIS / memory-system evolution

NOESIS is an independent memory OS, not a Ghost Factory dependency. The same portable experiment contract can be used to improve memory retrieval, Context Slices, Micro-Web assembly, consolidation, temporal reasoning, skill extraction, replay/dream scheduling and context compression.

A memory evolution engine should keep **research memory**: hypotheses, failed candidates, rejected edits, benchmark versions, outcomes and lineage. This prevents a memoryless keep/discard loop from repeatedly rediscovering the same dead ends.

Memory-learning systems must preserve provenance and must never turn secrets or authorization state into training material.

## Secrets boundary

Secrets are a protected mutation surface.

Evolution engines must not receive plaintext secrets and must not be allowed to mutate:

- secret ACLs;
- identity bindings;
- cryptographic trust roots;
- authorization semantics;
- audit requirements;
- secret lifecycle policy.

Secret-bearing trajectories must be redacted, tokenized or excluded before replay, evaluation or optimization. Secret use should preferably be brokered through capability-bound, short-lived access rather than exposing plaintext to workers.

**Safety, governance and secret boundaries are constraints, not tradeable rewards.**
