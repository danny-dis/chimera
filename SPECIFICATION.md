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
     └────┬───┘  └────┬───┘  └────┬───┘
          │           │           │
          └───────────┼───────────┘
                      │
                      ▼
              ┌───────────────┐
              │  Validation   │
              │  Pipeline     │
              │ (Holdout+DTU) │
              └───────┬───────┘
                      │
              ┌───────┴───────┐
              │               │
              ▼               ▼
        ┌──────────┐   ┌──────────┐
        │  MERGE   │   │  REJECT  │
        │  (G6)    │   │  (retry) │
        └──────────┘   └──────────┘
```

---

## 3. Governance Layer

### 3.1 Perimeter System

The perimeter defines what agents **cannot touch**. This is the single most important safety mechanism.

```yaml
# perimeter.yaml — defines immutable boundaries
perimeter:
  description: >
    Files and directories that agents cannot modify.
    Breaking the perimeter escalates to human immediately.
  
  rules:
    - pattern: "auth/**"
      reason: "Authentication logic — security critical"
      severity: critical
      
    - pattern: "security/**"
      reason: "Security middleware — audit sensitive"
      severity: critical
      
    - pattern: "deploy/**"
      reason: "Deployment configs — production safety"
      severity: critical
      
    - pattern: ".github/**"
      reason: "CI/CD workflows — supply chain"
      severity: critical
      
    - pattern: "LICENSE"
      reason: "Legal — must not change"
      severity: critical
      
    - pattern: "governance.yaml"
      reason: "Self-referential — must not change"
      severity: critical
      
    - pattern: "*.env*"
      reason: "Secrets — agents must never see"
      severity: critical
      
    - pattern: "infrastructure/**"
      reason: "Terraform/Pulumi — cost sensitive"
      severity: high
      
    - pattern: "migrations/**"
      reason: "Database migrations — data loss risk"
      severity: high

  enforcement:
    mode: "strict"  # strict | warn | disabled
    action_on_violation: "block_and_escalate"
    audit: true
```

### 3.2 Governance Gates

Each gate is a checkpoint that must be explicitly passed. Gates are stateful and auditable.

```yaml
# gates.yaml — defines the governance pipeline
gates:
  G0:
    name: "Project Kickoff"
    description: "Human approves the specification before any execution"
    type: human_approval
    required_role: architect
    artifacts: [PRD.md, architecture.md, tasks.md, scenarios/]
    auto_pass: false
    timeout: null  # no timeout — waits for human
    
  G1:
    name: "Architecture Approval"
    description: "Human approves system design before implementation"
    type: human_approval
    required_role: architect
    artifacts: [architecture.md, tasks.md, dependency-graph.json]
    auto_pass: false
    timeout: null
    
  G2:
    name: "Implementation"
    description: "Agents execute tasks — automated, human can monitor"
    type: automated
    conditions:
      - all_tasks_assigned: true
      - all_agents_ready: true
      - budget_available: true
    auto_pass: true
    timeout: 3600  # 1 hour per task
    
  G3:
    name: "Code Review"
    description: "Agent cross-review + human spot-check"
    type: hybrid
    required_action: spot_check
    conditions:
      - pr_submitted: true
      - self_review_passed: true
    auto_pass: false  # requires human spot-check
    timeout: 1800  # 30 min for spot-check
    
  G4:
    name: "Validation"
    description: "Holdout + DTU + mutation testing"
    type: automated
    conditions:
      - holdout_pass_rate: ">= 0.80"
      - mutation_score: ">= 0.95"
      - security_scan: "0 critical"
      - performance_gate: "p95 < threshold"
    auto_pass: true  # if all conditions met
    timeout: 1800
    
  G5:
    name: "Security Audit"
    description: "Automated security scan + human audit"
    type: hybrid
    required_role: security
    conditions:
      - owasp_scan: "pass"
      - stride_analysis: "0 critical"
      - dependency_audit: "0 critical"
    auto_pass: false
    timeout: 3600
    
  G6:
    name: "Deployment"
    description: "Human approves release to production"
    type: human_approval
    required_role: release
    artifacts: [changelog.md, release-notes.md, rollback-plan.md]
    auto_pass: false
    timeout: null
```

### 3.3 RBAC Roles

```yaml
# rbac.yaml — role-based access control
roles:
  architect:
    description: "Defines system design and approves specs"
    permissions:
      - spec:read_write
      - architecture:read_write
      - gates:G0:approve
      - gates:G1:approve
      - tasks:read
    forbidden:
      - perimeter:write
      - governance:read_write
    
  engineer:
    description: "Executes tasks, writes code"
    permissions:
      - spec:read
      - tasks:read_write
      - pr:create
      - worktree:create
    forbidden:
      - perimeter:write
      - gates:approve
      - governance:read_write
    
  qa:
    description: "Runs validation, approves testing gate"
    permissions:
      - scenarios:read_write
      - validation:execute
      - gates:G4:approve
      - holdout:manage  # can add scenarios, never see existing
    forbidden:
      - holdout:read  # QA manages but cannot read existing scenarios
      - perimeter:write
    
  security:
    description: "Runs audits, approves security gate"
    permissions:
      - security:scan
      - security:audit
      - gates:G5:approve
      - perimeter:read
    forbidden:
      - perimeter:write
      - holdout:read_write
    
  release:
    description: "Deploys to production"
    permissions:
      - deploy:execute
      - gates:G6:approve
      - changelog:read_write
    forbidden:
      - perimeter:write
      - deploy:execute_without_G6
    
  observer:
    description: "Read-only access to monitor progress"
    permissions:
      - spec:read
      - tasks:read
      - validation:read
      - logs:read
    forbidden:
      - everything_else
```

### 3.4 Gate State Machine

```
                    ┌─────────┐
                    │ PENDING │
                    └────┬────┘
                         │
                    (submit for approval)
                         │
                         ▼
                    ┌─────────┐
            ┌───────│ IN_REVIEW│───────┐
            │       └─────────┘       │
            │                         │
     (approve)                (reject)
            │                         │
            ▼                         ▼
      ┌─────────┐             ┌─────────┐
      │ APPROVED│             │ REJECTED│
      └────┬────┘             └────┬────┘
           │                       │
           │                  (revise)
           │                       │
           │                       ▼
           │                 ┌─────────┐
           │                 │ REVISED │
           │                 └────┬────┘
           │                      │
           └──────────────────────┘
                    (re-submit)
                         │
                         ▼
                    ┌─────────┐
                    │ MERGED  │
                    └─────────┘
```

---

## 4. Specification Layer

### 4.1 NLSpec Format

The NLSpec (Natural Language Specification) format is the primary input to the factory. It's designed to be:

1. **Human-readable** — a human can write it without training
2. **Machine-executable** — an agent can implement it without clarification
3. **Unambiguous** — acceptance criteria are testable
4. **Scoped** — constraints prevent scope creep

```markdown
# NLSpec: User Authentication System

**Version:** 1.0.0
**Created:** 2026-08-17
**Author:** Dismas
**Status:** draft

## 1. Goal

Implement JWT-based authentication with refresh token rotation,
supporting email/password login and OAuth2 (Google, GitHub).

## 2. Context

- Existing User model in `src/models/user.ts`
- Existing database: PostgreSQL 15
- Existing API framework: Express 4.x
- Auth is NOT in perimeter (safe for agents to modify)

## 3. Acceptance Criteria

### 3.1 Registration
- [ ] User can register with email + password
- [ ] Password is hashed with bcrypt (cost factor 12)
- [ ] Email verification required before login
- [ ] Duplicate email returns 409 Conflict
- [ ] Password strength enforced (min 8 chars, 1 uppercase, 1 number)

### 3.2 Login
- [ ] User can login with email + password
- [ ] Returns JWT access token (15 min expiry)
- [ ] Returns refresh token (7 day expiry)
- [ ] Invalid credentials return 401 Unauthorized
- [ ] Rate limited: 5 attempts per 15 minutes per IP

