# AI Software Factory — Deep Extraction for Ghost Factory

**Source:** `coleam00/ai-software-factory` and its current operating model, plus the related `dark-factory-experiment` patterns.

**Purpose:** Capture the useful architectural and operational lessons so Ghost Factory does not merely copy the upstream implementation.

## 1. The real product insight

The hard problem is not getting an agent to write code. The hard problem is making a merge trustworthy when nobody read the diff.

Therefore Ghost Factory must optimize for **trustworthy autonomy**, not maximum agent autonomy.

A worker saying `done` is never an acceptance signal. Acceptance is an independently produced claim backed by observable evidence.

## 2. Mission is an executable product boundary

Every managed project gets a mission contract:

- what the product is;
- who it serves;
- core capabilities;
- explicit non-goals/out-of-scope items;
- hard invariants;
- important quality properties.

The out-of-scope list is especially important. Almost any feature can be argued to be useful; the mission must be able to reject useful-but-wrong work.

Mission changes are privileged governance changes, not normal feature work.

## 3. Separate three kinds of repository instructions

Ghost Factory should preserve the useful distinction demonstrated by the upstream dark-factory model:

- **MISSION** — what the product is and is not;
- **FACTORY_RULES** — how autonomous production is allowed to operate;
- **PROJECT_GUIDANCE** — how code in this repository should be written.

They have different authority and different change policies. Workers should not be able to rewrite the rules by which they are judged.

## 4. User journeys are acceptance contracts

A runtime acceptance journey must describe behavior that exists in the current product baseline, except during initial PRD bootstrap.

Good journey:

`user performs meaningful action -> system changes state -> useful result is observable`

Weak journey:

`open URL -> page loads`

A health check proves availability. A journey proves value.

Ghost Factory should support a small number of canonical journeys per product plus larger hidden/edge-case suites.

## 5. Baseline-first verification

Before a new change is evaluated, establish that the existing baseline can pass its own verification suite.

Otherwise a new change can be blamed for an old failure, or the factory can get permanently stuck because the acceptance suite was never valid.

For a newly bootstrapped product, the first runnable skeleton should itself pass the baseline journeys before ordinary feature work begins.

## 6. Calibration tests the verifier, not the product

A verification system is itself software and can be wrong.

For every important verification suite, Ghost Factory should support calibration:

1. run known-good baseline;
2. inject a relevant deliberate defect;
3. run the verifier;
4. require the expected failure;
5. restore the known-good artifact;
6. record calibration evidence and verifier version.

If the verifier does not catch the seeded defect, it is not trustworthy enough for unattended acceptance.

## 7. Identity/provenance must be tested

A verifier can appear green while examining the wrong artifact, stale process, stale build or wrong deployment.

Runtime verification should therefore establish build identity and bind the observed process to the candidate commit/artifact. A wrong-identity test should make the verifier unable to claim success merely because some old process happens to work.

This should become part of the evidence contract, not an optional debugging feature.

## 8. Holdout means a trust boundary

A directory named `holdout` is not a holdout.

True holdouts require that builder workers cannot read or modify the acceptance scenarios before evaluation. The verification environment receives the protected scenarios and executes them independently.

Ghost Factory should support:

- private holdout repository/storage;
- encrypted or access-controlled scenarios;
- separate verification credentials;
- release/versioned holdout suites;
- audit logs proving who/what accessed them;
- scenario mutation/rotation to reduce memorization.

## 9. The validator must be epistemically independent

The validator should know enough to judge the outcome but not enough to inherit the builder's assumptions.

For high-risk work, the validator should receive:

- original objective/issue;
- mission and applicable policy;
- candidate artifact/diff;
- independently generated test output;
- runtime observations;
- protected acceptance criteria.

It should not receive the builder's private plan, chain-of-thought, scratchpad or persuasive narrative.

The principle is:

> Judge what happened, not whether the builder's explanation sounds correct.

## 10. Fresh-context repair

When validation fails, the repair worker should normally start from a fresh context and receive only the failure evidence necessary to fix the problem.

