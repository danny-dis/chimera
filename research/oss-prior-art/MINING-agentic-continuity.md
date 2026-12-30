# Mining — Governed Self-Model Cluster

Repos: mojomast/becomussy · slhleosun/EvoClaw · mohsinsheikhani/governed-agent-memory
Mined from actual source (ORM models, validators, DDL), not READMEs.

---

## becomussy — governed self-development (3★, no license, FastAPI/Postgres/pgvector)

**MOAT:** The only repo with a **versioned self-model + structured semantic diff engine**. Compares four facets (descriptive, aspirational, constrained, relational) field-by-field and emits *typed* diff items — not text diffs but semantic category labels.

**Reusable spec — SelfModelVersion:**
```
id UUID · version_number int · timestamp · authoring_process text
confidence_level text · approval_state text
diff_from_prior_json JSONB · evidence_links_json JSONB
descriptive_json / aspirational_json / constrained_json / relational_json  JSONB
```
**SelfModelSectionSchema fields** (all `list[str]`): stable_traits, current_aims, recurring_strengths, recurring_failure_modes, attention_patterns, memory_tendencies, preferred_working_styles, identity_narratives, key_tensions, value_hypotheses, capability_boundaries, open_development_questions

**DiffCategoryEnum:** `added_theme · removed_theme · strengthened_tendency · weakened_tendency · contradiction_detected · evidence_added · boundary_changed · aim_reprioritized`

