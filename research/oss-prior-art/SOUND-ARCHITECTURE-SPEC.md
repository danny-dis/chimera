# DANNY / ZOEY — Sound Architecture Spec

Synthesized from the full mining pass: 23 OSS repos + 8 research papers + 13 source files.
This is the "so what" — the design these findings imply, with the broken parts named.

---

## 0. The one-paragraph verdict

DANNY's core architecture — a **governed boundary between an evolving internal state and a
human-grounded self-model** — is **theoretically correct**. TMA-NM (arXiv 2606.24322) proves that
content- and lineage-based trust are unsound, and that **origin-bound authority is necessary**.
That is exactly what the Self-Model Boundary is. But DANNY's *implementation* of it (a version
counter, a plain-JSON receipt array, keyword red lines) is the same class of defense the papers
show failing at up to 68%. The fix is not more heuristics — it's **non-malleable origin binding**
plus a **two-layer (write + retrieval) defense**.

---

## 1. The threat model DANNY/ZOEY must actually defend

| Threat | Source | Why naive defense fails |
|---|---|---|
| **L1** single-record poisoning | MemPoison | write-time filters work — this is the only level they catch |
| **L2** compositional (payload split across plausible records) | MemPoison | each fragment is benign; harm emerges at **co-retrieval** |
| **L3** context-triggered dormant ("when X, do Y") | MemPoison | inert until a natural trigger; **structurally** invisible to write-time checks |
| **Laundering** (summarize / tool-echo / manufactured corroboration) | TMA-NM | flips the derivation edge to "trusted" → **content and lineage both malleable** |
| **Forged reasoning traces** (fake "validation passed") | FARMA | structurally indistinguishable from genuine; makes the agent skip verification |
| **Persona drift** | ContextEcho | survives compaction; not family-specific |

**The hard conclusion:** any defense that inspects *what the content says* or *where it claims to
have come from* is unsound. Only **where it actually came from, cryptographically bound at write
time** survives.

---

## 2. The sound design (five components)

### C1 — Origin-bound, non-malleable authority (the core)
Every memory/self-model item carries an **origin capability** minted at write time by the *system*,
never by the content author. Authority to act is a property of the **origin token**, not the text.
- Content cannot upgrade authority. Summarization cannot upgrade authority. Corroboration cannot
  upgrade authority unless it passes **Sybil-resistant gating**.
- Implementation shape: HMAC/Ed25519 over `(origin_id, channel, timestamp, content_hash)`, key held
  by the system (mode 0600). "Trusted-looking labels" (`operator:`, `automation:`) confer nothing.
- **This is what TMA-NM proves sufficient (T3).**

### C2 — Two-layer defense (both layers mandatory)
- **Write layer:** origin binding (C1) + refusal to store unsigned/foreign-origin content as
  actionable. SMSR: unsigned injection success **93–100% → 0%**.
- **Read layer:** **randomised ablation + verdict-based majority voting.** Sample N retrievals with
  random subsets removed; require agreement on the *verdict*, never on the *string* (the Consistent
  Minority Effect: a consistent adversarial answer wins string voting as a numerical minority).
- Neither layer alone is sufficient. SMSR derives a **hypergeometric certificate** for the read layer.

### C3 — Reasoning-trace protection (the surface everyone forgets)
The internal state (hypotheses, "validation passed", decision logs) is a **separate attack surface**
from memory (FARMA). A forged trace makes the agent believe work is done.
- Reasoning traces get the same origin binding as memory.
- **Verification must be re-run, never read from a trace.** A trace records that verification
  *happened*; it is never *evidence that it passed*.

### C4 — Governed promotion with demotion
- **Ascend:** internal hypothesis → (evidence + governance) → self-model fact. Use becomussy's
  `RevisionProposal` + `ApprovalDecision` + stage machine, gated by anima's `stillMe()` drift score.
- **Descend:** ATF's maturity model — a critical incident **immediately demotes** to Observe.
  DANNY's ladder is ascend-only; this is the missing half.
- **Immutable core:** EvoClaw's `[CORE]`/`[MUTABLE]` + snapshot tamper check. A removed `[CORE]`
  bullet is a CRITICAL violation.

