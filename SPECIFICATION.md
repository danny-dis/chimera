# Ghost Factory — Deep Specification

**Version:** 2.0.0
**Date:** 2026-08-17
**Status:** Implementation-Ready

---

## Table of Contents

1. [Vision & Principles](#1-vision--principles)
2. [System Architecture](#2-system-architecture)
3. [Governance Layer](#3-governance-layer)
4. [Specification Layer](#4-specification-layer)
5. [Orchestration Layer](#5-orchestration-layer)
6. [Execution Layer](#6-execution-layer)
7. [Validation Layer](#7-validation-layer)
8. [Self-Improvement Loop](#8-self-improvement-loop)
9. [Knowledge Layer](#9-knowledge-layer)
10. [Operational Modes](#10-operational-modes)
11. [Technology Stack](#11-technology-stack)
12. [Implementation Plan](#12-implementation-plan)
13. [Anti-Patterns](#13-anti-patterns)
14. [Metrics & SLAs](#14-metrics--slas)
15. [Risks & Mitigations](#15-risks--mitigations)

---

## 1. Vision & Principles

### 1.1 Vision Statement

Ghost Factory is an **AI-powered software factory** — a system that takes a specification and produces production-quality software with minimal human intervention. It chains proven patterns from the most successful open-source AI coding projects into a single, coherent pipeline.

### 1.2 Core Principles

| Principle | Meaning | Source |
|-----------|---------|--------|
| **Specs are law** | If it's not in the spec, it doesn't exist | spec-kit, BMAD |
| **Agents execute, humans govern** | Agents write code; humans set boundaries | dark-factory-experiment |
| **Validation is external** | Agents never validate their own work | StrongDM, octopusgarden |
| **Isolation by default** | Every task runs in its own sandbox | Archon |
| **Context is fresh** | No agent inherits another agent's context | ralph |
| **Budgets are hard** | Costs are capped before execution starts | ouroboros |
| **Everything is reversible** | Every action can be rolled back | git worktree |
| **Proof is required** | No proof of work → no merge | Symphony |

### 1.3 Design Philosophy

**Don't invent. Compose.** Every pattern in this spec traces back to a working, shipped project. Ghost Factory is not novel — it's a composition of proven techniques.

**Narrow the surface area.** The original "universal polyglot builder" claim was vapor. Ghost Factory focuses on **one thing**: spec-driven, validated, agentic software delivery. Language-agnostic means "works for any language an LLM can code in" — not "has custom toolchains for C and firmware."

**Fail cheap.** Fresh context per iteration means a failed attempt costs ~$2 in tokens, not $50. Git worktree isolation means a failed build touches nothing. Holdout validation means a bad merge is caught before production.

---

## 2. System Architecture

### 2.1 Architectural Overview

```
                            ┌─────────────────────┐
                            │     HUMAN USER       │
                            │  (Governance Only)   │
                            └──────────┬──────────┘
                                       │
                    ┌──────────────────┼──────────────────┐
                    │                  │                  │
                    ▼                  ▼                  ▼
           ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
           │   APPROVE    │  │   MONITOR    │  │   GOVERN     │
           │   GATES      │  │   DASHBOARD  │  │   PERIMETER  │
           └──────────────┘  └──────────────┘  └──────────────┘
                    │                  │                  │
                    └──────────────────┼──────────────────┘
                                       │
                    ╔══════════════════╧══════════════════╗
                    ║        GOVERNANCE LAYER              ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Gates   │  │RBAC    │  │Perimeter║ ║
                    ║  │G0-G6   │  │Roles   │  │Enforce │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚══════════════════╤══════════════════╝
                                       │ (gate passed)
                    ╔══════════════════╧══════════════════╗
                    ║       SPECIFICATION LAYER            ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │PRD     │  │NLSpec  │  │Gherkin │ ║
                    ║  │Arch    │  │Tasks   │  │Scenarios│ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚══════════════════╤══════════════════╝
                                       │ (spec approved)
                    ╔══════════════════╧══════════════════╗
                    ║       ORCHESTRATION LAYER            ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Workflow│  │Task    │  │Agent   │ ║
                    ║  │Engine  │  │Queue   │  │Assign  │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚══════════════════╤══════════════════╝
                                       │ (tasks dispatched)
                    ╔══════════════════╧══════════════════╗
                    ║         EXECUTION LAYER              ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Claude  │  │Codex   │  │OpenCode│ ║
                    ║  │Code    │  │CLI     │  │        │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Git     │  │Ralph   │  │Specialist│ ║
                    ║  │Worktree│  │Loop    │  │Agents  │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚══════════════════╤══════════════════╝
                                       │ (code submitted)
                    ╔══════════════════╧══════════════════╗
                    ║         VALIDATION LAYER             ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Holdout │  │DTU     │  │Mutation│ ║
                    ║  │Judge   │  │Clones  │  │Test    │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ║  ┌────────┐  ┌────────┐            ║
                    ║  │Adversar│  │Quality │            ║
                    ║  │ial     │  │Gates   │            ║
                    ║  └────────┘  └────────┘            ║
                    ╚══════════════════╤══════════════════╝
                                       │ (validated)
                    ╔══════════════════╧══════════════════╗
                    ║      SELF-IMPROVEMENT LAYER          ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Pattern │  │Grading │  │Gene    │ ║
                    ║  │Extract │  │Engine  │  │Transfuse│ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚══════════════════╤══════════════════╝
                                       │
                    ╔══════════════════╧══════════════════╗
                    ║         KNOWLEDGE LAYER              ║
                    ║  ┌────────┐  ┌────────┐  ┌────────┐ ║
                    ║  │Code    │  │Proven- │  │Pyramid │ ║
                    ║  │Graph   │  │ance    │  │Summary │ ║
                    ║  └────────┘  └────────┘  └────────┘ ║
                    ╚═════════════════════════════════════╝
```

### 2.2 Layer Interfaces

Each layer exposes a well-defined interface to adjacent layers:

```
┌─────────────────────────────────────────────────────────────┐
│                     INTERFACE CONTRACTS                      │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Governance → Spec:                                         │
│    Input:  perimeter config, gate definitions, RBAC roles   │
│    Output: approved spec, gate status, audit log            │
│    Contract: GateApproval { gate_id, status, approver }     │
│                                                             │
│  Spec → Orchestration:                                      │
│    Input:  NLSpec tasks, dependency graph, scenarios        │
│    Output: task queue, agent assignments                   │
│    Contract: TaskGraph { tasks[], edges[], scenarios[] }    │
│                                                             │
│  Orchestration → Execution:                                 │
│    Input:  task assignment, context budget, timeout         │
│    Output: pull request, proof of work, logs               │
│    Contract: TaskAssignment { task_id, agent, budget }      │
│                                                             │
│  Execution → Validation:                                    │
│    Input:  PR, code diff, build artifacts                   │
│    Output: validation verdict, score, findings             │
│    Contract: ValidationRequest { pr_id, artifacts }         │
│                                                             │
│  Validation → Self-Improvement:                             │
│    Input:  validation results, failure modes, successes     │
│    Output: pattern updates, prompt refinements             │
│    Contract: GradingReport { score, patterns[], anti[] }   │
│                                                             │
│  Self-Improvement → Knowledge:                              │
│    Input:  extracted patterns, updated prompts              │
│    Output: knowledge graph updates, pattern library        │
│    Contract: PatternUpdate { pattern, confidence, source } │
│                                                             │
│  Knowledge → All Layers:                                    │
│    Input:  query (natural language or structured)           │
│    Output: context (code graph, summaries, provenance)     │
│    Contract: ContextResponse { nodes[], edges[], meta }    │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 2.3 Data Flow

```
  Human writes PRD
       │
       ▼
  ┌─────────┐    ┌─────────┐    ┌─────────┐
  │ Analyst │───→│ Architect│───→│  Spec   │
  │ Agent   │    │ Agent    │    │  Doc    │
  └─────────┘    └─────────┘    └─────────┘
       │              │              │
       └──────────────┼──────────────┘
                      │
                      ▼ (G0 Gate: Human approves spec)
               ┌─────────────┐
               │ Task Graph  │
               │ Generated   │
               └──────┬──────┘
                      │
          ┌───────────┼───────────┐
          │           │           │
          ▼           ▼           ▼
     ┌────────┐  ┌────────┐  ┌────────┐
     │Agent A │  │Agent B │  │Agent C │
     │Task 1  │  │Task 2  │  │Task 3  │
     │Worktree│  │Worktree│  │Worktree│
     └────┬───┘  └────┬───┘  └────┬───┘
          │           │           │
          ▼           ▼           ▼
     ┌────────┐  ┌────────┐  ┌────────┐
     │  PR 1  │  │  PR 2  │  │  PR 3  │

## 8.1 Ghost Research

Ghost Research is the standalone R&D sibling of Ghost Factory. It owns empirical discovery rather than software-production integration. It accepts research requests from Ghost Factory and other ecosystem projects, establishes a baseline, creates an isolated candidate, executes a bounded experiment, evaluates it with protected metrics/holdouts, reproduces promising results, and produces an evidence-backed ADOPT/REJECT/DEFER finding.

Canonical lifecycle:

DISCOVER -> TRIAGE -> HYPOTHESIS -> BASELINE -> ISOLATE -> EXPERIMENT
-> MEASURE -> REPRODUCE -> SECURITY/REGRESSION REVIEW
-> ADOPT / REJECT / DEFER -> PUBLISH -> MONITOR

The evaluator and protected acceptance boundary are immutable from the experimenter's perspective. Research cannot silently alter production, benchmark ground truth, governance, or the security perimeter. This extends the fixed-harness principle of Karpathy's autoresearch from a single ML training loop to general engineering R&D.

Ghost Research may research its own research process, but self-improvements must pass a protected meta-benchmark before promotion.

Integration contract: Ghost Factory may implement validated findings; DMR-X supplies model/capability routing where useful; domain projects own domain objectives and final adoption. Ghost Research remains independently deployable.
