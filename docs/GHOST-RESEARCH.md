# Ghost Research — Autonomous R&D Laboratory

**Status:** Canonical architecture decision
**Role:** Standalone sibling service / subsystem of the Ghost ecosystem
**Primary consumer:** Ghost Factory
**Other consumers:** ATHENA, DMRX, NOESIS, AETHER, The Agency, GLUE, MOTE, CHIMERA and future systems

## 1. Purpose

Ghost Research is the ecosystem's empirical R&D system.

Its job is to continuously discover, investigate, prototype, benchmark, compare and either adopt, reject or defer new technologies and techniques.

> **Ghost Research discovers what works. Ghost Factory builds it.**

It should answer questions with evidence rather than preference: whether a framework is better, which model is best for a workload, whether a memory strategy improves retrieval, whether a routing policy improves quality/cost, whether a security defense improves robustness, or whether a workflow improves software-delivery success.

## 2. Why it is standalone

Ghost Research is developed alongside Ghost Factory, but its lifecycle and contracts are independent.

    GHOST RESEARCH
          |
    +-----+------+ 
    |            |
    v            v
Ghost Factory  Ecosystem projects
    |            |
    +-----+------+
          |
    research requests

Ghost Factory is the first and deepest integration target because it supplies rich engineering workloads and can implement successful findings. Research results must not become coupled to Ghost Factory's runtime.

Each consuming project can submit research requests, provide private benchmark suites, run experiments in its own security boundary, consume published findings, and choose whether to adopt them.

## 3. Research loop

Ghost Research generalizes the core idea demonstrated by Karpathy's autoresearch: give an agent a modifiable experimental surface, a fixed/controlled evaluation procedure and a measurable objective; run an experiment; keep or discard the change; repeat.

The ecosystem loop is:

DISCOVER
-> understand candidate
-> classify relevance
-> gather evidence
-> formulate hypothesis
-> design experiment
-> establish baseline
-> create isolated candidate
-> execute controlled trial
-> collect evidence
-> evaluate against baseline
-> reproduce promising result
-> security / regression / cost checks
-> ADOPT / REJECT / DEFER
-> publish finding
-> monitor post-adoption
-> generate next question

The loop is never allowed to redefine the evaluator merely to win a score.

## 4. Research request contract

A request should contain:

- requester and domain;
- research question;
- objective and metric;
- baseline version;
- benchmark version;
- constraints and budgets;
- candidate search space;
- hard acceptance thresholds;
- regression metrics.

The requester owns the domain objective. Ghost Research owns the experimental process and evidence.

## 5. Experiment model

Every experiment receives immutable provenance:

- research request ID;
- hypothesis;
- baseline version;
- candidate commit/artifact;
- environment;
- model/runtime versions;
- dataset/benchmark version;
- random seeds where applicable;
- dependency lock;
- configuration;
- resource budget;
- network policy;
- metric definitions;
- raw observations;
- evaluator version;
- result;
- decision;
- reproduction status.

An experiment must be reproducible enough for another worker to understand why the decision was made.

## 6. Baselines and holdouts

Every optimization requires a known baseline.

Ghost Research maintains:

1. Development benchmark — visible while exploring.
2. Protected holdout — hidden from the optimizer when gaming is plausible.
3. Regression suite — known behaviours that must not degrade.
4. Stress/adversarial suite — failure and abuse cases.
5. Cost/latency budget — prevents quality gains that make a system unusable.

A candidate cannot be promoted solely because one headline metric improved.

## 7. Multi-objective evaluation

Research decisions use a scorecard rather than a single number:

- task quality;
- correctness;
- reliability;
- security;
- latency;
- cost;
- resource consumption;
- maintainability;
- complexity;
- dependency footprint;
- privacy;
- reproducibility.

Support hard constraints plus weighted objectives.

Example:

Candidate A: quality +8%, cost -4%, latency +2%, reliability +1%, security unchanged -> ADOPT.

Candidate B: quality +12%, cost +80% -> REJECT because it violates the cost budget.

## 8. Candidate isolation

Experiments execute in disposable environments using, where applicable:

- isolated git worktree/branch;
- container or VM sandbox;
- resource limits;
- restricted credentials;
- default-deny network;
- allowlisted package registries;
- immutable benchmark inputs;
- ephemeral secrets;
- artifact capture;
- automatic cleanup.

Research must not mutate production directly.

## 9. Experiment strategies

Support progressively more sophisticated search:

- Baseline: one candidate at a time.
- Parameter search: bounded configuration spaces.
- Ablation: remove one component to determine causal value.
- Comparative benchmark: compare frameworks/models/architectures under the same workload.
- Hypothesis-driven research: predict an outcome, test it, record whether the prediction was supported.
- Population search: run multiple independent candidates and retain the strongest verified result.
- Research programs: long-running sequences where each experiment informs the next.
- Multi-agent research: optional scout, hypothesis generator, experiment designer, implementer, evaluator, critic, reproducer, security reviewer and synthesizer roles.

Deterministic orchestration remains authoritative.

## 10. Discovery system

Ghost Research continuously watches approved sources for:

- GitHub repositories and releases;
- papers and preprints;
- benchmark updates;
- model releases;
- agent frameworks;
- orchestration systems;
- databases and infrastructure;
- security research;
- specialist multimodal models;
- relevant standards and protocols.

