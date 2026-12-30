# Mining — Memory-OS Cluster

Repos: rohansx/agidb · NovasPlace/CSM (AgentBook) · VITASID57/dudulove-memory
Mined from actual source.

---

## rohansx/agidb — cognitive substrate DB (6★, Apache-2.0, Rust, pre-alpha)

**MOAT:** **Content-addressable storage via 8192-bit hyperdimensional signatures.** Memories are binary fingerprints; retrieval is POPCOUNT bit-overlap counting (hamming similarity / phi coefficient) — no query parsing, no embedding API calls, **zero network calls in the read path**, deterministic math, no hallucination at retrieval time.

**Memory type taxonomy — 7 floors:**
1. **Sensory buffer** — surprise-gated ring of raw text frames. `SURPRISE_PROMOTION_THRESHOLD = 0.4`, `DEFAULT_SENSORY_CAPACITY = 1000`
2. **Working memory** — planned, not shipped
3. **Episodic** — `Episode` with bi-temporal fields
4. **Semantic** — `SemanticAtom` consolidated from episode clusters
5. **Procedural** — `Procedure`/`ProcedureStep` defined, retrieval planned
6. **Goals + beliefs** — `Goal` w/ `GoalState` state machine; `Belief` w/ graded confidence + append-only `revision_log`
7. **Self-model** — `LearningEvent` audit log + `SelfVectorSnapshot` history

**Bi-temporal model (directly portable):**
```
TimeRange { start: DateTime<Utc>, end: Option<DateTime<Utc>> }   // end=None → currently valid
Episode.valid_time   // when true in the world
Episode.t_tx_start   // when learned
Episode.superseded_by: Option<EpisodeId>   // NON-DESTRUCTIVE supersession
Belief.t_valid_start / t_valid_end / t_tx_start
```
Methods: `contains()`, `overlaps_window()`

**Confidence — tiered recall cascade (never returns empty; each tier has an explicit band):**
| Tier | Range | Mechanism |
|---|---|---|
| Exact | 1.0 | exact match |
| Lexical | [0.55, 0.95] | IDF-weighted posting-list intersection, normalized vs achievable IDF mass |
| Similarity | [0.6, 0.95] | phi-corrected HDC (`TIER_B_PHI_FLOOR = 0.06`, `TIER_B_PHI_HI = 0.30`) |
| Semantic | [0.4, 0.7] | Charikar-projected static embedder |
| Gist | [0.3, 0.6] | raw hamming (`TIER_C_SIM_FLOOR = 0.55`) |
| NearestNeighbor | ≤0.3 | fallback |

**Belief revision math:**
```
revise_confidence(current, supports):  EVIDENCE_STEP = 0.15, WITHDRAWAL_THRESHOLD = 0.5
step = 0.15 * (1 - 2*c*(1-c))          // Bayesian-style, clamped [0.01, 0.99]
```
**Append-only ledger — `LearningEvent` closed enum (12 variants):** EpisodeStored · GoalSet · GoalStateChanged · BeliefAsserted · BeliefRevised · BeliefWithdrawn · SemanticAtomFormed · ContradictionDetected · ConsolidationRun · Unlearned · SelfVectorUpdated. Table `LEARNING_EVENTS`, monotonic id, `what_did_i_learn(since)` query.

**Special mechanisms:**
- Goal-biased retrieval: active goals' HDC signatures up-weight episode matches via `goal_bias_weight * max_goal_sim * (1 - confidence)`
- Recency rerank: `exp(-|valid_time.start - anchor| / half_life)`, default 7-day half-life
- **Non-destructive unlearn**: cascading tombstone + 30-day restore window + self-vector XOR subtraction + permanent audit event
- Sleep-like consolidation: greedy clustering at 95% hamming similarity → semantic atoms with provenance back to source episodes; contradiction detection via (subject, predicate) supersession
- **Self-vector**: EMA-updated 8192-bit HV representing "what kind of agent am I"; subtracted on unlearn
- Sensory surprise gating: `1 - max_similarity(gist(text), gists of recent 64 episodes)` → promote at ≥ 0.4
- `Provenance` struct (source/session_id/trace_id/metadata) on every memory

---

## NovasPlace/CSM (AgentBook) — version control for agent work (44★, MIT, TS, 1500+ tests)

**MOAT:** **AgentBook operational continuity** — append-only project event journal → bounded rolling summaries → authoritative current-state projection → `AGENTBOOK_STATE.md` frontpage injected at turn-1 *before any plugin hook runs*. Complete cold-start recovery pipeline.

**Memory type taxonomy — `memory_type` CHECK constraint (12):**
`conversation · workspace · repo · preference · lesson · episodic · procedural · concept · code · config · error · self_continuity`

**Belief knowledge store:**
```
belief_kind (preference|opinion|worldview) · subject · claim
stance (supports|opposes|neutral) · confidence 0-1 · uncertainty 0-1
evidence_refs JSONB · contradicted_count · last_reinforced_at
status (candidate | promoted | rejected | stale)
UNIQUE(belief_kind, subject, claim)
```

**AgentBook event ledger — 25 event types:**
session_start · session_end · file_read · file_created · file_modified · file_deleted · command_run · command_result · decision · user_correction · failed_approach · test_run · verification_evidence · commit · branch_change · goal_set · goal_achieved · rule_activated · rule_deactivated · blocker_identified · blocker_resolved · csm_recall · csm_injection · milestone · note
Fields: eventId · projectId · sessionId · eventType · timestamp · actor · summary · evidenceRefs · files · command · result · environment · metadata · status (active|superseded|resolved)

