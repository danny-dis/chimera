# PRIOR-ART-MINING — DANNY / ZOEY

Deep mine of 23 OSS projects against DANNY (digital self-model) and ZOEY (persistent companion).
Compiled 2026-10-07. Mined from **actual source** (ORM models, validators, DDL, module docstrings) — not READMEs.

**Files in this directory:**
- `REGISTRY.md` — the ranked list (5 tiers) + search queries that worked
- `readmes/` — 23 fetched READMEs
- `MINING-agentic-continuity.md` — becomussy · EvoClaw · governed-agent-memory
- `MINING-memory-os.md` — agidb · CSM/AgentBook · dudulove-memory
- `MINING-companion-runtime.md` — Psycheros · EloPhanto · Miru
- `MINING-security-and-drift.md` — aegis · meridian · anima · soul.py · Adam · ContextEcho
- `MINING-governance.md` — aegis/meridian/harness-pack/Birkin/ATF/permission-protocol
- `MINING-identity-format.md` — soulspec · soul-spec (the SOUL.md file-format standard)
- `MINING-research-literature.md` — **the papers: TMA-NM separation theorem, MemPoison, SMSR, FARMA, ContextEcho** ← changes the verdict
- `MINING-deep-algorithms.md` — **source-level: real algorithms from 13 fetched files, claims vs code**
- `SOUND-ARCHITECTURE-SPEC.md` — **the synthesized design DANNY/ZOEY should implement**
- `src/` — 13 fetched source files (the evidence behind the deep-algorithms pass)

---

## 1. The MOAT table — one line per project

| Project | ★ | License | The one thing nobody else has |
|---|---|---|---|
| **becomussy** | 3 | none | Versioned self-model + **typed semantic diff engine** (8 DiffCategories across 4 facets) |
| **EvoClaw** | 86 | MIT | **3-level governance ladder the agent can't self-escalate** + 8 programmatic validators incl. `[CORE]` snapshot tamper detection |
| **governed-agent-memory** | 2 | none | **Write-time poisoning defense**: `claimed_unverified` + source trust → never promoted to actionable |
| **agidb** | 6 | Apache-2.0 | **8192-bit hyperdimensional content-addressable recall** — POPCOUNT, zero network calls, deterministic |
| **CSM / AgentBook** | 44 | MIT | **Cold-start recovery pipeline**: append-only ledger → rolling summaries → turn-1 frontpage injection |
| **dudulove-memory** | 27 | MIT | **Resident identity model** — fixed ID + token auth; identity survives client/model/interface change |
| **Psycheros** | 39 | MPL-2.0 | **`entity-core` MCP server** — canonical self lives outside the runtime; one entity, many front-ends |
| **EloPhanto** | 106 | PolyForm-NC | Self-model that changes as it runs (ego/affect) + layered gateway/executor authority + trust gate |
| **Miru** | 173 | Apache-2.0 | **`soul.md` single source of truth** + immutable user-identity ground-truth store |
| **aegis** | 5 | Apache-2.0 | **3-layer tamper-evident chain** (DB trigger + 16-shard chain + public S3 Merkle mirror) |
| **meridian** | 1 | MIT | **Benchmarked memory-poisoning defense** (100%→0% / 35 vectors / 0 FP) + signed provenance |
| **anima** | 6 | MIT | **`stillMe()` drift gate** — weighted drift score computed before any identity change |
| **soul.py** | 62 | MIT | **RAG+RLM query router** + arXiv 2604.09588 multi-anchor identity |
| **Adam** | 46 | MIT | Token-depth **coherence monitor** (50/70/85%) + re-anchor injection before compaction damage |
| **ContextEcho** | 17 | Apache-2.0 | **Behavioral persona-drift benchmark**: 25 probes + 0-3 rubric + A-anchor mitigation |
| **harness-pack** | — | Apache-2.0 | **Constitution hash pinned into every receipt** + HALT kill-switch that walks up the dir tree |
| **Birkin** | — | ? | **Offline-verifiable run package** — 9 checks → AUTHENTIC/TAMPERED, no server needed |
| **ATF (CSA)** | 77 | CC BY 4.0 | 4-level maturity model **with explicit demotion** on critical incident |
| **permission-protocol** | 9 | CC BY 4.0 | Authority-receipt spec: **"no receipt → no execution"** |
| **soulspec** | — | Apache-2.0 | **SoulScan** — 53 automated identity-safety checks |
| **soul-spec** | 13 | MIT | Identity as the **4th layer** of the agent stack (NIST NCCoE candidate) |