Discovery produces candidates, not automatic adoption. Each candidate receives a relevance assessment before expensive experimentation.

## 11. Research knowledge

The research registry stores:

Candidate, Hypothesis, Experiment, Observation, Benchmark, Result, Finding, Decision, Artifact, Evidence and Lineage.

Findings have lifecycle states:

DISCOVERED -> TRIAGED -> EXPERIMENTING -> REPRODUCED -> VALIDATED -> RECOMMENDED -> ADOPTED -> MONITORED -> SUPERSEDED

Rejected results remain searchable with their evidence and rejection reason.

## 12. Promotion model

Ghost Research never silently changes a consuming production system.

experiment
-> validated finding
-> recommendation
-> implementation proposal
-> consumer integration
-> consumer verification
-> controlled rollout
-> post-adoption monitoring

Ghost Factory can implement a successful finding, but the consuming project retains final adoption authority according to its governance model.

## 13. Ghost Factory integration

Expose API/MCP operations such as:

- research.submit
- research.status
- research.cancel
- research.experiment.get
- research.experiment.list
- research.benchmark.register
- research.benchmark.run
- research.finding.get
- research.finding.search
- research.recommendation.create
- research.recommendation.accept
- research.recommendation.reject
- research.artifact.get

Ghost Factory can request research when it encounters uncertainty:

Factory problem
-> research request
-> Ghost Research
-> experiments
-> evidence
-> recommended approach
-> Factory implementation
-> Factory verification

Ghost Research can also research Ghost Factory itself: orchestration, worker selection, context compilation, task decomposition, verification, repair loops, cost, latency, sandboxing, model routing, skill acquisition and workflow structure.

## 14. Ecosystem integrations

### DMRX
Continuously benchmark model/provider routing by task, modality, price, quota, latency, reliability and quality.

### NOESIS
Experiment with retrieval, consolidation, Context Slice generation, memory tiering, graph construction, skill extraction and deterministic-vs-LLM memory operations.

### ATHENA
Evaluate delegation, lattice policies, quorum, routing, deterministic decision paths, agent activation and resource allocation.

### AETHER / The Agency
Run defensive and adversarial experiments against prompt injection, tool abuse, agent deception, privilege escalation, memory/context poisoning and protocol attacks in controlled environments.

### GLUE
Benchmark MCP/A2A/HTTP interoperability, delegation patterns, failure recovery and federation strategies.

### MOTE / CHIMERA
Benchmark runtime size, startup time, throughput, coding success, tool reliability and agent architecture choices.

## 15. Self-improvement

Ghost Research may research its own research process, but the evaluator and governance boundary must be protected.

It can experiment with hypothesis generation, search strategies, experiment scheduling, model selection, researcher prompts, candidate prioritization, statistical tests, benchmark selection and experiment budgets.

A proposed improvement must outperform the existing research process on a protected meta-benchmark before promotion.

Ghost Research vN
-> research-process hypothesis
-> isolated Ghost Research vN+1
-> meta-benchmark
-> better: adopt
-> worse: discard

## 16. Scientific integrity

Explicitly defend against:

- evaluator modification;
- benchmark leakage;
- cherry-picking;
- repeated testing until a lucky result appears;
- p-hacking/statistical misuse;
- hidden dependency changes;
- contaminated holdouts;
- resource unfairness;
- claiming correlation as causation;
- unreproducible results.

Every important finding distinguishes observed result, interpretation, confidence and known limitations.

## 17. Safety

Autonomous research can create dangerous capabilities. Therefore:

- no unrestricted production credentials;
- no automatic deployment of research artifacts;
- no unbounded network access;
- no uncontrolled self-replication;
- no evaluator bypass;
- no silent policy changes;
- no promotion around security gates;
- destructive or high-impact experiments require explicit authorization.

Research workers should be disposable even when the research program is persistent.

## 18. Technology direction

Ghost Research should be language-agnostic at the experiment layer.

Recommended architecture:

- Rust: durable research kernel, experiment state machine, sandbox orchestration, provenance and high-concurrency execution;
- Python: scientific/ML experiment adapters, benchmark implementations and data science;
- TypeScript: API/MCP/control-plane and dashboard integrations where appropriate.

## 19. Success metrics

Measure:

- validated improvements per 100 experiments;
- reproducibility rate;
- time-to-useful-finding;
- cost per validated finding;
- regression rate after adoption;
- false-positive recommendation rate;
- experiment throughput;
- benchmark coverage;
- novelty/diversity of explored candidates;
- post-adoption survival;
- safety incidents;
- percentage of ecosystem projects receiving useful improvements.

## 20. Canonical decision

Ghost Research is **standalone but tightly integrated**.

It is developed alongside Ghost Factory, initially uses Ghost Factory heavily for implementation, and exposes reusable research capabilities to the wider ecosystem. It must not become a hidden submodule whose lifecycle is coupled to the factory runtime.

**Ghost Research = empirical discovery and evidence.**

**Ghost Factory = autonomous software production and integration.**

**DMR-X = model/capability routing and runtime infrastructure.**

**Projects = domain owners and final adopters.**
