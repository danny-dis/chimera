# Ghost Factory ↔ ATHENA Integration Contract

## Purpose

ATHENA is the sovereign intelligent control/orchestration layer. Ghost Factory is the software-production system that ATHENA can commission. The two systems should remain separable while integrating deeply.

## Responsibility split

### ATHENA owns

- sovereign system-level objectives
- cross-domain context and priorities
- global governance and policy
- user intent and long-term goals
- ecosystem-level memory through Sovereign Mind/SMS
- agent/domain coordination
- authorization to commission factory work
- escalation and human governance

### Ghost Factory owns

- software repository understanding
- software specifications and acceptance criteria
- implementation planning
- worker assignment
- isolated code execution
- builds and tests
- verification evidence
- integration and release preparation
- continuous software maintenance
- factory-level learning about software-production strategies

## Commissioning flow

```text
ATHENA objective
      |
      v
Factory request
      |
      v
Ghost Factory intake
      |
      v
Discover / Understand
      |
      v
Specification + plan
      |
      v
Worker execution
      |
      v
Verification + convergence
      |
      v
Evidence / release
      |
      v
ATHENA receives result + state + risks
```

## Integration surfaces

Ghost Factory should expose:

- REST/API
- MCP
- CLI
- streaming events
- machine-readable job/status/evidence contracts

These surfaces should allow ATHENA, Dark Factory, Hermes Agent, Codex-like workers, CI systems and humans to submit work, inspect progress, approve gates and consume evidence.

## Sovereign Mind / SMS relationship

Ghost Factory should be able to consume and publish durable project/factory knowledge through the ecosystem memory layer without making the factory kernel dependent on a specific memory implementation.

Memory should include, as policy permits:

- repository summaries
- architecture decisions
- successful and failed strategies
- task/run history
- verification failures
- recurring defects
- model/worker performance
- cost and latency observations
- maintenance history

## Dark Factory

Dark Factory should be implemented as an ATHENA profile over Ghost Factory. It may configure:

- ATHENA-specific agents
- Sovereign Mind memory adapters
- ATHENA governance rules
- security/isolation policies
- model routing policies
- deployment conventions
- communication protocols
- observability requirements

It should reuse the same factory kernel and lifecycle rather than maintaining a forked architecture.

## Recursive construction

A key long-term requirement is self-hosting construction: Ghost Factory should be capable of building and improving Ghost Factory itself, ATHENA, ARGUS and other software projects using the same factory mechanisms. This must be governed by explicit verification and rollback gates.