---

## 2. Reusable specs — the index

Copy-paste-ready artifacts, by problem:

**Governed state change**
- `RevisionProposal` + `ApprovalDecision` + stage machine (observation→approval→adoption→closed) — becomussy
- Risk classification by keyword set → `auto_approve | approval_required` — becomussy
- `[CORE]`/`[MUTABLE]` bullet tags + snapshot tamper detection — EvoClaw
- Governance ladder (autonomous/supervised/gated), no self-escalation — EvoClaw
- Emergency freeze toggles (self_model/promotions/all_revisions) — becomussy

**Memory**
- 7-floor taxonomy + bi-temporal `TimeRange{start, end}` + `superseded_by` — agidb
- 12-type `memory_type` CHECK constraint — CSM
- 25-event ledger + rolling summaries (50 events / 20k chars) + frontpage injection — CSM
- `belief_knowledge_store` (stance/confidence/uncertainty/status + promotion) — CSM
- 4-board taxonomy (world/private/pulse/ops) + lifecycle states — dudulove
- `LearningEvent` closed enum (12 variants) + `what_did_i_learn(since)` — agidb
- Tiered confidence cascade (Exact→Lexical→Similarity→Semantic→Gist→NN) — agidb
- `revise_confidence`: `step = 0.15*(1-2c(1-c))`, clamp [0.01,0.99] — agidb
- Non-destructive unlearn: tombstone + 30d restore + self-vector XOR — agidb
- Recall Ledger: cooldown 60s / sticky 120s / ttl 30min — dudulove
- `MemoryAdmissionService`: validate→dedup(normalizedHash)→mutate + rejection records — dudulove

**Identity**
- `stillMe()` drift weights + 0.6 threshold + identity-changelog — anima
- Lifeboat NOW.md (<200 lines, every 2 actions) — anima
- Multi-anchor decomposition (SOUL/identity/opinions/relationships) — anima + soul.py
- Resident model `{id, label, recallProfile, readAccess{mode, residentIds}}` — dudulove
- SOUL.md YAML frontmatter schema incl. `memory_mode: stateless|session|persistent` — soul-spec
- Soul package layout (soul.json/SOUL.md/IDENTITY.md/AGENTS.md/USER.md) — soulspec

**Security / audit**
- AEVF: `event_hash = sha256(prev_hash + canonical_default_json({...6 fields}))`, Merkle, daily signed root — aegis
- DB trigger `deny_audit_log_mutation` (SQLSTATE P0001) — aegis
- Two canonical JSON forms (compact for sigs, spaced for hashes) — aegis
- 2-tier poisoning screen: standing directive + untrusted provenance → quarantine — meridian
- Signed provenance: HMAC over `(agentId, baseSource, sha256(content))` — meridian
- Imperative-mood gating (command vs fact) — meridian
- Hash-chained receipts + RFC 8785 JCS canonicalization — harness-pack / LandoArtisen
- Authority receipt: who/what/when/why/outcome; **no receipt → no execution** — permission-protocol
- Fail-closed cascade: deny by default; "no path throws its way to an ALLOW" — LandoArtisen
- `HardenedReviewer`: N samples, quorum + self-agreement, cosmetic perturbations — LandoArtisen
- HALT kill-switch: walk up dir tree from tool cwd + project dir — harness-pack

**Drift / eval**
- 25-probe identity suite (I/O/E/P/R/C) + 0-3 rubric + snapshot-then-probe fork — ContextEcho
- A-anchor: ~110-token anchor turn restores register, persists 20+ turns — ContextEcho
- Token-depth thresholds 50/70/85% + reanchor_pending.json — Adam
- LoCoMo methodology (1,986 Q, per-category) — soul.py

---

## 3. What to steal for DANNY — prioritized

DANNY today: two state domains + a version counter + red lines + plain-JSON receipts. It has the *idea*; it lacks the mechanisms.

