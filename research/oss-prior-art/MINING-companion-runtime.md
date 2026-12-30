# Mining — Companion Runtime Cluster

Repos: PsycherosAI/Psycheros · elophanto/EloPhanto · kiyotakali/Miru
(task-3 miner timed out; recovered from its live transcript — it had read real source files.)

---

## elophanto/EloPhanto — autonomous agent w/ changing self-model (106★, PolyForm-NC, Python)

**MOAT:** A self-model that **actually changes as it runs** (ego/affect/identity grounded in Higgins' self-discrepancy theory + PAD/OCC affect models), combined with a hard stop-before-irreversible gate. **License is noncommercial** — read for mechanism only.

**Verified source modules (read from the repo):**
- `core/autonomous_mind.py` — **purpose-driven background thinking loop.** Runs as an asyncio task between user interactions. Every wakeup cycle: *evaluate priority stack → execute highest-value action → update scratchpad → schedule next wakeup.* Pauses between cycles.
- `core/trust_gate.py` — **refuses live outreach in `learning` state.** ABE Phase 9. The substrate enables real external communication (email, prospect outreach, X posts); without the gate the agent can spam. Gate keys off an explicit agent lifecycle state.
- `core/authority.py` — **authority tier system for multi-user access control.** Resolves *who can do what* from verified platform user IDs. **Authority is enforced at the gateway level BEFORE the permission system (executor) — they are layered, not competing.**
- `core/loop_detection.py` — stop a run that started repeating itself. "An agent stuck in a loop is not idle: it is spending money and wall-clock re-reading the same file, re-running the same failing command, or calling the same endpoint that keeps 404ing."
- `core/memory.py` — `WorkingMemory` (in-session context chunks) + `MemoryManager` (persistent task memory in DB); semantic search when an `EmbeddingClient` is injected
- `core/reflector.py` — post-action reflection; real completion-decision embedded in the planning LLM call

**Reusable ideas:**
1. **Two-layer authority**: gateway-level (identity/access) vs executor-level (permissions). Layered, not merged. Directly maps to DANNY's scope-guard vs persona separation.
2. **Lifecycle-gated capability**: a capability (outreach) is disabled until the agent reaches a state (`productized`). Prevents premature real-world action.
3. **Autonomous mind as a priority stack + scratchpad**, not a free-running loop — bounded, resumable, schedulable.
4. **Loop detection as a first-class budget guard** — repetition = spend, so detect and stop.

---

## kiyotakali/Miru — self-hosted desktop companion (173★, Apache-2.0, Python + Tauri)

**MOAT:** **`soul.md` as the single source of truth for character** *and* a separate **authoritative user-identity store treated as immutable ground truth** — the cleanest two-store split found in a shipping companion.

**Verified source modules:**
- `character.py` — **"parses soul.md as single source of truth."** Usage: `get_config()` → `cfg.name`, `cfg.user_address`, `cfg.hint("archetype")`. One file defines who the companion is; everything reads from it.
- `user_model.py` / identity store — **"Authoritative identity store for the user. This is the ground truth layer of the memory system. Anything written here comes directly from the user (onboarding answers, settings page edits) and is treated as immutable fact by every downstream consumer."** ← This is DANNY's persistent self-model, verbatim in intent.
- `memory.py` — filesystem memory: markdown files under `data/memory/`, organized into topic directories, with an **always-loaded `index.md` (<200 lines)** mapping all files.
- `attention_engine.py` — **"Miru's continuous inner presence."** Replaces CareEngine. Observes, thinks, and decides *whether Miru should speak*: receives signals → evaluates → decides. This is proactive-but-permissioned behavior as a dedicated component.
- `scheduler.py` — APScheduler wrapper with **SQLite persistence**; schedules restored on restart.
- `curator.py` — identity cascade write path (onboarding/settings → slots/self/identity)

**Reusable ideas:**
1. **Two-store split**: `soul.md` (companion identity, single source of truth) vs user-identity store (ground truth, immutable, user-authored only). Exactly DANNY's self-model vs internal-state boundary — and Miru enforces "immutable fact by every downstream consumer."
2. **Always-loaded index (<200 lines)** mapping a topic-directory memory tree — a cheap, bounded context anchor (same idea as Anima's L1 and CSM's frontpage).
3. **Attention engine as a separate decision component**: "should I speak?" is its own module, not scattered logic.
4. **Scheduler state persisted to SQLite** and restored on restart — continuity across process death.

---

## PsycherosAI/Psycheros — companion harness, entity-core MCP (39★, MPL-2.0, Deno)

**MOAT:** **The entity's canonical self lives in a separate MCP server (`entity-core`)** so the same identity persists across multiple front-ends (web harness, SillyTavern, Claude Code, OpenWebUI) while staying coherent. Multi-surface identity binding, implemented.

**Verified structure:**
- `entity-core` — centralized self MCP server; can be used **without** Psycheros. Holds `FileStore` + `GraphStore`.
- `memory` MCP tools — "All tools operate from **my first-person perspective**." (identity framing baked into the tool layer)
- 4-layer memory summarizing day → week → month → year
- knowledge graph of people and places encountered; RAG over memories
- **Pulse** — autonomous prompting system
- entity-loom — side app to import chats and extract memories from other platforms
- `PHILOSOPHY.md` present in repo root

**Reusable ideas:**
1. **Identity as a service (MCP), not a property of the runtime.** Any front-end connects to the same entity-core → same self. This is ZOEY's "one interface, many workers" and "identity outside the runtime," implemented as an MCP server.
2. **Memory tiering with rollup cadence** (day→week→month→year) — bounded context at every zoom level.
3. **First-person tool perspective** — the tool layer speaks as the entity, reinforcing identity.
4. **Pulse**: proactive behavior as a scheduled subsystem.

---

## Cross-repo takeaway (companion side)

| Need | Best source |
|---|---|
| Identity OUTSIDE the runtime, survives model/interface swap | **Psycheros** (entity-core MCP server) |
| Two-store split: companion identity vs user ground truth | **Miru** (`soul.md` + immutable user-identity store) |
| Memory index bounded & always-loaded | **Miru** (index.md <200 lines) + **Psycheros** (day→year rollup) |
| Proactive-but-permissioned behavior | **Miru** (attention engine) + **Psycheros** (Pulse) + **EloPhanto** (autonomous mind + trust gate) |
| Self-model that evolves while staying auditable | **EloPhanto** (affect/ego model) — but license restricts commercial use |
| Loop/budget guard | **EloPhanto** (loop_detection) |

**Direct hit for ZOEY:** Psycheros's `entity-core` is the closest shipping implementation of "identity must exist outside model weights and transient prompts" — and Miru's immutable user-identity store is the closest to DANNY's self-model boundary.

**License caution:** EloPhanto is PolyForm Noncommercial. Ideas are readable; code is not free for commercial use.