### 3.3 Token Refresh
- [ ] Refresh token can be exchanged for new access token
- [ ] Refresh token rotation: new refresh token issued, old one invalidated
- [ ] Reused refresh token triggers security alert + token family revocation

### 3.4 Protected Routes
- [ ] Middleware validates JWT on protected routes
- [ ] Expired token returns 401 with "token_expired" error
- [ ] Invalid token returns 401 with "invalid_token" error
- [ ] Missing token returns 401 with "missing_token" error

### 3.5 OAuth2
- [ ] Google OAuth2 login flow
- [ ] GitHub OAuth2 login flow
- [ ] New OAuth users auto-created in User table
- [ ] OAuth users linked to existing accounts by email

## 4. Constraints

- **Performance:** p95 login latency < 200ms
- **Security:** All tokens stored as httpOnly cookies
- **Compatibility:** Must not break existing `/api/v1/*` routes
- **Testing:** All endpoints must have integration tests
- **Documentation:** OpenAPI spec must be updated

## 5. Dependencies

- Depends on: `src/models/user.ts` (existing, read-only)
- Depends on: `src/db/postgres.ts` (existing, read-only)
- Creates: `src/auth/` (new directory)
- Creates: `src/middleware/auth.ts` (new file)

## 6. Scenarios

See: `scenarios/auth.feature`

## 7. Out of Scope

- Password reset (separate spec)
- Multi-factor authentication (separate spec)
- Admin panel (separate spec)
- Session management UI (separate spec)
```

### 4.2 Gherkin Scenarios

```gherkin
# scenarios/auth.feature

Feature: User Authentication

  Background:
    Given the database is migrated
    And the auth service is running
    And no users exist in the database

  Scenario: Successful registration
    When I POST /api/v1/auth/register with:
      """
      {
        "email": "user@example.com",
        "password": "SecurePass123"
      }
      """
    Then the response status should be 201
    And the response should contain a user object
    And the password should not be in the response
    And a verification email should be sent
    And the user should not be able to login yet

  Scenario: Registration with weak password
    When I POST /api/v1/auth/register with:
      """
      {
        "email": "user@example.com",
        "password": "weak"
      }
      """
    Then the response status should be 400
    And the response should contain error "password_too_weak"

  Scenario: Registration with duplicate email
    Given a user exists with email "user@example.com"
    When I POST /api/v1/auth/register with:
      """
      {
        "email": "user@example.com",
        "password": "SecurePass123"
      }
      """
    Then the response status should be 409
    And the response should contain error "email_already_exists"

  Scenario: Successful login
    Given a verified user exists with email "user@example.com" and password "SecurePass123"
    When I POST /api/v1/auth/login with:
      """
      {
        "email": "user@example.com",
        "password": "SecurePass123"
      }
      """
    Then the response status should be 200
    And the response should contain an access token
    And the response should contain a refresh token
    And the access token should be valid for 15 minutes
    And the refresh token should be valid for 7 days

  Scenario: Login with invalid credentials
    Given a verified user exists with email "user@example.com" and password "SecurePass123"
    When I POST /api/v1/auth/login with:
      """
      {
        "email": "user@example.com",
        "password": "WrongPassword"
      }
      """
    Then the response status should be 401
    And the response should contain error "invalid_credentials"

  Scenario: Rate limiting on login
    Given a verified user exists with email "user@example.com" and password "SecurePass123"
    When I make 6 login requests within 15 minutes
    Then the 6th request should return 429
    And the response should contain error "rate_limited"

  Scenario: Token refresh
    Given I have a valid refresh token
    When I POST /api/v1/auth/refresh with the refresh token
    Then the response status should be 200
    And the response should contain a new access token
    And the response should contain a new refresh token
    And the old refresh token should be invalid

  Scenario: Refresh token reuse detection
    Given I have used a refresh token
    When I POST /api/v1/auth/refresh with the same refresh token
    Then the response status should be 401
    And all tokens in the family should be revoked
    And a security alert should be logged

  Scenario: Access protected route with valid token
    Given I have a valid access token
    When I GET /api/v1/protected with the access token
    Then the response status should be 200

  Scenario: Access protected route with expired token
    Given I have an expired access token
    When I GET /api/v1/protected with the access token
    Then the response status should be 401
    And the response should contain error "token_expired"

  Scenario: Access protected route without token
    When I GET /api/v1/protected without a token
    Then the response status should be 401
    And the response should contain error "missing_token"

  Scenario: Google OAuth2 login
    Given the Google OAuth2 flow is mocked
    When I GET /api/v1/auth/google
    Then I should be redirected to Google
    And after callback, a user should be created or linked
    And I should receive access and refresh tokens

  Scenario: GitHub OAuth2 login
    Given the GitHub OAuth2 flow is mocked
    When I GET /api/v1/auth/github
    Then I should be redirected to GitHub
    And after callback, a user should be created or linked
    And I should receive access and refresh tokens
```

### 4.3 Multi-Agent Debate Pattern

Before a spec is approved, agents debate it. This catches ambiguities early.

```yaml
debate:
  participants:
    - role: analyst
      agent: claude_code
      prompt: |
        You are a senior business analyst. Review this PRD.
        Identify: missing requirements, contradictions, scope creep,
        unclear acceptance criteria. Be critical but constructive.
    
    - role: architect
      agent: claude_code
      prompt: |
        You are a principal architect. Review this spec for:
        technical feasibility, performance risks, security concerns,
        integration complexity. Propose alternative designs where appropriate.
    
    - role: challenger
      agent: gemini  # different model family for diversity
      prompt: |
        You are a red team challenger. Your job is to find every
        weakness in this spec. What could go wrong? What's ambiguous?
        What edge cases are missing? Be aggressive.
    
    - role: implementer
      agent: claude_code
      prompt: |
        You are the engineer who will implement this. Ask every
        clarifying question you need. If something is ambiguous, flag it.
        Estimate complexity of each acceptance criterion.
  
  process:
    1. All agents review the spec independently
    2. Each agent produces a critique document
    3. Critiques are merged and deduplicated
    4. Spec author (human) addresses each point
    5. Revised spec goes through another round if needed
    6. Final spec gets G0 approval
  
  termination:
    max_rounds: 3
    consensus_threshold: 0.8  # 80% of concerns addressed
```

### 4.4 Task Decomposition

```yaml
decomposition:
  input: approved_spec
  output: task_graph
  
  strategy: dependency-graph
  
  rules:
    - Each task maps to one or more acceptance criteria
    - Each task has a single responsibility
    - Tasks are scoped to < 200 lines of code change
    - Dependencies are explicit and acyclic
    - Independent tasks can run in parallel
  
  example:
    spec: "User Authentication System"
    tasks:
      - id: T1
        name: "User model extensions"
        description: "Add email_verified, password_hash fields to User"
        acceptance_criteria: ["3.1"]
        dependencies: []
        estimated_lines: 50
        assignee: backend_agent
      
      - id: T2
        name: "Registration endpoint"
        description: "POST /api/v1/auth/register"
        acceptance_criteria: ["3.1"]
        dependencies: [T1]
        estimated_lines: 150
        assignee: backend_agent
      
      - id: T3
        name: "Login endpoint"
        description: "POST /api/v1/auth/login"
        acceptance_criteria: ["3.2"]
        dependencies: [T1]
        estimated_lines: 120
        assignee: backend_agent
      
      - id: T4
        name: "JWT middleware"
        description: "Auth middleware for protected routes"
        acceptance_criteria: ["3.4"]
        dependencies: [T1]
        estimated_lines: 80
        assignee: backend_agent
      
      - id: T5
        name: "Token refresh endpoint"
        description: "POST /api/v1/auth/refresh with rotation"
        acceptance_criteria: ["3.3"]
        dependencies: [T3]
        estimated_lines: 100
        assignee: backend_agent
      
      - id: T6
        name: "OAuth2 Google"
        description: "Google OAuth2 integration"
        acceptance_criteria: ["3.5"]
        dependencies: [T2, T3]
        estimated_lines: 200
        assignee: backend_agent
      
      - id: T7
        name: "OAuth2 GitHub"
        description: "GitHub OAuth2 integration"
        acceptance_criteria: ["3.5"]
        dependencies: [T2, T3]
        estimated_lines: 200
        assignee: backend_agent
      
      - id: T8
        name: "Rate limiting"
        description: "Rate limit auth endpoints"
        acceptance_criteria: ["3.2"]
        dependencies: [T2, T3]
        estimated_lines: 60
        assignee: backend_agent
    
    parallel_groups:
      - [T2, T3, T4]  # can run in parallel after T1
      - [T6, T7]      # can run in parallel after T2, T3
