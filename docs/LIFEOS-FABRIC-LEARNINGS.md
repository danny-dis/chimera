# LifeOS + Fabric Learnings for GHOST FACTORY

## Ideal State Artifacts

Engineering work should begin with an observable target state, acceptance criteria, evidence requirements, dependencies, risks and rollback conditions. This is stronger than a prompt or prose requirement alone.

## Verified completion

The factory must distinguish agent claims from evidence. A task is complete only when required checks produce receipts.

Recommended pipeline:

`SCOUT → SPEC/ISA → BUILD → TEST → VERIFY → SECURITY → INTEGRITY → REVIEW → RELEASE → RECEIPTS`

## Receipts

Produce structured build, test, security, review and deployment receipts. Receipts should point to immutable artifacts where possible and record tool/runtime versions and relevant evidence.

## Deterministic gates

Use deterministic checks for formatting, tests, type checks, dependency policy, security scanning, artifact integrity, deployment health and acceptance criteria. LLM judgment can supplement these checks but should not replace them where deterministic verification is possible.

## Rollback and integrity

Changes should support backup, integrity verification and rollback. A release is not successful merely because a coding agent reports success.

## Adaptive work

Capability selection may begin cheaply and escalate when complexity or uncertainty is discovered. DMR-X should provide the actual workers/models; GHOST FACTORY remains focused on the engineering lifecycle.
