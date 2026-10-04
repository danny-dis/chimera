# Ghost Factory — AI Code Review Research & Integration Plan

**Status:** Research baseline — September 2026  
**Scope:** CodeRabbit, PR-Agent, Kodus, OpenHands, Greptile, and adjacent review patterns  
**Purpose:** Determine what Ghost Factory should borrow, integrate, replace, or deliberately avoid.

## 1. Executive conclusion

Ghost Factory should **not become a CodeRabbit clone**.

The research points to a more useful boundary:

> **AI code review is a capability inside the factory's independent verification and convergence system, not the factory itself.**

CodeRabbit demonstrates a mature product pattern around context-aware review, incremental review, interactive review conversations, coding plans, custom checks, repository/team knowledge, MCP context, triage and agent loops. Its current product spans PR review, IDE/CLI workflows and planning. The strongest architectural lesson is the breadth of context and the tight loop between review findings and subsequent change. [CodeRabbit docs](https://docs.coderabbit.ai/)

Open-source projects provide complementary pieces. PR-Agent is an open-source AI PR reviewer; Kodus is model-agnostic and self-hostable with an AGPL/community plus commercial enterprise split; OpenHands provides a model-agnostic, MIT-licensed agent/runtime substrate with workspaces, tools and a server; Greptile publishes useful review skills and CLI/on-prem-related components, although the core review product is commercial. [PR-Agent](https://github.com/The-PR-Agent/pr-agent) [Kodus](https://github.com/kodustech/kodus-ai) [OpenHands SDK](https://github.com/OpenHands/software-agent-sdk) [Greptile](https://github.com/greptileai)

Ghost Factory should therefore build a **Review & Verification Fabric** with pluggable review engines. The fabric should combine deterministic analyzers, repository intelligence, independent AI reviewers, security scanners, test/evidence systems, holdouts and convergence. dmr-X should route reviewer/model selection rather than allowing the review subsystem to depend on one model or vendor.

## 2. Product comparison

| Project | Primary value | Open-source posture | Best lesson for Ghost Factory | Ghost Factory treatment |
|---|---|---|---|---|
| CodeRabbit | Context-aware PR review + planning + interactive remediation | Proprietary platform | Rich context, incremental review, conversational remediation, custom checks, triage, review-to-fix loops | **Study/adapt patterns; do not depend on service** |
| PR-Agent | Open-source AI PR review | Open source, community-maintained legacy project | Simple review commands, PR-native automation, provider flexibility | **Adapter/reference implementation** |
| Kodus | Model-agnostic AI code review with self-hosting | AGPL-3.0 for non-enterprise code; enterprise directories commercially licensed | BYOK, model/provider choice, custom rules, learnings/memory, self-hosting | **Adapter/reference; inspect license boundaries before copying code** |
| OpenHands SDK | Coding-agent runtime | MIT | Agent/tool/session/workspace abstraction, remote execution, model agnosticism | **Worker runtime foundation / adapter** |
| Greptile | Deep code review and repository-aware workflow | Commercial core; selected public OSS skills/components | Repository-aware review loops, local CLI workflow, fix/re-review loops, skills | **Study; optional external adapter; borrow public skill patterns** |
| Semgrep | Deterministic static/security analysis | Open-source core + commercial products | High-confidence rule-based findings | **Verification adapter** |
| SonarQube | Static quality/security analysis | Community/open-source components + commercial editions | Broad deterministic quality gates | **Verification adapter** |
| Augment Review PR | AI PR review using Auggie | Public MIT action, commercial agent backend | Rules, GitHub Action integration, full checkout/context | **Optional adapter/reference** |

The comparison is intentionally architectural rather than a feature-score contest. Ghost Factory needs a replaceable verification layer rather than one winning reviewer.

## 3. CodeRabbit — what matters

### 3.1 Review is context, not just a diff

CodeRabbit explicitly combines PR changes with repository/team context, code guidelines, linked issues and historical PR context. Its knowledge-base documentation also describes optional multi-repository analysis and MCP sources. This validates Ghost Factory's existing repository-intelligence and context-compilation direction: review should be grounded in the codebase's architecture and intent, not only the changed lines.

### 3.2 Incremental review is important

CodeRabbit reviews new commits incrementally instead of treating every update as a completely unrelated PR. Ghost Factory should model review state against a commit/run lineage so that resolved findings are not repeatedly rediscovered while genuinely new or regressed issues remain visible.

### 3.3 Review and remediation should form a controlled loop

CodeRabbit supports interactive conversations, one-click/agentic fixes and review loops. Ghost Factory should adopt the **loop**, but make convergence and acceptance authoritative:

```text
change
  -> review
  -> evidence-backed finding
  -> repair candidate
  -> isolated execution
  -> re-test
  -> re-review
  -> acceptance gate
```

A reviewer must not be able to declare its own fix correct without independent evidence.

### 3.4 Custom checks are a useful abstraction

CodeRabbit custom checks allow natural-language validation instructions and evidence gathering in a read-only environment with repository search and sandboxed commands. Ghost Factory should generalize this into typed **Verification Policies** that can invoke deterministic tools and AI workers but always emit machine-readable evidence.

### 3.5 Planning and review belong on the same evidence graph

CodeRabbit's planning product grounds implementation plans in the actual repository. Ghost Factory should connect its specification engine to review through the traceability chain:

`objective -> specification -> acceptance criteria -> plan -> changes -> tests -> review findings -> evidence -> acceptance`

This is stronger than treating code review as a final conversational step.

## 4. PR-Agent — what matters

PR-Agent is an open-source AI-powered PR reviewer and remains useful as a reference for PR-native automation and tool boundaries. It should be treated as a **review adapter**, not as Ghost Factory's central architecture.

Useful concepts:

- automated PR description/review workflows;
- explicit review commands;
- configurable review behavior;
- integration through GitHub/CI workflows;
- model/provider abstraction.

Do not make Ghost Factory's domain model equivalent to PR-Agent's command model. Ghost Factory operates across local repositories, Git providers, issue systems, generated work items, continuous maintenance and non-PR tasks.

## 5. Kodus — what matters

Kodus is particularly aligned with Ghost Factory's model-control philosophy. Its public repository describes model/provider flexibility, BYOK, custom rules, learnings/memory and self-hosting. The repository uses AGPL-3.0 for non-enterprise code while `.ee.`/enterprise areas have separate commercial licensing.

Useful concepts:

- model/provider independence;
- user-controlled review rules;
- persistent review learnings;
- self-hosted execution;
- review cadence and changed-file filtering;
- cross-repository context as an explicit capability.

Ghost Factory should **not copy enterprise-licensed Kodus code into the project**. Borrow architectural patterns and use adapters unless a component's license is clearly compatible.

## 6. OpenHands — what matters

OpenHands is not principally a code-review product. It is more important to Ghost Factory as an execution substrate. Its current Software Agent SDK provides Python/TypeScript/REST APIs, tools, conversations, workspaces, remote execution and model-agnostic LLM integration; the repository is MIT licensed.

Ghost Factory should use the OpenHands boundary as a model for an interchangeable worker runtime:

```text
Factory job
   -> worker contract
      -> OpenHands adapter
      -> native Ghost worker
      -> Codex-style adapter
      -> Claude Code-style adapter
      -> lightweight SWE worker
      -> human-assisted worker
```

The factory owns policy, scheduling, evidence and acceptance. The worker owns task execution.

## 7. Greptile — what matters

Greptile's public GitHub organization exposes useful skills for checking PR state, running local review and implementing a review/fix/re-review loop. Its public `greploop` pattern is particularly relevant: review, collect findings, fix, re-review, and continue until the review reaches its acceptance condition.

Ghost Factory should generalize this pattern into the convergence engine, with stronger safeguards:

- bounded iterations;
- independent validator authority;
- regression detection;
- holdout tests;
- budget/resource limits;
- evidence provenance;
- escalation when the system stagnates.

Greptile's commercial review engine should remain an optional external adapter rather than a dependency.

## 8. The architectural synthesis

The review subsystem should be layered:

```text
                    FACTORY TARGET
                          |
               Specification / acceptance
                          |
                 Repository intelligence
                          |
              +-----------v------------+
              |   REVIEW ORCHESTRATOR  |
              +-----------+------------+
                          |
          +---------------+----------------+
          |               |                |
    Deterministic     AI reviewers      Evidence
    analyzers         / agents           collectors
          |               |                |
    Semgrep/Sonar     PR-Agent         tests/CI
    linters/type      Kodus            runtime traces
    checkers          OpenHands        browser/visual
                      Greptile*        security scanners
                      CodeRabbit*
          |               |                |
          +---------------+----------------+
                          |
                    Finding fusion
                          |
                confidence + severity
                          |
                  Independent gate
                          |
              +-----------+-----------+
              |                       |
           ACCEPT                  REPAIR
                                      |
                               isolated worker
                                      |
                                  re-test
                                      |
                                  re-review
                                      |
                                  converge
```

`*` External commercial services are optional adapters, not architectural dependencies.

## 9. New Ghost Factory concepts to implement

### 9.1 Review Orchestrator

A deterministic service that creates review jobs, chooses review profiles, schedules reviewers, deduplicates findings and sends evidence to the acceptance gate.

### 9.2 Review Profiles

A versioned review profile should define:

- risk level;
- review depth;
- required deterministic analyzers;
- required AI reviewer classes;
- repository scopes;
- security requirements;
- holdout requirements;
- evidence requirements;
- budget/latency limits;
- human approval policy.

Example profiles: `fast`, `standard`, `deep`, `security-critical`, `release`, `migration`, `autonomous-maintenance`.

### 9.3 Finding Contract

Every finding should be normalized into a machine-readable structure containing at least:

- stable finding ID;
- source/reviewer;
- rule or reasoning category;
- severity;
- confidence;
- affected artifact/symbol/line range;
- evidence references;
- specification/requirement linkage;
- exploitability or impact where relevant;
- proposed remediation;
- status and lineage;
- reviewer independence metadata.

### 9.4 Evidence-backed findings

An AI reviewer should not be allowed to create an acceptance-blocking finding solely from unsupported prose. High-severity findings should carry evidence such as a failing test, static-analysis result, reproducible trace, code-path explanation, security proof/indicator, or independently corroborated reviewer finding.

### 9.5 Finding fusion

Multiple reviewers will often identify the same underlying defect. The factory should cluster findings by code location, semantic signature and evidence, then calculate a confidence score without blindly averaging model opinions.

A deterministic security finding from a trusted scanner should not be diluted because an LLM disagrees. Conversely, several weak AI suspicions should not automatically become a critical blocker.

### 9.6 Review memory

NOESIS/SMS integration should store review outcomes as factory memory, including:

- accepted/rejected findings;
- false-positive patterns;
- project-specific rules;
- reviewer performance;
- successful remediation strategies;
- recurring regressions;
- architecture-specific risks.

The memory layer should not silently change acceptance policy. Policy changes remain governed artifacts.

### 9.7 dmr-X integration

dmr-X should route review work by task characteristics:

- security reasoning -> security-capable reviewer/model;
- architecture review -> high-reasoning model;
- simple style/type issue -> deterministic tool first;
- repository-wide change -> long-context/code-aware reviewer;
- local/offline/privacy-sensitive review -> local model;
- high-risk acceptance -> multiple independent reviewers.

Routing decisions and model performance should become evidence that feeds the optimization subsystem.

## 10. What Ghost Factory should build itself

Build natively:

1. Review job and lifecycle contracts.
2. Review profiles/policies.
3. Finding/evidence schemas.
4. Reviewer adapter interface.
5. Finding fusion and deduplication.
6. Independent acceptance gate.
7. Review-to-repair convergence loop.
8. Review lineage across commits/runs.
9. dmr-X routing integration.
10. Factory-memory integration.
11. Holdout/adversarial review support.
12. GitHub/GitLab/CI integration through adapters.

Do **not** build a new LLM coding-agent runtime merely to support review. Reuse OpenHands or other worker runtimes through the existing agent-runtime abstraction.

## 11. What should be integrated/adapted

### High priority

- **OpenHands SDK:** worker execution adapter.
- **PR-Agent:** PR-review adapter/reference implementation.
- **Kodus:** model-agnostic review/reference patterns; inspect licensing before copying code.
- **Semgrep/Sonar-like tools:** deterministic verification adapters.

### Medium priority

- **Greptile:** optional commercial adapter and study of public review-loop/skill patterns.
- **CodeRabbit:** external review adapter for comparative benchmarking; do not make it a dependency.
- **Augment Review PR:** optional GitHub Action/reference integration.

### Research only

Any project whose strongest value is a UX or hosted service feature should be studied for product behavior rather than embedded in the kernel.

## 12. Proposed implementation sequence

### R1 — Contracts

Define `ReviewJob`, `ReviewProfile`, `Reviewer`, `Finding`, `EvidenceRef`, `ReviewRun`, `ReviewDecision` and lineage contracts.

### R2 — Deterministic baseline

Integrate formatting, lint, type-check, test, dependency/license and security scanners. Establish evidence collection before adding more LLM reviewers.

### R3 — AI reviewer adapter

Implement one generic reviewer interface and adapters for OpenHands/PR-Agent-style workers. Add model selection through dmr-X.

### R4 — Finding fusion

Implement deduplication, severity normalization, confidence and corroboration rules.

### R5 — Independent acceptance

Add builder/validator separation, holdouts and evidence-backed acceptance gates.

### R6 — Repair loop

Allow accepted findings to generate bounded repair jobs. Re-test and re-review in isolated workspaces.

### R7 — Memory and learning

Persist reviewer performance, project rules and false-positive patterns through the factory memory contract.

### R8 — External benchmark adapters

Benchmark Ghost Factory against CodeRabbit, PR-Agent, Kodus, Greptile and deterministic tools on the same repository changes.

## 13. Benchmark methodology

The factory should compare review systems using the same changes and acceptance scenarios. Metrics should include:

- precision of actionable findings;
- recall of seeded/known defects;
- false-positive rate;
- severity calibration;
- evidence quality;
- time to first useful finding;
- time to accepted repair;
- regression rate;
- token/model cost;
- deterministic-tool cost;
- latency;
- reviewer agreement;
- independence of corroboration;
- percentage of changes accepted without human code review;
- convergence iterations.

A reviewer that produces many comments is not automatically better. The primary objective is **correct decisions supported by evidence**.

## 14. Security and trust model

AI review must be treated as untrusted reasoning, especially when reviewing untrusted repositories. The review worker should receive least-privilege access and operate in read-only or disposable environments by default.

Risks to model explicitly:

- prompt injection inside source code/docs/issues;
- malicious repository scripts;
- data exfiltration through tools/MCP;
- reviewer manipulation/test gaming;
- false security assurances;
- secret exposure in evidence;
- cross-repository information leakage;
- poisoned review memory.

High-risk review should use stronger sandboxing and independent deterministic checks.

## 15. Licensing and provenance rules

Ghost Factory must preserve attribution and license boundaries when adapting upstream code. In particular:

- OpenHands SDK is MIT licensed and is a strong candidate for direct-compatible reuse where desired.
- PR-Agent is open source; verify the exact repository license/version before copying code.
- Kodus uses AGPL-3.0 for non-enterprise code while enterprise areas are separately licensed; enterprise code must not be copied into Ghost Factory without appropriate rights.
- Commercial CodeRabbit/Greptile behavior can be benchmarked or accessed through adapters, but their proprietary implementation should not be treated as source material.
- Public GitHub Actions/skills may still contain dependencies with their own licenses; inspect transitive licenses before vendoring.

A provenance record should accompany every incorporated upstream component.

## 16. Final architectural decision

Ghost Factory will implement **Review & Verification as a first-class factory capability**.

It will not implement a monolithic "AI reviewer". Instead it will orchestrate:

`deterministic analyzers + repository intelligence + multiple AI reviewers + evidence + independent acceptance + convergence + memory`.

This makes CodeRabbit, PR-Agent, Kodus, Greptile, OpenHands and future systems **replaceable capability providers** rather than architectural dependencies.

The resulting system should be able to outperform a single hosted reviewer by answering a harder question:

> **Is this software change actually correct, secure, specification-compliant, maintainable and ready to integrate — and can the factory prove why?**