```

---

## 5. Orchestration Layer

### 5.1 Workflow Engine

The workflow engine is the brain of Ghost Factory. It defines, executes, and monitors the build pipeline.

```yaml
# workflows/build.yaml
name: "Ghost Factory Build Pipeline"
version: "1.0.0"

triggers:
  - type: gate_passed
    gate: G0
  - type: manual
    params: [spec_path]

variables:
  max_parallel: 5
  task_timeout: 3600
  budget_per_task: 50  # dollars
  context_limit: 200000  # tokens

steps:
  - id: load_spec
    name: "Load and validate specification"
    action: ghost.actions.load_spec
    input:
      spec_path: "{{ spec_path }}"
    output: spec
    on_error: abort

  - id: decompose
    name: "Decompose into task graph"
    action: ghost.actions.decompose
    input:
      spec: "{{ spec }}"
    output: task_graph
    on_error: abort

  - id: check_budget
    name: "Verify budget availability"
    action: ghost.actions.check_budget
    input:
      task_count: "{{ task_graph.task_count }}"
      budget_per_task: "{{ variables.budget_per_task }}"
    output: budget_ok
    on_error: abort

  - id: create_worktrees
    name: "Create isolated worktrees"
    action: ghost.actions.create_worktrees
    input:
      task_ids: "{{ task_graph.task_ids }}"
    output: worktrees
    on_error: abort

  - id: execute_parallel
    name: "Execute tasks in parallel"
    action: ghost.actions.parallel_execute
    input:
      task_graph: "{{ task_graph }}"
      worktrees: "{{ worktrees }}"
      max_parallel: "{{ variables.max_parallel }}"
      timeout: "{{ variables.task_timeout }}"
    output: pull_requests
    on_error: retry_task
    retry:
      max_attempts: 3
      backoff: exponential

  - id: validate
    name: "Run validation pipeline"
    action: ghost.actions.validate
    input:
      pull_requests: "{{ pull_requests }}"
    output: validation_result
    on_error: reject_and_retry

  - id: merge
    name: "Merge validated PRs"
    action: ghost.actions.merge
    input:
      pull_requests: "{{ pull_requests }}"
      validation: "{{ validation_result }}"
    output: merge_result
    on_error: abort

  - id: report
    name: "Generate build report"
    action: ghost.actions.report
    input:
      spec: "{{ spec }}"
      task_graph: "{{ task_graph }}"
      pull_requests: "{{ pull_requests }}"
      validation: "{{ validation_result }}"
      merge: "{{ merge_result }}"
    output: build_report

on_complete:
  - action: ghost.actions.notify
    target: human
    message: "Build complete: {{ build_report.summary }}"

on_error:
  - action: ghost.actions.rollback
    target: all_worktrees
  - action: ghost.actions.notify
    target: human
    message: "Build failed: {{ error.message }}"
```

### 5.2 Task Assignment

```yaml
assignment:
  strategy: capability-matching
  
  agent_capabilities:
    claude_code:
      languages: [python, javascript, typescript, go, rust, java, c, cpp]
      strengths: [code_generation, refactoring, debugging]
      weaknesses: [ui_design, creative_writing]
      cost_per_1k_tokens: 0.003
      context_window: 200000
    
    codex:
      languages: [python, javascript, typescript, go, rust]
      strengths: [code_generation, test_generation]
      weaknesses: [complex_architecture]
      cost_per_1k_tokens: 0.002
      context_window: 128000
    
    opencode:
      languages: [python, javascript, typescript, go]
      strengths: [quick_prototypes, simple_tasks]
      weaknesses: [complex_systems]
      cost_per_1k_tokens: 0.001
      context_window: 64000
    
    gemini_cli:
      languages: [python, javascript, typescript]
      strengths: [test_generation, documentation]
      weaknesses: [complex_logic]
      cost_per_1k_tokens: 0.001
      context_window: 100000
  
  assignment_rules:
    - Match task language to agent capabilities
    - Match task complexity to agent strengths
    - Distribute load evenly across agents
    - Ensure model diversity for ensemble validation
    - Respect budget constraints
  
  example:
    task: "Implement JWT authentication (complex, security-critical)"
    primary: claude_code  # strongest for complex logic
    reviewer: codex        # different model for cross-review
    tester: gemini_cli     # different model for test generation
```

### 5.3 Dependency Resolution

```python
# Pseudocode for dependency resolution

class TaskScheduler:
    def __init__(self, task_graph, max_parallel):
        self.graph = task_graph
        self.max_parallel = max_parallel
        self.completed = set()
        self.in_progress = set()
    
    def get_ready_tasks(self):
        """Return tasks whose dependencies are all completed."""
        ready = []
        for task in self.graph.tasks:
            if task.id in self.completed:
                continue
            if task.id in self.in_progress:
                continue
            if all(dep in self.completed for dep in task.dependencies):
                ready.append(task)
        return ready
    
    def get_parallel_batch(self):
        """Get a batch of tasks that can run in parallel."""
        ready = self.get_ready_tasks()
        available_slots = self.max_parallel - len(self.in_progress)
        return ready[:available_slots]
    
    def complete_task(self, task_id):
        """Mark a task as completed and return newly ready tasks."""
        self.in_progress.remove(task_id)
        self.completed.add(task_id)
        return self.get_ready_tasks()
    
    def detect_cycles(self):
        """Detect circular dependencies before execution."""
        visited = set()
        rec_stack = set()
        
        def dfs(node):
            visited.add(node)
            rec_stack.add(node)
            for dep in self.graph.get_dependencies(node):
                if dep not in visited:
                    if dfs(dep):
                        return True
                elif dep in rec_stack:
                    return True
            rec_stack.remove(node)
            return False
        
        for task in self.graph.tasks:
            if task.id not in visited:
                if dfs(task.id):
                    raise CircularDependencyError(task.id)
```

### 5.4 Error Handling & Recovery

```yaml
error_handling:
  strategies:
    retry:
      max_attempts: 3
      backoff: exponential
      initial_delay: 5  # seconds
      max_delay: 60
      retryable_errors:
        - timeout
        - rate_limit
        - context_overflow
      non_retryable_errors:
        - perimeter_violation
        - security_critical
        - budget_exhausted
    
    fallback:
      # If primary agent fails, try fallback
      chain:
        - claude_code
        - codex
        - opencode
      switch_on:
        - agent_unavailable
        - agent_error
        - quality_threshold_not_met
    
    rollback:
      trigger: validation_failure
      action: discard_worktree
      notify: true
    
    escalation:
      trigger: max_retries_exhausted
      action: notify_human
      context:
        - error_logs
        - partial_output
        - attempted_solutions
  
  circuit_breaker:
    # Stop if too many failures
    failure_threshold: 5
    reset_timeout: 300  # 5 minutes
    half_open_max: 1
```

---

## 6. Execution Layer

### 6.1 Ralph-Style Execution Loop

```python
# Pseudocode for the Ralph loop

