# Ghost Factory — Implementation Language Architecture

**Status: LOCKED — September 2026**

## Decision

Ghost Factory is a deliberate hybrid system with a **Rust-native factory core**, a **Python capability/research layer**, and a **TypeScript control/UI layer**.

> **Rust owns truth. Python extends intelligence. TypeScript exposes control.**

### Rust — the factory

Rust is the authoritative language for the factory kernel, Workflow IR/compiler/execution, scheduler, agent runtime, process/workspace execution, sandboxing, resource enforcement, verification, holdouts, convergence, evidence/lineage, durable state, authoritative events, and the canonical `ghost` CLI.

Rust owns authoritative factory state, lifecycle, orchestration, isolation, safety and execution semantics.

### Python — the AI/research workforce

Python is the first-class language for capabilities that materially benefit from the AI/ML/research ecosystem: model experimentation, embeddings, semantic repository analysis, evaluation, computer vision, document/multimodal analysis, scientific tooling and specialist AI verifiers.

Python workers do not own factory truth or orchestration. They integrate through stable capability/process/RPC contracts. Isolated processes are preferred for production workers for failure containment, independent environments and resource limits.

### TypeScript — the control plane and interface

TypeScript is the preferred language for the dashboard, workflow editor, run/replay viewer, graph and Software World Model visualization, evidence explorer, interactive observability, API clients and developer-facing SDKs.

TypeScript consumes Rust APIs/events. Presentation layers never own execution state.

## Boundary rule

```text
Rust        = factory / authoritative state / execution / safety
Python      = AI / research / specialist capabilities
TypeScript  = UI / control / visualization / clients
```

Workers are language-agnostic. Rust, Python, TypeScript, external coding agents and future runtimes participate through stable structured capability contracts. The system must not develop competing orchestration layers.

Prefer process/RPC/protocol boundaries for production workers; use native Rust/Python interop selectively where it has a clear benefit.

## Deployment goal

The core should eventually ship as a portable native `ghost` executable with minimal mandatory runtime dependencies. Python, Node/Bun and other runtimes remain optional capability dependencies.

## Evidence and rationale

This decision follows Ghost Factory's long-running deterministic orchestration, concurrency, sandboxing, subprocess, resource-control and durability requirements. It is also informed by the evolution of production coding-agent/software-factory systems, including Rust-native Fabro and the predominantly Rust OpenAI Codex implementation.

Python remains strategically important because of the AI/ML/research ecosystem; TypeScript remains strategically important because of the browser, visualization and developer-tool ecosystem.

## Rough implementation shape

Ghost Factory should be Rust-dominant, potentially around 65–80% of core/system code, with Python and TypeScript used where their ecosystems are genuinely superior. This is **not a quota**. Correct architectural boundaries take precedence over language counts.

## Locked status

**LOCKED:** Rust-native core + Python capability/research layer + TypeScript control/UI layer.

Future changes require an explicit architecture decision backed by evidence that these boundaries no longer serve Ghost Factory's mission.
