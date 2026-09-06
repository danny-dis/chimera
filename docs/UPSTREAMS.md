# Ghost Factory Upstream & Research Map

This document is the canonical map of external projects that Ghost Factory studies, integrates, adapts, or evaluates against.

## Architecture rule

Ghost Factory is the universal software-engineering engine. Dark Factory is an ATHENA-specific profile built on Ghost Factory; it is not a separate competing factory or independent engine.

External projects are **not** blindly merged into one codebase. Each is classified as a foundation, adapter/component source, research reference, or benchmark.

## Tier 1 — Foundations

| Project | Action | Ghost Factory role |
|---|---|---|
| OpenHands/software-agent-sdk | Fork/adapt | Agent runtime: agents, tools, workspaces, sessions, server/API |
| strongdm/attractor | Fork/port | Declarative factory graph, execution, routing, retries, checkpoints, convergence |
| coleam00/Archon | Fork/adapt | Control plane, workflow UX, CLI/web/adapters, isolated runs/worktrees |
| github/spec-kit | Fork/adapt | Specification-driven development lifecycle and artifacts |

## Tier 2 — Capability sources

| Project | Action | Ghost Factory role |
|---|---|---|
| sengac/fspec | Clone/port ideas | Specification traceability, living documentation, test linkage |
| Q00/ouroboros | Clone/port ideas | Ambiguity reduction, interview/specification, evolutionary workflow |
| DUBSOpenHub/dark-factory | Clone/port ideas | Multi-agent factory patterns, disposable workspaces, adversarial/hidden verification |
| SWE-agent/mini-swe-agent | Fork/adapter | Lightweight coding worker for simple/medium tasks |
| Aider-AI/aider | Clone/study | Repository mapping, code-aware editing and Git workflows |

## Tier 3 — Evaluation and training infrastructure

| Project | Action | Ghost Factory role |
|---|---|---|
| SWE-bench/SWE-bench | Clone | Standard software-engineering evaluation suite |
| microsoft/SWE-bench-Live | Clone | Fresh/continually updated real-world evaluation |
| SWE-Gym/SWE-Gym | Clone | Executable training/evaluation environments and trajectories |
| ServiceNow/BrowserGym | Clone | Browser, web-app and UI-agent evaluation |

## Planned Ghost Factory subsystems

```text
ghost-factory/
├── factory-kernel/
├── agent-runtime/
├── repository-intelligence/
├── specification-engine/
├── factory-graph/
├── verification-engine/
├── convergence-engine/
├── memory/
├── optimization/
├── control-plane/
├── adapters/
├── profiles/
│   ├── general/
│   └── dark-factory/
└── research/
    ├── swe-bench/
    ├── swe-bench-live/
    ├── swe-gym/
    └── browsergym/
```

## Core design principles

1. Agents are workers; Ghost Factory is the production system around them.
2. Deterministic execution is preferred wherever deterministic mechanisms are sufficient.
3. LLM agents are invoked where reasoning adds value.
4. Repository context is compiled from code structure, dependencies, history, tests, documentation and runtime evidence rather than dumped wholesale into prompts.
5. Every substantial change should produce verification evidence.
6. Completion means convergence against functional, architectural, security, performance, UX, maintainability and specification-fidelity requirements.
7. Forking, migration, modernization, repair, improvement and continuous maintenance are first-class operations.
8. Factory memory records outcomes so future routing, planning and verification improve.
9. Dark Factory reuses Ghost Factory capabilities and adds ATHENA/Sovereign Mind policies, memory, governance and integration conventions.
10. External upstream projects remain attributable and replaceable; Ghost Factory should preserve clean boundaries around borrowed components.

## Current status

The repository is currently a scaffold. The upstream map is now established and implementation should proceed by subsystem rather than attempting to merge all upstream projects at once.