class RalphLoop:
    """
    Run until PRD complete.
    Fresh context per iteration.
    Memory persists via git history + progress files.
    """
    
    def __init__(self, task, agent, max_iterations=10):
        self.task = task
        self.agent = agent
        self.max_iterations = max_iterations
        self.iteration = 0
        self.progress = ProgressTracker(task.id)
    
    def run(self):
        while not self.is_complete() and self.iteration < self.max_iterations:
            self.iteration += 1
            
            # 1. Fresh context (prevent context rot)
            context = self.build_context()
            
            # 2. Execute iteration
            result = self.agent.execute(context)
            
            # 3. Self-test (visible scenarios only)
            test_result = self.run_self_tests(result)
            
            # 4. Update progress
            self.progress.update(result, test_result)
            
            # 5. Check if stuck
            if self.is_stuck():
                self.escalate("Agent stuck — no progress in 3 iterations")
                break
            
            # 6. Check budget
            if self.budget_exhausted():
                self.escalate("Budget exhausted")
                break
        
        return self.build_result()
    
    def build_context(self):
        """Build minimal context for this iteration."""
        return {
            "task": self.task.description,
            "acceptance_criteria": self.task.acceptance_criteria,
            "current_state": self.progress.current_state,
            "previous_attempts": self.progress.recent_failures(3),
            "codebase_context": self.get_relevant_code(),
            "budget_remaining": self.budget_remaining(),
            "constraints": self.task.constraints,
        }
    
    def is_complete(self):
        """Check if all acceptance criteria are met."""
        return all(
            self.progress.criteria_status(c) == "passing"
            for c in self.task.acceptance_criteria
        )
    
    def is_stuck(self):
        """Detect if agent is making no progress."""
        recent = self.progress.recent_iterations(3)
        if len(recent) < 3:
            return False
        # Stuck if same error repeats
        return len(set(r.error for r in recent if r.error)) == 1
```

### 6.2 Worktree Isolation

```bash
#!/bin/bash
# scripts/create_worktree.sh
# Creates an isolated git worktree for a task

TASK_ID=$1
SPEC_PATH=$2

# Create worktree
git worktree add ".worktrees/${TASK_ID}" -b "task/${TASK_ID}"

# Copy only necessary files (not the whole repo)
cd ".worktrees/${TASK_ID}"

# Set up isolated environment
cp -r src/ ./
cp package.json ./
cp tsconfig.json ./
cp -r tests/ ./ 2>/dev/null || true

# Create task context file
cat > .ghost_context.json <<EOF
{
  "task_id": "${TASK_ID}",
  "created_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "isolated": true,
  "perimeter_enforced": true
}
EOF

echo "Worktree created for task ${TASK_ID}"
```

```bash
#!/bin/bash
# scripts/destroy_worktree.sh
# Cleans up a worktree after task completion

TASK_ID=$1
STATUS=$2  # success | failure

# Generate diff for the main repo
cd ".worktrees/${TASK_ID}"
git diff --binary > "/tmp/${TASK_ID}.patch"

# Remove worktree
git worktree remove ".worktrees/${TASK_ID}" --force

# Clean up branch
git branch -D "task/${TASK_ID}" 2>/dev/null || true

echo "Worktree ${TASK_ID} cleaned up (status: ${STATUS})"
```

### 6.3 Proof of Work

Every task submission must include proof of work:

```yaml
proof_of_work:
  required_artifacts:
    - type: test_results
      format: junit.xml
      description: "Unit and integration test results"
    
    - type: coverage_report
      format: lcov.info
      description: "Code coverage report"
      minimum: 80
    
    - type: build_log
      format: text
      description: "Build output log"
    
    - type: diff_summary
      format: markdown
      description: "Summary of changes with file list"
    
    - type: performance_benchmark
      format: json
      description: "Performance benchmarks (if applicable)"
      condition: "task.has_performance_criteria"
  
  verification:
    - All tests must pass
    - Coverage must meet minimum
    - Build must succeed
    - No new linter errors
    - Performance must meet thresholds
```

### 6.4 Specialist Agents

```yaml
specialists:
  frontend:
    description: "UI/UX implementation"
    capabilities: [react, vue, css, accessibility]
    tools: [storybook, chromatic, lighthouse]
    when_to_use: "task involves UI components"
  
  backend:
    description: "API and service implementation"
    capabilities: [rest, graphql, databases, caching]
    tools: [postman, pgadmin, redis-cli]
    when_to_use: "task involves server-side logic"
  
  database:
    description: "Schema design and queries"
    capabilities: [sql, migrations, optimization, indexing]
    tools: [pgadmin, mysql-workbench]
    when_to_use: "task involves data model changes"
  
  devops:
    description: "Infrastructure and deployment"
    capabilities: [docker, kubernetes, terraform, ci/cd]
    tools: [terraform, helm, github-actions]
    when_to_use: "task involves infrastructure"
    restriction: "cannot modify deploy/ (perimeter)"
  
  security:
    description: "Security implementation and audit"
    capabilities: [auth, encryption, owasp, audit]
    tools: [snyk, trivy, OWASP ZAP]
    when_to_use: "task involves security concerns"
    restriction: "cannot modify auth/ or security/ (perimeter)"
  
  docs:
    description: "Documentation generation"
    capabilities: [api-docs, readme, changelog, tutorials]
    tools: [swagger, markdown, diagrams]
    when_to_use: "task involves user-facing features"
  
  test:
    description: "Test generation and maintenance"
    capabilities: [unit, integration, e2e, property-based]
    tools: [jest, pytest, vitest, cypress]
    when_to_use: "any implementation task"
  
  refactor:
    description: "Code quality and refactoring"
    capabilities: [lint, format, dead-code, complexity]
    tools: [eslint, prettier, sonarqube]
    when_to_use: "task involves existing code"
```

---

## 7. Validation Layer

### 7.1 Holdout Set Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    HOLDOUT SYSTEM                            │
│                                                             │
│  ┌─────────────────────┐     ┌─────────────────────────┐   │
│  │   BUILD REPO         │     │   HOLDOUT REPO           │   │
│  │                     │     │                         │   │
│  │  src/               │     │  scenarios/             │   │
│  │  tests/  ←visible  │     │  scenarios/*.feature    │   │
│  │  specs/             │     │  fixtures/              │   │
│  │  docs/              │     │  expected/              │   │
│  │                     │     │  judges/                │   │
│  │                     │     │                         │   │
│  └─────────────────────┘     │  ENCRYPTED AT REST      │   │
│                              │  SEPARATE ACCESS CONTROL │   │
│                              └─────────────────────────┘   │
│                                         │                   │
│                                         │ (merge trigger)  │
│                                         ▼                   │
│                              ┌─────────────────────────┐   │
│                              │   VALIDATION RUNNER      │   │
│                              │                         │   │
│                              │  1. Decrypt scenarios   │   │
│                              │  2. Spin up DTUs        │   │
│                              │  3. Execute scenarios   │   │
│                              │  4. Judge results       │   │
│                              │  5. Generate verdict    │   │
│                              │  6. Re-encrypt & purge  │   │
│                              └─────────────────────────┘   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 7.2 LLM Judge Specification

```yaml
judge:
  model: "claude-sonnet-4-20250514"  # Different from implementer
  temperature: 0  # Deterministic judging
  max_tokens: 4096
  
  prompt: |
    You are an impartial software quality judge.
    
    Your task: evaluate whether the implemented software
    meets the acceptance criteria described in the scenario.
    
    Rules:
    1. You have NOT seen the implementation code.
    2. You have NOT seen the test results.
    3. You ONLY see: the scenario, the expected behavior,
       and the actual observed behavior.
    4. Score based on observed behavior, not code quality.
    5. Be strict but fair. Edge cases matter.
    
    Scoring:
    - 100: Perfect. All criteria met, including edge cases.
    - 80-99: Acceptable. All core criteria met.
    - 60-79: Partial. Some criteria met, gaps exist.
    - 40-59: Incomplete. Major criteria missing.
    - 0-39: Unacceptable. Fundamental failures.
    
    Output format (JSON):
    {
      "score": <0-100>,
      "verdict": "pass|fail",
      "findings": [
        {
          "criterion": "...",
          "status": "met|unmet|partial",
          "evidence": "...",
          "severity": "critical|major|minor"
        }
      ],
      "edge_cases_missed": ["..."],
      "recommendation": "merge|revise|reject"
    }
  
  calibration:
    # Regularly validate judge against human decisions
    frequency: every_100_judges
    metric: agreement_rate
    threshold: 0.85
    action_on_drift: retrain_prompt