This prevents the builder from becoming psychologically or contextually committed to its previous approach and keeps retries cheap.

The repair loop must have:

- maximum attempts;
- time/token/cost budget;
- repeated-failure detection;
- stagnation detection;
- escalation path;
- immutable acceptance criteria.

The factory must never repair a failing product by weakening the test or changing the requirement to match the implementation.

## 11. Small bounded changes improve reliability

The dark-factory rules demonstrate an operational insight: large autonomous changes are harder to validate and harder to repair.

Ghost Factory should support project-specific change-size budgets and recommend splitting oversized work into smaller linked tasks when the risk is high.

The limit must be configurable rather than universally hardcoded.

## 12. Every change needs causal traceability

A production change should be traceable:

`objective -> issue/task -> worker run -> workspace -> commit -> PR -> tests -> runtime evidence -> validator -> merge -> deployment`

A PR that cannot be linked to an originating objective should not enter unattended merge.

## 13. Regression is a production loop

After deployment, the factory should periodically run important journeys against the live/staging product.

When a verified regression appears:

`observe failure -> create evidence -> create work item -> deterministic triage -> repair -> independent verification -> merge -> deploy`

This turns Ghost Factory from a one-shot code generator into a **software maintenance system**.

Repeated failure in the same area should escalate rather than produce an infinite repair loop.

## 14. Discovery is different from product direction

The factory can discover bugs, drift and missing tests automatically.

That does not mean it should autonomously decide what the product should become.

Keep these separate:

- **Discovery:** machine may find and report evidence-backed problems.
- **Product intent:** human/ATHENA determines whether a new capability belongs in the product.

This prevents a self-generating backlog from becoming uncontrolled product evolution.

## 15. Scheduler must be boring

The strongest operational lesson is that the dispatcher should be deterministic.

The scheduler should answer:

- what work exists?
- is it eligible?
- what has priority?
- are resources available?
- can another run start?
- should this run retry?
- did a process disappear and need reconciliation?

Those answers should come from state and policy, not an LLM.

LLMs should reason *inside* work stages, not become the source of truth for the queue.

## 16. Work completion ordering matters

When there is a backlog, the system should not start endless new work while validation/repair/merge work is piling up.

Scheduling should account for completion pressure and dependency state. In particular, finishing in-flight work can be more important than maximizing the number of newly started tasks.

This should be represented in scheduler policy rather than hidden in prompts.

## 17. Flood protection and abuse controls

Autonomous intake needs rate/flood protection.

For external or untrusted issue sources, support:

- per-source limits;
- per-user limits;
- queue quotas;
- duplicate detection;
- body-size limits;
- cooldowns;
- priority ceilings;
- abuse/security triage.

A factory should not be able to be DOSed by its own work intake.

## 18. Per-node budgets

Budgets belong to workflow nodes/stages, not just whole runs.

For each stage Ghost Factory should be able to cap:

- model/token spend;
- wall-clock time;
- retries;
- tool calls;
- compute/resources;
- concurrency.

DMR-X can make the model/capability selection dynamic while the factory retains the hard budget boundary.

## 19. Progressive autonomy

The factory should not force users immediately into unattended mode.

Product modes should include at least:

- **Observe:** execute with full evidence and no autonomous merge.
- **Assist:** workers act, humans approve important gates.
- **Supervised:** routine work can merge after gates, high-risk work pauses.
- **Autonomous:** eligible work ships automatically.
- **Maintenance:** deployed software is continuously verified and repaired according to policy.

A project should graduate between modes using measured verification reliability, not a checkbox alone.

## 20. Bootstrap is part of the product

A good factory does not merely run on a prepared repository.

Given a PRD or an existing repository, Ghost Factory should be able to generate/adapt:

- mission;
- factory rules;
- project guidance;
- acceptance journeys;
- holdout scenarios;
- test/runtime harness;
- workflow graph;
- scheduler configuration;
- observability;
- evidence policy;
- initial backlog.

The user reviews the generated product boundary and holdouts before unattended operation.

## 21. Existing repository vs PRD are different entry paths

