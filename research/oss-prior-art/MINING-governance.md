# Mining — Governance / Audit Cluster

Repos: aegis, meridian (partial, covered by miner D), harness-pack, LandoArtisen/agent-governance,
Birkin, permission-protocol spec, Agentic Trust Framework (ATF), ryanwi/agent-control-plane,
MonetiseBG/circuit-breaker, NickAiNYC/Birkin.

## The convergent primitive: the *authority receipt*

Four independent projects reinvented the same object. This is now a de-facto standard.

| Project | Name | Key fields / properties |
|---|---|---|
| permission-protocol (spec) | **authority receipt** | who authorized · what action (resource, operation, scope) · when (timestamp, TTL) · why (policy ref, approval context) · what happened (outcome, side effects). **No receipt → no execution.** |
| DANNY (yours) | receipt | action_id, timestamp, type, channel, autonomy_level, scope, evidence_refs, self_model_version, twin_confidence, risk_tier, red_line_result, approval_state, rollback_available, final_output |
| Birkin | authorization receipt | signed; embedded in self-contained run package |
| aegis | signed audit receipt | ed25519-signed, Merkle-rooted, per-tenant chain |
| LandoArtisen | audit record | hash-chained JSONL, RFC 8785 JCS canonical hashing |

**Reusable spec — Authority Receipt (RFC-2119 style):**
```
A receipt MUST be produced for every action that produces a side effect.
If an action has no receipt, it MUST NOT execute.
A receipt MUST be immutable and append-only.
A receipt SHOULD carry: actor, action{resource,operation,scope},
  authorization{who,when,ttl,why}, outcome{result,side_effects},
  governance{rules_hash,policy_version}, integrity{hash,prev_hash,sig}.
```

## The convergent hardening pattern: hash-chained, Merkle-anchored, offline-verifiable

Three designs, same shape:

- **harness-pack** — `receipt-chain.jsonl`: append-only, every line hashes the previous. Detects mutation/insertion/reorder/removal of interior lines. **Honest limit documented**: cannot detect mutation of the *final* line or clean tail truncation from the file alone → an atomic git commit anchors exactly those (`git show HEAD:<chain>`). This "state your residual gap" discipline is itself worth copying.
- **Birkin** — Merkle checkpoints + a **self-contained exportable run package** (one JSON). Verifier re-derives the verdict **offline**, no server. 9 independent checks must all pass → `AUTHENTIC`; any of 6 realistic mutations → `TAMPERED` with the failing check named. Package embeds: control-plane public key, agent passport, policy spec, full audit ledger, Merkle checkpoint.
- **LandoArtisen** — `verify_chain()`; hashes use **RFC 8785 JCS** so they verify identically across implementations (canonicalization matters — otherwise cross-impl verification breaks).

**Chain-of-custody pipeline (Birkin), reusable verbatim:**
```
Identity (signed passport)
  → Declared Intent (preferred: agent states intent BEFORE acting)
  → Policy Engine
  → Capability / risk check
  → Tool / action attempt
  → Authorization Receipt (signed)
  → Action (allow | deny | require_approval)
  → Signed Audit Event
  → Merkle Checkpoint
  → verify → AUTHENTIC | TAMPERED
```
"Declared Intent" is the novel bit: intent is a governance input, evaluated before the action, not inferred after.

## Kill-switch requirements (spec-level, adopt verbatim)

permission-protocol §2.4:
- Halt a specific agent immediately
- Halt all agents in a scope (org, project, environment)
- **Preserve state** — stops execution, does not destroy context
- Triggerable by authorized human, by policy violation, or by anomaly detector
- **"A kill switch that requires a code deploy is not a kill switch."**

harness-pack HALT implementation (concrete, cheap, clever):
- `touch .harness/HALT` stops everything **twice over**: launcher refuses new runs; guard hook (fires on *every* tool call, not just Bash) neutralizes in-flight runs.
- HALT search **walks up the directory tree** from both the tool's cwd and `CLAUDE_PROJECT_DIR` → a worker cannot dodge by `cd`-ing into a subdir.
- Delete the file to lift. No restart, no cleanup.
- Note: their `evaluate()`-style guard blocks on exit code 2.

## Autonomy maturity models (two, both map to DANNY's ladder)

**ATF (Cloud Security Alliance, published, CC BY 4.0):**
| Level | Name | Autonomy | Human |
|---|---|---|---|
| 1 | Intern | Observe + Report | Continuous oversight |
| 2 | Junior | Recommend + Approve | Human approves all actions |
| 3 | Senior | Act + Notify | Post-action notification |
| 4 | Principal | Autonomous | Strategic oversight only |