```

### 7.3 Digital Twin Universe

```yaml
dtu:
  description: >
    Behavioral clones of third-party services.
    Unlimited, rate-limit-free testing at production scale.
  
  twins:
    auth_provider:
      real_service: "Okta / Auth0 / Firebase Auth"
      implementation: Go binary
      port: 9001
      features:
        - user CRUD
        - token issuance/validation
        - OAuth2 flows
        - MFA
      edge_cases:
        - clock skew
        - token expiration races
        - concurrent refresh
    
    database:
      real_service: "PostgreSQL 15"
      implementation: Go binary with SQLite backend
      port: 9002
      features:
        - SQL queries
        - transactions
        - constraints
        - indexes
      edge_cases:
        - deadlock detection
        - constraint violations
        - connection pool exhaustion
    
    object_storage:
      real_service: "AWS S3"
      implementation: Go binary with local filesystem
      port: 9003
      features:
        - PUT/GET/DELETE objects
        - presigned URLs
        - multipart uploads
        - bucket policies
      edge_cases:
        - concurrent writes
        - large file handling
        - network interruption
    
    email:
      real_service: "SendGrid / AWS SES"
      implementation: Go binary with local capture
      port: 9004
      features:
        - send email
        - template rendering
        - delivery tracking
      edge_cases:
        - bounce handling
        - rate limiting
        - attachment handling
    
    payment:
      real_service: "Stripe"
      implementation: Go binary
      port: 9005
      features:
        - create charge
        - refund
        - subscription
        - webhook handling
      edge_cases:
        - duplicate charges
        - network timeout
        - idempotency
  
  lifecycle:
    startup: "docker-compose up -d dtu-*"
    reset: "docker-compose restart dtu-*"
    teardown: "docker-compose down dtu-*"
    health_check: "curl localhost:9001/health"
```

### 7.4 Mutation Testing

```python
# Pseudocode for mutation testing

class MutationTester:
    """
    Introduce bugs, verify tests catch them.
    Ratchet: once caught, stays caught forever.
    """
    
    MUTATION_TYPES = [
        "replace_operator",      # + → -, > → >=
        "replace_constant",      # 42 → 0, 42 → -1
        "replace_variable",      # a → b
        "remove_condition",      # if x → always
        "negate_condition",      # if x → if !x
        "remove_statement",      # delete a line
        "swap_arguments",        # f(a,b) → f(b,a)
        "replace_return",        # return x → return None
    ]
    
    def __init__(self, source_files, test_runner):
        self.source_files = source_files
        self.test_runner = test_runner
        self.ratchet = RatchetStore()
    
    def generate_mutations(self, count=100):
        mutations = []
        for _ in range(count):
            file = random.choice(self.source_files)
            mutation_type = random.choice(self.MUTATION_TYPES)
            mutation = self.apply_mutation(file, mutation_type)
            
            # Skip if already in ratchet
            if self.ratchet.contains(mutation.signature):
                continue
            
            mutations.append(mutation)
        
        return mutations
    
    def run_mutation_tests(self, mutations):
        results = []
        for mutation in mutations:
            # Apply mutation
            mutation.apply()
            
            # Run tests
            test_result = self.test_runner.run()
            
            # Record result
            caught = not test_result.passed
            results.append({
                "mutation": mutation,
                "caught": caught,
                "test_that_caught": test_result.failing_tests[0] if caught else None,
            })
            
            # Revert mutation
            mutation.revert()
            
            # Update ratchet if caught
            if caught:
                self.ratchet.add(mutation.signature)
        
        return results
    
    def score(self, results):
        caught = sum(1 for r in results if r["caught"])
        total = len(results)
        return caught / total if total > 0 else 1.0
```

### 7.5 Adversarial Testing

```yaml
adversarial:
  description: >
    Two agents: builder and breaker.
    Builder writes code, breaker writes tests to break it.
    Code ships when builder beats breaker.
  
  process:
    rounds: 5
    
    builder:
      agent: claude_code
      prompt: |
        Implement the following feature. Your goal is to write
        code that passes ALL tests, including edge cases.
        The breaker will try to find bugs in your code.
    
    breaker:
      agent: gemini  # different model family
      prompt: |
        Write tests that try to BREAK the implementation.
        Think of edge cases, boundary conditions, race conditions,
        security vulnerabilities, and error handling gaps.
        The builder must pass ALL your tests for the code to ship.
    
    judge:
      agent: claude_code
      role: run breaker's tests against builder's code
    
    ship_condition:
      - breaker_tests_pass: "> 95%"
      - builder_tests_pass: "100%"
      - critical_issues_found: 0
    
    escalation:
      trigger: "rounds exhausted without agreement"
      action: human_review
```

---

## 8. Self-Improvement Loop

### 8.1 Ouroboros Budgeted Evolution

```yaml
evolution:
  model: ouroboros_budgeted
  
  cycle:
    frequency: after_each_build
    max_duration: 3600  # 1 hour
    max_cost: 500  # dollars
    
    steps:
      1. grade:
         action: evaluate_build_quality
         input: [validation_results, human_feedback, test_scores]
         output: grade_sheet
      
      2. extract_patterns:
         action: identify_success_patterns
         input: [grade_sheet, successful_builds]
         output: patterns[]
      
      3. extract_anti_patterns:
         action: identify_failure_patterns
         input: [grade_sheet, failed_builds]
         output: anti_patterns[]
      
      4. update_prompts:
         action: refine_agent_prompts
         input: [patterns, anti_patterns]
         output: updated_prompts
      
      5. validate_improvement:
         action: test_against_holdout
         input: [updated_prompts]
         output: improvement_score
      
      6. commit_or_rollback:
         action: apply_if_improved
         condition: improvement_score > current_score
         output: committed | rolled_back
    
    termination:
      - max_cycles: 10
      - improvement_plateau: 3 cycles with < 1% improvement
      - budget_exhausted: true
      - human_approval: required for prompt changes > 20%
```

### 8.2 Pattern Library

```yaml
patterns:
  storage: git + vector_db
  
  structure:
    pattern:
      id: "uuid"
      name: "short description"
      category: "architecture | testing | security | performance | style"
      confidence: "0.0 - 1.0"
      source: "build_id where first observed"
      observations: "count of times seen"
      context: "when to apply this pattern"
      template: "reusable code/structure template"
      evidence: ["build_ids where it worked"]
      anti_evidence: ["build_ids where it failed"]
      created_at: "timestamp"
      updated_at: "timestamp"
  
  extraction:
    llm_prompt: |
      Analyze this successful build and extract reusable patterns.
      A pattern is: a solution that worked in this context AND
      is likely to work in similar contexts.
      
      For each pattern, provide:
      1. A short name
      2. The category
      3. The context where it applies
      4. A reusable template
      5. Evidence from this build
      
      Be conservative: only extract patterns with clear evidence.
      Do not invent patterns from a single observation.
  
  usage:
    trigger: new_spec_approved
    action: find_relevant_patterns
    injection: include_in_agent_prompt
    max_patterns: 5  # avoid overwhelming agent