1. **becomussy's `SelfModelVersion` + `DiffCategoryEnum` diff engine** → give `self-model.ts` real semantic versioning. Highest-value single steal.
2. **EvoClaw's `[CORE]`/`[MUTABLE]` + snapshot tamper check** → encode immutability directly in the self-model; a removed CORE bullet = CRITICAL violation.
3. **EvoClaw's governance ladder + no-self-escalation** → makes the autonomy level tamper-proof.
4. **anima's `stillMe()`** → gate self-model writes: drift > 0.6 reroutes the change to memory instead of identity.
5. **governed-agent-memory's `claimed_unverified` + source trust** → write-time poisoning defense on `internal-state` hypotheses before they can reach the boundary.
6. **aegis AEVF** → upgrade `receipts.ts` to a hash-chained, Merkle-anchored, offline-verifiable receipt log.
7. **meridian's enforced abstention + 2-tier screen** → harden `persona.ts` abstention and injection containment.
8. **LandoArtisen fail-closed + `HardenedReviewer` + fuzz test** → prove the guard never ALLOWs under malformed input.
9. **ATF demotion** → add the descending half of the autonomy ladder.
10. **permission-protocol per-gate timeout fallback** → declare default-deny per gate, not globally.

## 4. What to steal for ZOEY — prioritized

1. **Psycheros `entity-core`** → identity as a separate MCP service; one entity across DMR-X models and ATHENA workers.
2. **dudulove degraded mode** → a working implementation of "degraded memory mode" (keyword search with no model; outage never deletes data).
3. **dudulove Resident model** → fixed identity ID + token auth; memory ownership survives client/model/interface change.
4. **soul.py multi-anchor (arXiv 2604.09588)** → the academic backing for "identity survives partial memory failure."
5. **ContextEcho A-anchor** → a ~110-token anchor turn as the cheap identity-recovery primitive after drift/compaction.
6. **CSM cold-start frontpage** → turn-1 state injection so ZOEY re-enters coherently.
7. **agidb bi-temporal + non-destructive unlearn** → NOESIS-shaped store with "as-of" queries and honest erasure.
8. **soulspec `memory_mode` declaration** → identity core declares its continuity contract.

---

## 5. What is *still* unclaimed (the honest verdict)

Earlier I claimed the Self-Model Boundary was novel. **It isn't** — three independent repos built the mechanism (becomussy, EvoClaw, governed-agent-memory). Corrected.

After the full dig, genuinely unclaimed:

1. **Degraded-memory mode with an append-only offline reconciliation queue.** dudulove ships degraded *search*; soul.py's paper names the principle; **nobody ships the offline event log + reconciliation-on-recovery**. ZOEY's exact thesis remains unbuilt.
2. **Evidence-grounded abstention as architecture.** meridian's block-severity withholding is the closest precedent, but it's a safety check, not "refuse to speak in the owner's voice because the evidence is thin." Still novel.
3. **The six-way ecosystem decomposition** (identity / companion / orchestration / memory / routing / substrate as separate cooperating services). Nobody splits it that way — Psycheros gets 2 of the 6.
4. **The combination**: governed self-model boundary + companion relationship + ecosystem decomposition, in one design. Each piece exists; the assembly doesn't.

---

## 6. The convergent standards (adopt or deliberately diverge)

- **Authority receipt** — 4 projects reinvented it. Spec it in DANNY's terms and cite the standard.
- **SOUL.md identity file** — two competing specs (soulspec / soul-spec), one is a NIST NCCoE candidate. If identity should be portable, emit a compatible file.
- **Hash-chained + Merkle + offline verify** — the settled audit design (aegis, Birkin, harness-pack, LandoArtisen all converge).
- **Fail-closed + deny-by-default** — the settled guard design.

## 7. Maturity reality check

Most of this is **1–170★ single-author work, unproven**. Read for *mechanism*, not dependency.
- **Solid, real, testable:** CSM (1500+ tests), agidb (shipped Rust crates), aegis (29MB, ADRs, test reports), meridian (benchmark), ContextEcho (arXiv + dataset), harness-pack (fixture-per-claim).
- **Real but small:** becomussy, EvoClaw, governed-agent-memory, anima, soul.py, dudulove, Miru, Psycheros.
- **Marketing-heavy — verify before trusting:** Adam ("quantum-verified emergent values" = whitepaper only).
- **License traps:** EloPhanto (PolyForm-NC), LandoArtisen (PolyForm-NC), aegis/Birkin (check per-repo).
