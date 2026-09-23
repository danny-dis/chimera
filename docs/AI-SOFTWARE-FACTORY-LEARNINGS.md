# AI Software Factory — Ghost Factory Learnings

Source studied: `coleam00/ai-software-factory`.

## Why this matters

This project demonstrates a practical version of a **lights-out software factory**: an issue enters, the system checks mission/scope, plans and builds, independently verifies the result, and can move toward merge/deployment without routine human diff reading. Its central lesson is that autonomy is easy to demonstrate; **trustworthy autonomy requires independent gates and evidence**.

## Adopted Ghost Factory capabilities

### 1. Mission boundaries
Every project operated by Ghost Factory should have a machine-readable mission plus an explicit out-of-scope list. A feature can be technically easy and still be rejected because it is product drift.

### 2. Real end-to-end user journeys
Acceptance must describe 2–5 meaningful journeys that a real user performs. A server being reachable or a page loading is not enough. Journeys should exercise real state transitions and non-empty user value.

### 3. True holdout verification
Hidden tests only work if the builder genuinely cannot access them. Ghost Factory's holdout engine therefore needs a separate verification trust boundary rather than merely storing `HOLDOUT.md` in a builder-readable checkout.

### 4. Verification calibration
Before an acceptance suite is trusted for unattended work:

1. verify a known-good baseline;
2. introduce a deliberate relevant defect;
3. prove the verifier fails for that defect;
4. verify build/run identity so the verifier cannot accidentally test the wrong artifact.

Calibration becomes evidence about the **verifier itself**, not just the product.

### 5. Outcome-based independent validation
The validator should receive the specification, mission and acceptance contract, but should not rely on the builder's implementation plan. It judges whether the delivered product works, not whether the builder followed its own story.

### 6. Bounded repair
A failed verification can launch a fresh-context repair worker, but repair is constrained by attempt limits, token/cost budgets, timeouts, stagnation detection and escalation. The factory must never weaken acceptance criteria just to reach "green".

### 7. Continuous regression discovery
The factory should periodically run important journeys against deployed software. Verified failures become normal work items and re-enter the same triage → build → independent verification → merge lifecycle.

### 8. One composable lifecycle
Ghost Factory should expose both individual stages and a composed lifecycle:

`spec/triage → plan/build → static validation → runtime verification → holdout → bounded repair → discovery → merge → deploy → observe`

A single lifecycle should preserve evidence between stages rather than creating a second orchestration system.

### 9. Deterministic scheduling
The scheduler should not ask an LLM what work exists. Work eligibility, priority, concurrency, retry and reconciliation should be derived from explicit state and policy. LLMs belong inside reasoning stages.

### 10. Factory bootstrap from a specification
Given a PRD, Ghost Factory should be able to bootstrap the project's factory perimeter: mission, rules, journeys, holdouts, harness, workflow graph, policies and observability. This extends the upstream's setup/bootstrap idea into Ghost Factory's general multi-project model.

## What Ghost Factory adds beyond the upstream

The upstream is deliberately focused on a repository-level software factory and uses shared Archon SDLC workflows. Ghost Factory is broader:

- multi-agent and multi-runtime worker substrate;
- multi-forge/provider adapters rather than GitHub-only assumptions;
- repository intelligence and compiled context;
- declarative factory graphs and richer scheduling;
- dmr-X model/tool routing for cost, latency and capability selection;
- stronger evidence/provenance and factory memory;
- convergence across functional, architecture, security, performance and UX targets;
- first-class fork/migrate/modernize/repair operations;
- ATHENA/Dark Factory profile support without making Ghost Factory ATHENA-specific;
- continuous maintenance and evolution across many repositories.

## Non-adoptions

Ghost Factory should **not** copy the upstream repository wholesale or become coupled to Archon. The useful ideas are translated into Ghost Factory contracts. Workflow engines, agent runtimes, model providers and Git forges remain replaceable.

## Resulting principle

> **A software factory is not trustworthy because it can build code without a human. It is trustworthy when an independent system can prove the resulting software satisfies protected intent, and the factory can continuously detect and repair regressions without weakening that intent.**