```

### 8.3 Gene Transfusion

```yaml
gene_transfusion:
  description: >
    Extract patterns from existing systems and reuse them elsewhere.
    Inspired by StrongDM's approach.
  
  process:
    1. analyze_source:
       action: analyze_existing_codebase
       input: repository_url
       output: extracted_patterns[]
    
    2. assess_relevance:
       action: match_patterns_to_target
       input: [extracted_patterns, target_spec]
       output: relevant_patterns[]
    
    3. adapt_pattern:
       action: contextualize_pattern
       input: [relevant_patterns, target_context]
       output: adapted_patterns[]
    
    4. inject:
       action: add_to_spec
       input: adapted_patterns
       output: enhanced_spec
  
  examples:
    - source: "company's auth service"
      pattern: "JWT refresh token rotation"
      target: "new project's auth spec"
      action: "include rotation as acceptance criterion"
    
    - source: "company's API gateway"
      pattern: "rate limiting middleware"
      target: "new API endpoint spec"
      action: "include rate limiting scenario"
    
    - source: "company's database layer"
      pattern: "soft delete pattern"
      target: "new data model spec"
      action: "include soft delete acceptance criterion"
```

---

## 8.1 Ghost Research

Ghost Research is the standalone R&D sibling of Ghost Factory. It owns empirical discovery rather than software-production integration. It accepts research requests from Ghost Factory and other ecosystem projects, establishes a baseline, creates an isolated candidate, executes a bounded experiment, evaluates it with protected metrics/holdouts, reproduces promising results, and produces an evidence-backed ADOPT/REJECT/DEFER finding.

Canonical lifecycle:

DISCOVER -> TRIAGE -> HYPOTHESIS -> BASELINE -> ISOLATE -> EXPERIMENT
-> MEASURE -> REPRODUCE -> SECURITY/REGRESSION REVIEW
-> ADOPT / REJECT / DEFER -> PUBLISH -> MONITOR

The evaluator and protected acceptance boundary are immutable from the experimenter's perspective. Research cannot silently alter production, benchmark ground truth, governance, or the security perimeter. This extends the fixed-harness principle of Karpathy's autoresearch from a single ML training loop to general engineering R&D.

Ghost Research may research its own research process, but self-improvements must pass a protected meta-benchmark before promotion.

Integration contract: Ghost Factory may implement validated findings; DMR-X supplies model/capability routing where useful; domain projects own domain objectives and final adoption. Ghost Research remains independently deployable.

---

## 9. Knowledge Layer

### 9.1 Code Graph Schema

```yaml
code_graph:
  nodes:
    - type: Project
      properties: [name, path, language, description]
    
    - type: Module
      properties: [name, path, language, lines_of_code]
    
    - type: Function
      properties: [name, signature, return_type, complexity, lines]
    
    - type: Class
      properties: [name, superclass, interfaces, methods[]]
    
    - type: Variable
      properties: [name, type, scope, mutability]
    
    - type: Import
      properties: [source, symbols[], is_external]
    
    - type: Test
      properties: [name, target_function, framework, status]
    
    - type: Spec
      properties: [name, acceptance_criteria[], tasks[]]
    
    - type: Scenario
      properties: [name, feature, steps[], expected_outcome]
  
  edges:
    - CALLS: Function → Function
    - IMPORTS: Module → Module
    - EXTENDS: Class → Class
    - IMPLEMENTS: Class → Interface
    - DEFINES: Module → Function/Class
    - TESTS: Test → Function
    - IMPLEMENTS_SPEC: Function/Class → Spec
    - VALIDATES: Scenario → Spec
    - DEPENDS_ON: Spec → Spec
  
  queries:
    find_callers:
      description: "Find all functions that call X"
      cypher: "MATCH (f:Function)-[:CALLS]->(target:Function {name: $name}) RETURN f"
    
    find_dead_code:
      description: "Find functions never called"
      cypher: "MATCH (f:Function) WHERE NOT (f)<-[:CALLS]-() AND f.name != 'main' RETURN f"
    
    find_impact:
      description: "What breaks if I change X?"
      cypher: "MATCH path = (f:Function {name: $name})<-[:CALLS*]-(caller) RETURN path"
    
    find_test_coverage:
      description: "What code has no tests?"
      cypher: "MATCH (f:Function) WHERE NOT (f)<-[:TESTS]-() RETURN f"
    
    find_similar:
      description: "Find code similar to X"
      embedding: "cosine_similarity"
```

### 9.2 MCP Tools

```yaml
mcp_tools:
  - name: "code_graph_query"
    description: "Query the code knowledge graph"
    input:
      query: "natural language or cypher"
      max_results: integer
    output:
      nodes: []
      edges: []
      summary: "human-readable summary"
  
  - name: "find_callers"
    description: "Find all callers of a function"
    input:
      function_name: string
      file_path: string (optional)
    output:
      callers: [{file, line, function}]
  
  - name: "find_impact"
    description: "Analyze blast radius of changing a symbol"
    input:
      symbol_name: string
      symbol_type: "function | class | variable | module"
    output:
      direct_dependents: []
      transitive_dependents: []
      tests_affected: []
      specs_affected: []
      risk_level: "low | medium | high | critical"
  
  - name: "get_pyramid_summary"
    description: "Get multi-level summary of codebase"
    input:
      level: "L0 | L1 | L2 | L3"
      target: "file | module | function"
    output:
      summary: string
      children: [] (for zooming in)
      related: [] (for zooming out)
  
  - name: "get_provenance"
    description: "Get full history of a code element"
    input:
      file_path: string
      line_start: integer
      line_end: integer
    output:
      commits: []
      agents: []
      specs: []
      prs: []
      validation_results: []
  
  - name: "find_similar_patterns"
    description: "Find code patterns similar to a reference"
    input:
      reference_code: string
      language: string
    output:
      matches: [{file, line, similarity, pattern}]
  
  - name: "get_test_coverage"
    description: "Get test coverage for a file or function"
    input:
      target: string
    output:
      coverage_percent: float
      covered_lines: []
      uncovered_lines: []
      tests: []
  
  - name: "suggest_tests"
    description: "Suggest tests for uncovered code"
    input:
      target: string
    output:
      suggestions: [{test_name, rationale, scenario}]
```

### 9.3 Pyramid Summaries

```yaml
pyramid:
  levels:
    L0:
      description: "One-line project description"
      example: "E-commerce platform with inventory, cart, and checkout"
      generation: "llm_summary_of_readme"
      max_tokens: 50
    
    L1:
      description: "File-level summaries"
      example: |
        src/auth/jwt.ts — JWT token generation and validation
        src/auth/oauth.ts — OAuth2 flow handlers
        src/auth/middleware.ts — Auth middleware for Express
      generation: "llm_summary_of_file"
      max_tokens: 200
      per_file: true
    
    L2:
      description: "Function-level summaries"
      example: |
        generateToken(payload, secret, expiresIn) — Creates JWT with claims
        validateToken(token, secret) — Verifies JWT signature and expiry
        refreshToken(refreshToken) — Issues new token pair with rotation
      generation: "llm_summary_of_function"
      max_tokens: 100
      per_function: true
    
    L3:
      description: "Full implementation detail"
      example: "Complete source code with comments"
      generation: "raw_source"
  
  usage:
    agent_starts_at: L0
    zoom_in_trigger: agent_needs_more_detail
    zoom_out_trigger: agent_lost_context
    max_zoom_levels: 3  # prevent infinite zoom
```

---

## 10. Operational Modes

### 10.1 Mode Comparison

| Mode | Name | Human Writes | Agent Writes | Validation | Deploy |
|------|------|-------------|-------------|------------|--------|
| M0 | ASSIST | Code | Suggestions | Human | Human |
| M1 | PAIR | Some code | Some code | Human | Human |
| M2 | DELEGATE | Specs only | Code + tests | Agent + Human spot | Human |
| M3 | AUTONOMOUS | Specs + perimeter | Code + tests | Agent (holdout) | Human |
| M4 | DARK | Specs + perimeter | Code + tests | Agent (full) | Agent (with gate) |
| M5 | FULLY_DARK | Nothing | Everything | Agent | Agent |

### 10.2 Mode Progression

```
    Start here
         │
         ▼
    ┌─────────┐     5 successful     ┌─────────┐
    │   M2    │──────builds─────────→│   M3    │
    │ DELEGATE│                      │AUTONOMOUS│
    └─────────┘                      └─────────┘
                                         │
                                    10 successful
                                    builds + proven
                                    holdout
                                         │
                                         ▼
                                    ┌─────────┐
                                    │   M4    │
                                    │  DARK   │
                                    └─────────┘
                                         │
                                    20 successful
                                    builds + 30 days
                                    no incidents
                                         │
                                         ▼
                                    ┌─────────┐
                                    │   M5    │
                                    │FULLY_DARK│
                                    └─────────┘