- Maps 1:1 to AWS Scopes 1-4. Maps to ISO/IEC 42001.
- **Demotion is explicit**: agents can be demoted at any time; a critical incident triggers *immediate demotion to Intern*. (DANNY's ladder is ascending-only; demotion is the missing half.)

**permission-protocol governance levels (blast-radius based):**
| Level | Enforces |
|---|---|
| 0 | Logging only — all actions produce receipts |
| 1 | Boundary enforcement — outside-boundary blocked, not just logged |
| 2 | Approval gates — high-stakes need approval; kill switch available |
| 3 | Full — emergency override + anomaly-triggered gates + monitoring + compliance mapping |

Decision matrix (minimum level by capability): read-only→0; internal writes→1; send email/PII/financial/deploy/delete→2; broad multi-system or regulated→3.

## Fail-closed doctrine (LandoArtisen — the sharpest statement)

Two non-negotiable properties:
- **Deny by default.** Allowed only if every gate explicitly allows. Unknown/malformed/ambiguous → blocked.
- **Fail closed.** A gate that crashes, an unreachable reviewer, a metric reading `NaN`, any unexpected error → BLOCK. **"There is no path that throws its way to an ALLOW."**
- Proven by a fuzz pass throwing thousands of malformed inputs asserting they never ALLOW.

**Gate cascade** (ordered, composable): kill switch · permission · finite-input · rate limit · budget · threshold · custom predicate.
- `FiniteInputGate` exists because a non-finite value (`infinity`) slipped past a magnitude check — a real fail-open hole, now screened first. Lesson: **validate finiteness/type at the boundary before any numeric comparison.**

**HardenedReviewer — turning a stochastic model into a gateable verdict:**
- Sample the reviewer N times (e.g. 4); require **quorum AND self-agreement**; deny a wavering panel.
- Sample across **cosmetic perturbations** (e.g. `reorder_payload`) so an order-biased verdict fails closed too.
- "A wobbly model is a broken instrument." An unreliable instrument fails closed — same doctrine applied to metrics.
- Reviewer must answer explicit `APPROVE`; crash/timeout/refusal/unparseable → DENY.

**Capability tokens (LandoArtisen):** signed, scoped, revocable grants with TTL. `revoke(token_id)` → every pending action under it stops at the gate. (Maps to DANNY's `scope` + approval; stronger because revocable mid-flight.)

## Approval-gate semantics (permission-protocol — reuse directly)

Gate types: human-in-the-loop (min→hours) · policy-based (ms) · escalation chain (sequential approvers + timeout fallback) · emergency override (immediate).

Timeout fallback (declared **per gate, not globally**):
- **default-deny** — no approval within TTL → blocked (safe default)
- default-allow — only for low-risk where blocking is worse
- escalation chain with timeout → next approver → chain exhausted → timeout policy

## Anti-patterns the specs name explicitly

- "We already have RBAC/IAM" — traditional access control authorizes humans making low-frequency predictable requests. Agents make **thousands of autonomous decisions/hour and drift over time**; IAM can't detect that the *pattern* of authorized actions changed.
- Audit logs record *what happened* but not *the agent's reasoning or the policy it evaluated*.
- Static policy can't catch behavioral drift.

## What DANNY should adopt (priority order)

1. **Revocable scoped capability tokens** — DANNY has static `scope`; add TTL + `revoke()`. (LandoArtisen)
2. **Demotion path on the autonomy ladder** — critical incident → immediate demote to Observe. (ATF)
3. **Hash-chain the receipts** — upgrade `receipts.ts` from plain JSON array to append-only hash-chained JSONL with RFC 8785 JCS canonicalization; anchor the tail in a git commit. (harness-pack)
4. **Self-contained verifiable export** — one JSON run package, offline re-derivation, N named checks → AUTHENTIC/TAMPERED. (Birkin)
5. **Fail-closed fuzz test** — assert the guard never returns ALLOW under malformed/hostile input. (LandoArtisen)
6. **Per-gate timeout fallback policy** — declare default-deny per gate, not globally. (permission-protocol)
7. **Finite/type validation before numeric comparison** — the `infinity` lesson.

## Licenses

- ATF: spec CC BY 4.0, repo Apache-2.0. Published through CSA — credible.
- permission-protocol: CC BY 4.0 spec.
- harness-pack: Apache-2.0. Real, tested, zero-dep, self-auditing.
- LandoArtisen/agent-governance: **PolyForm Noncommercial 1.0.0** — commercial use needs a license. Design is still readable for ideas.
- Birkin: check LICENSE (not yet confirmed).