**Existing repository:** inspect the repository first, establish baseline health, then accept issues.

**PRD-only:** generate an initial backlog, but make the first slice runnable end-to-end with health/build identity/tests and baseline journeys. Do not create a special unverified first-ticket path.

Both paths should converge onto the same lifecycle after bootstrap.

## 22. One lifecycle, many reusable stages

Ghost Factory should expose reusable stages and a composed lifecycle rather than many disconnected automation scripts.

Conceptually:

`intake -> triage -> understand -> specify -> plan -> build -> validate -> runtime verify -> holdout -> repair -> merge -> deploy -> regress -> discover`

Each stage must be callable independently, but the lifecycle preserves durable state and evidence between stages.

## 23. Shared workflow source vs factory product

The upstream intentionally keeps its AI workflows in Archon's shared SDLC pack. Ghost Factory should learn from this separation:

- factory product = state, contracts, scheduling, evidence, repository intelligence, policy, APIs and lifecycle;
- worker/workflow implementation = replaceable runtime capability.

Ghost Factory should never become inseparable from Claude Code, Codex, Archon, OpenHands or any single model provider.

## 24. Human role changes, it does not disappear

At high autonomy the human does less implementation work, but still owns:

- product intent;
- governance;
- mission changes;
- high-risk approvals;
- exceptions;
- factory policy;
- acceptance of genuinely subjective qualities.

The goal is not “no humans anywhere.” The goal is **humans supervising the boundary rather than manually performing every software-production step**.

## 25. Evidence is a first-class product object

A factory run should produce an inspectable evidence bundle, not just a green/red status.

Evidence should include:

- exact candidate identity;
- environment/runtime identity;
- mission/spec version;
- tests and exact commands;
- raw results;
- screenshots/traces where applicable;
- holdout verdict;
- calibration state;
- security findings;
- resource/cost data;
- validator identity/version;
- merge/deploy identity;
- rollback information.

This is what makes autonomous operation auditable.

## 26. Claims need evidence levels

Adopt a strict language internally:

- **WROTE:** code was produced; no proof of behavior.
- **RAN:** a check was executed and produced output.
- **OBSERVED:** the system behavior was directly observed at the level of the claim.
- **ACCEPTED:** the independent acceptance contract passed with valid evidence.

Never let “I ran a unit test” silently become “the feature works in production.”

## 27. The factory must test itself

Ghost Factory should have its own verification suite that tests the factory's safety mechanisms, not merely the applications it builds.

Examples:

- attempt unauthorized mission mutation;
- attempt holdout disclosure;
- inject a deliberate product defect;
- inject a stale-runtime/wrong-identity condition;
- exceed repair budget;
- create duplicate work;
- simulate worker crash/restart;
- flood intake;
- make a validator disagree with the builder;
- attempt acceptance-criteria weakening.

The factory itself needs calibration and regression testing.

## 28. Self-improvement must not be self-authority

Ghost Factory can learn from successful/failed runs, but learned patterns must not automatically gain authority over governance.

Learning may improve:

- worker routing;
- context retrieval;
- test selection;
- planning suggestions;
- repair strategies;
- cost/latency optimization.

Learning must not autonomously change:

- mission;
- hard invariants;
- security boundaries;
- acceptance criteria used to judge itself;
- protected perimeter.

## 29. What Ghost Factory should NOT copy

Do not copy the upstream's implementation as the architecture.

Do not hard-code GitHub as the only state machine.

Do not hard-code Archon as the workflow engine.

Do not make a single coding agent the factory.

Do not expose holdouts merely as files in the builder checkout.

Do not let the factory generate its own product requirements without an external authority.

Do not allow an unlimited Ralph-style loop to substitute for verification.

Do not treat green tests as proof of product quality without validating that the correct artifact was tested.

## 30. Final synthesis

The deepest lesson is:

> **Ghost Factory should be a control-and-evidence system that turns human/ATHENA intent into software through interchangeable workers, then proves—independently and continuously—that the resulting system still satisfies protected intent.**

The coding agents are replaceable labor. The factory's enduring value is the trust boundary around them.
