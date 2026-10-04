# Jev Integration Specification

## Summary
Adds bounded decision evaluation to Scout -> Orchestrator -> Builder -> Tester -> Reviewer -> Integrator.

## Implementation
- Scout: classify task relevance and likely complexity.
- Orchestrator: rank workflow candidates and required capabilities.
- Builder: estimate risk/complexity and validation depth.
- Tester: classify failures and route retry/fix/escalation.
- Reviewer: score deterministic review dimensions before expensive review.
- Integrator: preflight merge/release risk; never bypass protected gates.
- Integrate through DMR-X, with shadow mode and decision traces.
- Feed results into ECONOMIST and WATCHER.
- Add adversarial tests for malformed outputs and prompt injection.

## Acceptance criteria
- Factory works without Jev.
- Jev cannot approve policy-forbidden operations.
- Expensive LLM work is reduced for bounded gates.
- Automated gates have auditable traces.