### C5 — Fail-closed everything
LandoArtisen's invariants, adopted verbatim:
- **Deny by default** — allow only if every gate explicitly allows.
- **Fail closed** — a gate that raises, an unreachable reviewer, a `NaN` metric, an invalid return
  type → BLOCK. *"There is no path that throws its way to an ALLOW."*
- **Finite/type validation before any numeric comparison** (the `infinity`-slip lesson).
- **Fuzz test:** throw thousands of malformed inputs at the guard; assert it never ALLOWs.

---

## 3. Receipts & audit (adopt the settled design)

Converged across aegis / Birkin / harness-pack / LandoArtisen:

```
receipt = {
  seq, prev_sha256,            # hash-chained: sha256 of the previous raw line
  actor, action{resource,operation,scope},
  authorization{who,when,ttl,why},
  governance{rules_hash, policy_version},   # constitution pinned by hash
  outcome{result, side_effects},
  integrity{sha256, sig}       # ed25519; Merkle root for the epoch
}
```
- **Chain:** append-only JSONL, `prev_sha256` linkage + monotonic `seq`. Detects interior mutation,
  insertion, reorder, removal. **Anchor the tail** in a git commit (the chain alone cannot detect
  final-line mutation or clean truncation — state this limit honestly).
- **Canonicalization:** RFC 8785 JCS — otherwise cross-implementation verification breaks.
- **Two canonical forms:** compact (for signatures) vs default-with-spaces (for the event hash).
- **Export:** a self-contained run package; offline re-derivation; N named checks → AUTHENTIC/TAMPERED.

---

## 4. What to take, from where (final)

| Component | Take from | Effort |
|---|---|---|
| Origin-bound authority (C1) | TMA-NM (arXiv 2606.24322) — design, no code | high (core work) |
| Two-layer read defense (C2) | SMSR (arXiv 2606.12703) — ablation + verdict voting | medium |
| Reasoning-trace binding (C3) | FARMA (arXiv 2607.05029) — design | medium |
| Governance stage machine | becomussy `RevisionProposal`/`ApprovalDecision` | low |
| Drift gate | anima `stillMe()` — copy the weights + 0.6 threshold | low |
| Immutable core | EvoClaw `validate_soul.py` snapshot check — copy ~40 lines | low |
| Fail-closed cascade | LandoArtisen `gates.py`/`governor.py` — port the design | low |
| Hash-chained receipts | harness-pack `receipt_chain.py` — copy 133 lines | trivial |
| Demotion path | ATF maturity model | trivial |
| Memory taxonomy | agidb 7-floor / CSM 12-type | medium |
| Density-corrected recall | agidb `phi_from_counts` | medium |
| Identity anchor / drift benchmark | ContextEcho 25-probe suite + 0-3 rubric | medium |
| Identity outside runtime | Psycheros `entity-core` MCP pattern | high |
| Degraded mode | dudulove keyword-without-model | low |

---

## 5. The honest whitespace (what nobody has)

1. **Degraded-memory mode with an offline append-only reconciliation queue.** Unclaimed in OSS
   *and* literature. dudulove ships degraded *search*; nobody ships offline-log + reconcile-on-recovery.
2. **Applying non-malleable IFC to a self-model rather than a memory store.** TMA-NM defends memory;
   nobody has applied it to "what may become a fact about the human." **This is DANNY's exact seat.**
3. **A DANNY-shaped agent that is TMA-NM-sound** — origin-bound authority + reasoning-trace
   protection + retrieval-time ablation, over an identity boundary. Unbuilt anywhere.
4. **Cross-temporal, multi-stage defense** (2603.11619's explicit call). Everyone defends
   point-wise; the holistic lifecycle architecture is open.

---

## 6. Corrections to earlier passes in this research

- **"Self-Model Boundary is novel"** → wrong; becomussy, EvoClaw, governed-agent-memory all built
  the *mechanism*. The novel part is applying **non-malleable origin binding** to it.
- **"meridian/Anima/governed-agent-memory have a memory-poisoning MOAT"** → wrong; their content/
  lineage defenses are **provably unsound** (T1) and blind at L2/L3. Useful components, not defenses.
- **"becomussy has a semantic diff engine"** → overstated; it's a `set()` difference producing 2 of
  the 8 documented categories. The typed-diff enum is defined but unused.
- **"anima's stillMe() is a drift gate"** → correct, and verified in source; but it's a naive
  word-overlap heuristic, not semantic.