```

### 10.3 Mode Specifications

```yaml
modes:
  M2:
    name: DELEGATE
    description: "Agent writes code, human reviews every PR"
    gates:
      G0: required
      G1: required
      G2: auto
      G3: human_review_each_pr
      G4: automated
      G5: human_review
      G6: human_approval
    agent_autonomy: low
    human_effort: high (review every PR)
    risk_level: low
    suitable_for: [new_projects, security_critical, regulated]
  
  M3:
    name: AUTONOMOUS
    description: "Agent writes + self-reviews, human spots"
    gates:
      G0: required
      G1: required
      G2: auto
      G3: spot_check_20_percent
      G4: automated
      G5: human_review
      G6: human_approval
    agent_autonomy: medium
    human_effort: medium (spot-check 20% of PRs)
    risk_level: medium
    suitable_for: [proven_projects, web_apps, apis]
  
  M4:
    name: DARK
    description: "Agent writes + validates, human governs"
    gates:
      G0: required
      G1: required
      G2: auto
      G3: spot_check_5_percent
      G4: automated_full
      G5: automated + audit
      G6: automated_with_notification
    agent_autonomy: high
    human_effort: low (governance only)
    risk_level: medium_high
    suitable_for: [internal_tools, non_critical, proven_patterns]
```

---

## 11. Technology Stack

### 11.1 Core Components

| Component | Technology | Justification |
|-----------|------------|---------------|
| Workflow Engine | Custom YAML + Python | Archon pattern, but more flexible |
| Execution Engine | Claude Code (primary) | Best agentic coding model (2026) |
| Fallback Engine | Codex CLI | Free tier available, good quality |
| Tertiary Engine | OpenCode | Free, fast for simple tasks |
| Agent Communication | MCP (Model Context Protocol) | Industry standard, GitNexus proven |
| Isolation | Git worktree | Zero cost, proven by Archon |
| Graph DB | Neo4j Community | Best graph query language (Cypher) |
| Vector DB | ChromaDB | Embedded, no infra needed |
| Orchestration | Temporal.io | Durable execution, fault tolerant |
| Task Queue | Redis + Celery | Simple, proven pattern |
| Config Store | YAML files | Human-readable, git-friendly |
| Secrets | HashiCorp Vault | Industry standard |
| Monitoring | Prometheus + Grafana | Industry standard |
| Logging | pino (via MCP) | Structured, fast |
| CI/CD | GitHub Actions | Native GitHub integration |

### 11.2 Infrastructure

```yaml
infrastructure:
  development:
    type: local
    requirements:
      - docker-compose
      - python 3.11+
      - node 18+
      - git
    services:
      - redis:7
      - neo4j:5
      - chromadb:latest
  
  production:
    type: kubernetes
    requirements:
      - eks/gke/aks
      - helm
    services:
      - temporal-cluster
      - redis-cluster
      - neo4j-cluster
      - chromadb
      - prometheus
      - grafana
      - vault
  
  scaling:
    horizontal: true
    max_agents: 50
    max_concurrent_builds: 10
    max_worktrees: 100