**Rolling summaries:** `AgentBookSummary{fromEventId, toEventId, eventCount, summary, openQuestions, decisions, failures, nextSteps, sourceHash}`
Thresholds: **`SUMMARY_THRESHOLD_EVENTS = 50`**, **`SUMMARY_THRESHOLD_CHARS = 20000`**

**Current state projection:** `AgentBookCurrentState{activeGoal, currentPhase, latestSummaryId, recentChanges, blockers, nextSteps, rulesVersion, eventCount, sessionCount}`

**Checkpoints:** checkpoint_id UUID · session_id · project_id · summary_markdown · summary_tokens · input_tokens_estimate · source_refs · compacted_refs · files_mentioned · tests_mentioned · risks · **is_active unique partial index** · **supersedes_checkpoint_id** lineage

**Special mechanisms:**
- Turn-1 frontpage injection via `opencode.json` instructions array (before plugin hooks)
- **Memory quality scoring** — deterministic 10-feature heuristic (title, source, project, type, embedding, importance, confidence, recency, retrieval, length), versioned
- **Provenance audit** — 6 required fields: source_kind · evidence_strength · source_session_id · source_agent_id · source_model_id · source_surface, with gap reporting + unknown-model detection
- Non-destructive merge/supersede via `superseded_by` FK + archive metadata (nothing silently deleted)
- Hybrid search: vector + full-text + entity boost + recency, reciprocal rank fusion + content dedup
- Context governor: token-bucket pressure analysis, compaction with audit telemetry, context cache manifest, selective fetch, causal stitching

---

## VITASID57/dudulove-memory — identity-continuity memory (27★, MIT, Node.js, local-first)

**MOAT:** **Resident identity model.** Identity is separate from memory and survives client/model/interface changes via a fixed Resident ID + token-based server-side auth. A Resident can be renamed, switch clients, or switch models without changing memory ownership. Multiple Residents share `world` facts while keeping `private` experiences isolated.

**4-board taxonomy:**
- `world` — shared facts (layer=world, lifecycle=active, visibility=work)
- `private` — per-Resident (layer=private, lifecycle=active, visibility=private, requiresOwner)
- `pulse` — daily fragments (layer=pulse, lifecycle=inbox, visibility=private)
- `ops` — engineering (layer=ops, lifecycle=active, visibility=work)

**TYPES:** template · boundary · identity · relationship · preference · emotion · project · tool · reflection · creative · event · misc
**LIFECYCLE:** `inbox · active · core · archived · rejected · open_loop`
**IDENTITY ROLES:** shared_reality · identity · relationship · self_digest · social_boundary
**CONTEXT LANES:** identity · association · evidence · ops · pulse · activity
**MODES:** awakening · chat · work · task · social · maintenance
**RECALL PROFILES:** companion · work

**Resident model:**
```
{ id, label, recallProfile, readAccess: { mode: 'self'|'selected'|'all', residentIds: [] } }
token: crypto.randomBytes(32).toString('base64url'), timingSafeEqual comparison
```

**Provenance trust (3 levels):** `verified` (server-resolved) · `server-attested` (grant-based) · `unverified` (caller metadata)
**Authority:** memory-resolver · conversation-resolver · server-adapter · controlled-maintenance · caller-metadata
**sourceRefs:** {kind (memory|conversation|legacy-memory), id, messageId, source, createdAt, board, type}

**Special mechanisms:**
- `MemoryAdmissionService` — validate (classify+provenance+scope) → dedup (`normalizedHash`) → mutate, with **rejection records in journal** so rejected content cannot be re-admitted by background organization
- **Recall Ledger** — per-session cooldown + sticky: `ttlMs=30min · cooldownMs=60s · maxSessions=500`; per-session `lastSurfacedTurn · surfacedCount · stickyUntil · cooldownUntil · topicKey` → reduces mechanical repetition
- **Source authority**: `cleanRefs()` **strips trust flags from client input** — trust is server-verified only, never accepted from serialized payloads; `issueGrant()` for server-side attestation
- **Evidence lane**: resolves sourceRefs to verified raw-text excerpts; **associations don't establish historical facts**
- **Degraded mode**: keyword search works with no model service; semantic search optional — model outage does not delete original data

---

## Cross-repo takeaway

| Need | Best source |
|---|---|
| Canonical memory OS type taxonomy | **agidb** (7 floors + typed state machines) or **CSM** (12 types + CHECK constraint) |
| Append-only ledger + rolling summaries + cold-start injection | **CSM** (AgentBook pipeline, thresholds 50/20k) |
| Identity separate from memory, survives model/client change | **dudulove** (Resident + token auth + readAccess) |
| Provenance + confidence on every recalled memory | **dudulove** (3-level trust, cleanRefs) + **agidb** (tier bands) |
| Non-destructive unlearn / erasure | **agidb** (tombstone + 30d restore + self-vector subtraction) |
| Bi-temporal validity | **agidb** (TimeRange + superseded_by) |
| Anti-repetition recall | **dudulove** (Recall Ledger cooldown/sticky) |
| Degraded-mode memory | **dudulove** (keyword-without-model) |

**Direct hit for ZOEY:** dudulove's **degraded mode** (keyword search with no model; semantic optional; outage never deletes data) is a working implementation of ZOEY's "degraded memory mode" thesis.