**RevisionProposal:** revision_type · target_entity_type · target_entity_id · **stage** (observation→approval→adoption→closed→evidence_collection) · **risk_class** (low/medium/high) · **policy_result** (auto_approve/approval_required) · proposed_diff_json · approval_state (pending/approved/rejected/**deferred**) · monitoring_plan_json

**Risk classification (keyword-based):**
- `_HIGH_RISK_KEYWORDS = {constrained, constraint, value, values, boundary}`
- `_DESCRIPTIVE_KEYWORDS = {descriptive, description, trait, tendency}`

**PolicyRule:** revision_type · risk_class · policy · allowed_actors · requires_evidence_count · requires_simulation
**FreezeControlRequest:** freeze_type (**self_model | promotions | all_revisions**) · reason · enabled
**MemoryItem:** memory_type (episodic|semantic|autobiographical|working|relational) · importance_score Numeric(5,2) · salience_score · confidence_level (low|medium|high) · status · approval_state · source_kind · source_ref · provenance_json
**MemoryLink:** link_type (**supports|contradicts|elaborates|related**) · weight
**AuditEvent:** actor · actor_type · event_type · entity_type · entity_id · **before_json / after_json** · rationale · provenance_json · **immutable bool**
**ApprovalDecision:** revision_proposal_id · decision (approved|rejected|deferred) · decided_by · decided_at · notes

**Special mechanisms:**
- Diff engine — set-based per-field comparison across 4 sections → typed `SelfModelDiffItem{category, section, item, prior_value, new_value, evidence_links}`
- Risk → policy → auto_approve|approval_required
- Governance stage machine with immutable ApprovalDecision rows
- **Emergency freeze** — 3 boolean toggles checked before any revision
- `POST /memory/{id}/reinforce` bumps salience; `POST /memory/{id}/contradict` creates `link_type=contradicts`
- **Resume bundle** — `GET /continuity/resume` compiles threads+projects+commitments+current self-model into a session-start snapshot

**Gap:** no immutable sections; no temporal validity; no write-time poisoning defense.

---

## EvoClaw — structured soul evolution (86★, MIT, Python stdlib + JSON schemas)

**MOAT:** A **3-level governance ladder the agent cannot escalate itself**, plus **8 programmatic validators** enforcing structural integrity at every pipeline step — schema, CORE immutability, provenance chains, workspace boundaries — *in code, not by prompting*.

**Pipeline:** Experience → Classification → Memory → Reflection → Proposal → Governance → SOUL Update → Log

**Reusable spec — SOUL.md bullet format:** `- Content [CORE]` or `- Content [MUTABLE]` (tag at END of line). Required sections: `## Personality · ## Philosophy · ## Boundaries · ## Continuity`

**ID conventions (typed, sortable, auditable):**
- `EXP-YYYYMMDD-NNNN` experience · `SIG-YYYYMMDD-NNNN` significant memory · `REF-YYYYMMDD-NNN` reflection · `PROP-YYYYMMDD-NNN` proposal · `CHG-YYYYMMDD-NNN` change log

**Experience:** id · timestamp ISO-8601 · source (conversation|moltbook|x|heartbeat|other) · content · **significance (routine|notable|pivotal)** · significance_reason · reflected bool
**Reflection:** type (routine_batch|notable_batch|pivotal_immediate) · experience_ids[] · summary · insights[] · soul_relevance · **proposal_decision {should_propose, triggers_fired (gap|drift|contradiction|growth|refinement), reasoning}** · proposals[]
**Proposal:** target_section · target_subsection · change_type (add|modify|remove) · current_content · proposed_content · **tag ([CORE]|[MUTABLE])** · reason · experience_ids[] · status (pending|approved|applied|rejected) · resolved_by (auto|human|null)
**Change log:** proposal_id · reflection_id · experience_ids[] · section · subsection · change_type · before · after · **governance_level** · resolved_by
**Config:** `governance.level (autonomous|supervised|gated)` · `reflection.routine_batch_size=20` · `reflection.notable_batch_size=2` · `reflection.pivotal_immediate=true` · `reflection.min_interval_minutes=5` · interests.keywords[] · sources.{conversation,moltbook,x}.{enabled,api_key_env,poll_interval_minutes}

**Governance ladder:** autonomous (MUTABLE auto-apply, CORE protected) · supervised (apply + human reviews next session) · gated (nothing changes without explicit approval). **Agent cannot escalate its own level.**

**Special mechanisms (all validators):**
- `validate_soul.py --snapshot save/check` — compares [CORE] bullets before/after; removed/modified CORE = **CRITICAL** violation, new CORE = WARNING
- `check_workspace.py` — verifies SKILL.md + config.json + SOUL.md with tags exist before any run (prevents cross-agent contamination)
- `check_pipeline_ran.py` — verifies files were **actually written to disk**, not just reflected in context — catches the #1 failure mode of agent self-reflection
- `validate_proposal.py` — checks `current_content` in a proposal matches the actual bullet before apply (prevents stale edits)
- `validate_state.py` — reconciles state counters against actual file counts on disk

**Gap:** no temporal validity; no write-time poisoning defense; no versioned self-model.

---

## governed-agent-memory — governed memory layer (2★, no license, Zep+Postgres+OpenAI Agents SDK)

**MOAT:** The only repo with a **write-time poisoning defense**. `DealFact.status` + source trust key means a buyer-sourced high-stakes claim is marked `claimed_unverified` and **never promoted to actionable** — poison caught at write time, not read time.

**Reusable spec — DealFact:**
```
account_id str ('tenant::account') · attribute str · value str
status (firm | hedge | under_review | claimed_unverified)
confidence float 0..1 · source (seller | buyer_direct | buyer_forwarded)
valid_from date · invalid_at date|None · reason str|None · provenance str|None

is_current    = invalid_at is None
is_actionable = is_current AND status == 'firm'
```
**ATTRIBUTES** = {intent, champion, economic_buyer, authority, budget_status, budget_amount, timeline, competitor, stage, price_sensitivity, tier_scope, discount_terms}

**Two-table model (the temporal-validity core):**
- `deal_facts` — **append-only**, invalid_at always null (every extracted fact, forever)
- `deal_facts_resolved` — resolution-pass output; superseded rows get `invalid_at` set, current rows `invalid_at=null`
- `fetch_facts_asof(account_id, asof)` → rows live on a date
- Resolution constants: `FIRM = 0.9 · RESTORED = 0.85 · REVIEW = 0.4`
- Relation enum: **restate · replace · qualify**

**Erasure:** `erasures(id, account_id, subject, request_id, erased_at, UNIQUE(account_id, subject))`; `REDACTED = '[erased]'`
**Authority:** `Principals: token → {seller_id, name, tenant_id, deals[]}`; `open_deal(token, deal) → (Principal, account_id) | AccessDenied`

**Special mechanisms:**
- **Contradiction resolution split**: LLM judges restate/replace/qualify (fuzzy); Python applies deterministic rules on status+confidence (restate refreshes value; qualify moves firm↔under_review; replace closes old + opens new)
- Write-time poisoning defense: untrusted source + high-stakes attribute → `claimed_unverified`, never actionable; `guarded_insert` consults erasure tombstone before writing
- **Erasure cascade**: tombstone first (blocks re-ingest) → delete from both tables → redact reason free text → delete Zep edges (drops embeddings); idempotent
- **Semantic isolation**: consolidation is account-blind, so the guard is scoping candidates to one account_id *before* merge — proven by `test_isolation_semantic.py` (leak before guard, clean after)
- **Token-scoped authority**: scope bound from verified token *before* agent construction; no tool accepts an account id param; forged id in prompt text is inert

**Gap:** no governance workflow / human approval; no immutable/mutable sections; no self-model versioning.

---

## Cross-repo takeaway

Each solves one slice of the same problem — **nobody has all three**:

| Need | Best source |
|---|---|
| Governed self-model updates w/ human approval | **becomussy** (RevisionProposal + ApprovalDecision + stage machine) |
| Immutable vs mutable identity sections | **EvoClaw** ([CORE]/[MUTABLE] + snapshot tamper detection) |
| Contradiction resolution w/ temporal validity | **governed-agent-memory** (DealFact + two-table + as-of) |
| Write-time poisoning defense | **governed-agent-memory** (claimed_unverified + source trust) |
| Versioned self-model w/ semantic diffing | **becomussy** (SelfModelVersion + DiffCategoryEnum) |

DANNY currently has: the *idea* of the boundary + a version counter. It lacks all five concrete mechanisms above. This cluster is the direct implementation blueprint.