```

---

## 12. Implementation Plan

### Phase 1: Foundation (Week 1-2)

**Goal:** A working pipeline that takes a spec and produces a PR.

| Task | Deliverable | Acceptance Criteria |
|------|-------------|---------------------|
| T1.1 | YAML workflow engine | Parse and execute workflow YAML |
| T1.2 | Git worktree isolation | Create/destroy worktrees per task |
| T1.3 | Single agent runner | Execute task via Claude Code |
| T1.4 | Basic NLSpec parser | Parse NLSpec into task graph |
| T1.5 | Simple validation | Run visible tests, report results |
| T1.6 | Merge logic | Merge PR if tests pass |
| T1.7 | CLI interface | `ghost run spec.yaml` works |

**Definition of Done:**
- `ghost run examples/auth-spec.yaml` produces a PR
- PR passes visible tests
- PR merges automatically
- Build report generated

### Phase 2: Orchestration (Week 3-4)

**Goal:** Multi-agent, parallel execution with governance.

| Task | Deliverable | Acceptance Criteria |
|------|-------------|---------------------|
| T2.1 | Parallel task execution | 5 tasks run concurrently |
| T2.2 | Dependency resolution | Tasks execute in correct order |
| T2.3 | Agent assignment | Tasks assigned by capability |
| T2.4 | Governance gates | G0-G6 implemented |
| T2.5 | Perimeter enforcement | Agents cannot modify perimeter |
| T2.6 | Proof of work | PR includes test results, coverage |
| T2.7 | Retry + fallback | Failed tasks retry with backoff |

### Phase 3: Validation (Week 5-6)

**Goal:** External validation without human review.

| Task | Deliverable | Acceptance Criteria |
|------|-------------|---------------------|
| T3.1 | Holdout set management | Encrypted scenario storage |
| T3.2 | LLM judge | Scores scenarios 0-100 |
| T3.3 | DTU framework | Go binary clones of services |
| T3.4 | Mutation testing | 100 mutations, 95% caught |
| T3.5 | Adversarial testing | Builder vs breaker rounds |
| T3.6 | Quality gates | All gates automated |
| T3.7 | Validation reports | Detailed findings per build |

### Phase 4: Intelligence (Week 7-8)

**Goal:** Self-improving factory with knowledge graph.

| Task | Deliverable | Acceptance Criteria |
|------|-------------|---------------------|
| T4.1 | Code knowledge graph | Full graph of codebase |
| T4.2 | MCP tools | 8 tools exposed to agents |
| T4.3 | Pyramid summaries | L0-L3 auto-generated |
| T4.4 | Provenance tracking | Full audit trail |
| T4.5 | Pattern extraction | Patterns extracted from builds |
| T4.6 | Self-improvement loop | Budgeted evolution working |
| T4.7 | Gene transfusion | Pattern reuse across projects |

### Phase 5: Hardening (Week 9-10)

**Goal:** Production-ready v1.0.

| Task | Deliverable | Acceptance Criteria |
|------|-------------|---------------------|
| T5.1 | Security audit | OWASP + STRIDE complete |
| T5.2 | Performance testing | 50 concurrent builds |
| T5.3 | Documentation | Full docs site |
| T5.4 | Example projects | 3 complete example builds |
| T5.5 | Community | Discord, contributing guide |
| T5.6 | Release | v1.0.0 published |

---

## 13. Anti-Patterns

### 13.1 The "Vibe Coding" Trap

**Anti-pattern:** "Let's just ask the agent to build the whole thing"

**Why it fails:**
- No spec → no acceptance criteria → no way to validate
- Single context window → context rot → quality degrades
- No isolation → one bad change breaks everything
- No validation → agent writes `assert true` tests

**Solution:** Always spec first. Always validate externally. Always isolate.

### 13.2 The "Human Review Everything" Trap

**Anti-pattern:** "We'll have humans review every line of agent code"

**Why it fails:**
- Defeats the purpose of automation
- Humans are slower than agents at finding certain bugs
- Creates a bottleneck
- Humans get fatigued and miss things

**Solution:** Use holdout validation. Humans govern, agents execute.

### 13.3 The "Single Model" Trap

**Anti-pattern:** "We only use Claude Code for everything"

**Why it fails:**
- Every model has blind spots
- No cross-validation
- Model-specific bugs propagate
- No ensemble intelligence

**Solution:** Use at least 2 model families. One implements, one critiques.

### 13.4 The "No Budget" Trap

**Anti-pattern:** "Let the agent run until it's done"

**Why it fails:**
- Agents can loop forever on hard problems
- Costs spiral ($1000s/day possible)
- No incentive to be efficient

**Solution:** Hard budget caps. Fresh context per iteration. Escalation on stuck.

### 13.5 The "No Perimeter" Trap

**Anti-pattern:** "Agents can modify anything"

**Why it fails:**
- Agents will "fix" security code
- Agents will refactor database migrations
- Agents will change deployment configs
- One mistake → production incident

**Solution:** Strict perimeter. Agents cannot touch auth, security, deploy, migrations.

### 13.6 The "Shared Context" Trap

**Anti-pattern:** "All agents share the same conversation"

**Why it fails:**
- Context rot: quality degrades as context grows
- One agent's mistakes poison others
- No isolation between tasks

**Solution:** Fresh context per task. Git worktree per task. Memory via files, not context.

### 13.7 The "No Holdout" Trap

**Anti-pattern:** "Agents test their own code"

**Why it fails:**
- Agents write tests that pass trivially
- `assert true` is a real problem
- Agents optimize for visible tests, not real correctness

**Solution:** Holdout scenarios. Agents never see them. LLM judge evaluates.

### 13.8 The "No Memory" Trap

**Anti-pattern:** "Each build starts from scratch"

**Why it fails:**
- Agents repeat the same mistakes
- No compounding knowledge
- No pattern reuse

**Solution:** Persistent knowledge graph. Pattern library. Gene transfusion.

---

## 14. Metrics & SLAs

### 14.1 Build Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Build success rate | >90% | Builds that merge / total builds |
| Mean time to first PR | <30 min | Spec approved → first PR submitted |
| Mean time to merge | <2 hours | Spec approved → all PRs merged |
| PR rejection rate | <10% | PRs rejected / total PRs |
| Rollback rate | <5% | Builds rolled back / total builds |

### 14.2 Quality Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Holdout pass rate | >80% | Scenarios passed / total scenarios |
| Mutation score | >95% | Mutations caught / total mutations |
| Test coverage | >80% | Lines covered / total lines |
| Security findings | 0 critical | Critical vulnerabilities per build |
| Performance regression | 0 | Builds that exceed latency threshold |

### 14.3 Cost Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Cost per task | <$50 | Total token cost / tasks completed |
| Cost per build | <$500 | Total token cost per build |
| Daily budget adherence | 100% | Days under budget / total days |
| Cost per line of code | <$0.10 | Total cost / lines of code produced |

### 14.4 Agent Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Agent utilization | >80% | Time agents working / total time |
| Agent error rate | <5% | Agent errors / total agent calls |
| Context efficiency | >70% | Useful tokens / total tokens consumed |
| Fresh context benefit | +20% quality | Quality with fresh vs stale context |

### 14.5 Self-Improvement Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Pattern extraction rate | >5 per build | New patterns per build |
| Pattern reuse rate | >30% | Tasks using existing patterns |
| Prompt improvement rate | >2% per cycle | Quality improvement per evolution cycle |
| Gene transfusion success | >50% | Transferred patterns that work |

---

## 15. Risks & Mitigations

### 15.1 Risk Register

| ID | Risk | Likelihood | Impact | Score | Mitigation |
|----|------|------------|--------|-------|------------|
| R1 | Agent produces insecure code | Medium | Critical | HIGH | Security agent + perimeter + G5 gate + DTU testing |
| R2 | Runaway costs | Medium | High | HIGH | Budget caps per task/day + circuit breaker |
| R3 | Context overflow | High | Medium | HIGH | Fresh context per iteration + pyramid summaries |
| R4 | Holdout set leaks | Low | Critical | MEDIUM | Encrypted storage + separate access control + audit |
| R5 | Model regression | Medium | High | HIGH | Ratchet mechanism + rollback + multi-model |
| R6 | Scope creep | High | Medium | HIGH | Strict spec format + G0 gate + NLSpec constraints |
| R7 | Perimeter breach | Low | Critical | MEDIUM | Git hooks + CI enforcement + audit trail |
| R8 | Agent stuck in loop | Medium | Medium | MEDIUM | Max iterations + stuck detection + escalation |
| R9 | DTU fidelity gap | Medium | High | HIGH | Regular calibration against real services |
| R10 | Knowledge graph staleness | High | Low | LOW | Auto-reindex on merge + staleness alerts |

### 15.2 Risk Response Plan

```yaml
risk_response:
  R1_security:
    detect: security_scan finds critical finding
    respond:
      1. Block merge
      2. Notify security role
      3. Agent attempts fix (max 2 tries)
      4. If still failing → escalate to human
    prevent:
      - Perimeter enforcement
      - Security agent review
      - DTU security testing
  
  R2_runaway_costs:
    detect: task_cost > budget_per_task * 1.5
    respond:
      1. Pause task
      2. Notify human
      3. Agent summarizes progress
      4. Human decides: increase budget or abort
    prevent:
      - Hard budget caps
      - Circuit breaker
      - Per-task timeout
  
  R3_context_overflow:
    detect: context_utilization > 90%
    respond:
      1. Flush context
      2. Reload from pyramid summary
      3. Continue with fresh context
    prevent:
      - Fresh context per iteration
      - Pyramid summaries
      - Max context limits
  
  R4_holdout_leak:
    detect: unauthorized access to holdout repo
    respond:
      1. Rotate encryption keys
      2. Audit access logs
      3. Regenerate holdout scenarios
      4. Notify security
    prevent:
      - Encryption at rest
      - Separate access control
      - No agent access to holdout repo
```

---

## Appendix A: Glossary

| Term | Definition |
|------|------------|
| **NLSpec** | Natural Language Specification — human-readable, machine-executable spec format |
| **DTU** | Digital Twin Universe — behavioral clones of third-party services |
| **Holdout Set** | Test scenarios stored outside the codebase, invisible to agents |
| **Perimeter** | Files/directories agents cannot modify |
| **Gate** | Governance checkpoint requiring approval |
| **Ralph Loop** | Run-until-complete execution pattern with fresh context per iteration |
| **Gene Transfusion** | Extracting patterns from one system and reusing in another |
| **Mutation Testing** | Introducing bugs to verify tests catch them |
| **Pyramid Summary** | Multi-level code summary (L0-L3) for context management |
| **Proof of Work** | Required artifacts (tests, coverage, build log) for PR submission |

## Appendix B: Reference Projects

| Project | URL | Key Pattern | Stars |
|---------|-----|-------------|-------|
| spec-kit | github.com/github/spec-kit | Spec-driven development | 129k |
| BMAD-METHOD | github.com/bmad-code-org/BMAD-METHOD | Multi-agent methodology | 52k |
| gstack | github.com/garrytan/gstack | Virtual engineering team | 128k |
| Symphony | github.com/openai/symphony | Orchestration layer | 27k |
| Archon | github.com/coleam00/Archon | YAML workflow engine | 23k |
| GitNexus | github.com/abhigyanpatwari/GitNexus | Code intelligence | 45k |
| fabro | github.com/fabro-sh/fabro | Graph workflows + ensemble | 1.5k |
| octopusgarden | github.com/foundatron/octopusgarden | Holdout testing | 57 |
| attractor | github.com/strongdm/attractor | NLSpec specs | 1.3k |
| dark-factory-experiment | github.com/coleam00/dark-factory-experiment | Working reference impl | 121 |
| ouroboros | github.com/Q00/ouroboros | Self-improving loop | 5.5k |
| DUBSOpenHub/dark-factory | github.com/DUBSOpenHub/dark-factory | Sealed-envelope testing | 21 |
| fspec | github.com/sengac/fspec | Spec-driven pipeline | 81 |
| bunny | github.com/ahoward/bunny | Adversarial testing | 13 |
| ralph | github.com/snarktank/ralph | PRD loop pattern | 21k |
| StrongDM | simonwillison.net/2026/Feb/7/software-factory/ | DTU + scenario validation | — |

---

**End of Specification**

*This document is a living artifact. Update it as patterns are validated or invalidated.*
