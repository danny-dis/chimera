# Mining — Deep Algorithms (source-level)

Actual implementation extracted from 13 fetched source files (`src/`). Skeptical: this separates
**what the README claims** from **what the code does**.

---

## 1. becomussy — `diff_engine.py` (115 lines)

**CLAIM:** "structured diff engine producing typed diff items across four facets."
**REALITY:** it is a **set-difference over 12 list fields**, producing only **2** of the 8 documented categories.

```python
_SECTION_FIELDS = [stable_traits, current_aims, recurring_strengths, recurring_failure_modes,
                   attention_patterns, memory_tendencies, preferred_working_styles,
                   identity_narratives, key_tensions, value_hypotheses,
                   capability_boundaries, open_development_questions]

def diff_sections(section_name, old_raw, new_raw):
    old_section = parse(old_raw); new_section = parse(new_raw)
    for field_name in _SECTION_FIELDS:
        old_set = set(getattr(old_section, field_name, []))
        new_set = set(getattr(new_section, field_name, []))
        for item in sorted(new_set - old_set):   # → category="added_theme"
        for item in sorted(old_set - new_set):   # → category="removed_theme"
    # items present in both = unchanged. NO ordering, NO weight, NO contradiction.
```

`compute_full_diff` loops the 4 sections (descriptive, aspirational, constrained, relational).
**Verdict:** the `DiffCategoryEnum` (8 values incl. `contradiction_detected`, `boundary_changed`,
`strengthened_tendency`) is **defined but never produced**. The "semantic diff" is a plain
`set()` difference. Reusable as-is for add/remove tracking; the "semantic" part is aspirational.

**`revisions.py` — risk classifier (real, tiny):**
```python
_HIGH_RISK_KEYWORDS = {"constrained","constraint","value","values","boundary"}
_DESCRIPTIVE_KEYWORDS = {"descriptive","description","trait","tendency"}

def _classify_risk(revision_type, target_entity_type):
    if target_entity_type in ("thread","project"): return "low"
    if target_entity_type == "self_model":
        if any(kw in revision_type.lower() for kw in _HIGH_RISK_KEYWORDS): return "high"
        if any(kw in revision_type.lower() for kw in _DESCRIPTIVE_KEYWORDS): return "medium"
    return "medium"

def _determine_policy(risk): return "auto_approve" if risk=="low" else "approval_required"
```
**Verdict:** substring match on the *revision type string*. Trivially bypassable — if the caller
names the revision anything without those substrings it defaults to "medium". Real but weak.

**`revisions.py` — stage machine:** initial stage `"observation"`; `update_stage()` sets any stage
with **no transition guard** — no legal-transition table. Approval states: `not_required` (auto),
`pending`, plus approved/rejected/deferred in the decision table. Every mutation writes an
`AuditService.log_event` with `before_json`/`after_json`. **That audit-every-mutation pattern is
the genuinely good part.**

---

## 2. EvoClaw — `validate_soul.py` (263 lines) — real, portable

```python
REQUIRED_SECTIONS = {'## Personality','## Philosophy','## Boundaries','## Continuity'}
VALID_TAGS = {'[CORE]','[MUTABLE]'}
TAG_PATTERN    = re.compile(r'\[(CORE|MUTABLE)\]\s*$')   # tag MUST be at end of line
BULLET_PATTERN = re.compile(r'^- .+')
```
**Snapshot tamper algorithm (`check_snapshot`) — the reusable core:**
```python
saved = set(snapshot['core_bullets']); current = set(core_bullets)
for b in saved - current:  → CRITICAL "[CORE] bullet REMOVED"
for b in current - saved:  → WARNING  "New [CORE] bullet (only users should add [CORE])"
for saved_b in saved:                       # modification detection
    prefix = saved_b[:30]
    for curr_b in current:
        if curr_b[:30] == prefix and curr_b != saved_b:
            → CRITICAL "[CORE] bullet MODIFIED"   # same 30-char prefix, different tail
```
**Verdict:** real, ~40 lines, directly portable. Note the 30-char-prefix heuristic for detecting
"modified" (vs remove+add) — cheap and works, but a rewrite that changes the first 30 chars
registers as remove+add instead of modify. Honest, documented behaviour.

Also validates: every bullet tagged, tag at END (not start), only valid tags, orphan `###` warnings.

---

## 3. anima — `identity.ts` `stillMe()` — real, verified weights

```typescript
stillMe(proposed) → { safe: drift <= 0.6, drift, reasons }

name changed ............................ +0.9
personality word-overlap < 0.3 .......... +0.7    (overlap = |next ∩ current| / |next|)
personality word-overlap < 0.6 .......... +0.3
values removed > 50% .................... +0.8
values removed (any) .................... +0.4
values added only (no removals) ......... +0.1
boundaries removed (any) ................ +0.5
voice tone changed ...................... +0.3
formality or humor shift > 0.3 .......... +0.2
drift = min(drift, 1)
```
**Verdict:** real and verified. **Caveat:** the personality check is naive **word-set overlap** —
synonyms and reordering score as drift, and a rewrite sharing 30% of words passes at 0.3.
It's a heuristic tripwire, not a semantic check. Still: the *weights* and the **0.6 threshold**
are a good default, and `update()` appends to `identity-changelog.md` with a reason on every change.

---

## 4. harness-pack — `receipt_chain.py` (133 lines) — real, portable, honest

```python
entry = {"seq": n, "prev_sha256": <hex of previous raw line, "GENESIS" for line 1>,
         "source_filename": str, "sha256": <hex of source bytes>,
         "rolled_up_at": UTC ISO, "run_id": str}
line  = json.dumps(entry, sort_keys=True, separators=(",",":"))
prev  = sha256(line.encode())          # next line links to THIS raw line
```
**verify():** walk lines; require `entry['prev_sha256'] == prev` AND `entry['seq'] == i`; else
"chain broken". Torn/invalid JSON → fail. **Documented guarantee boundary:** detects mutation,
insertion, reordering, removal of **interior** lines; **cannot** detect mutation of the *final*
line or clean tail truncation — that is anchored externally by the atomic git commit
(`git show HEAD:<chain>`). Selftest proves mutation + first-line removal detection.

**Verdict:** the cleanest 133 lines in the whole survey. Pure stdlib. Copy verbatim.

---

## 5. LandoArtisen — `gates.py` + `governor.py` — real, excellent

**Every gate is decorated `@fail_closed`** — a gate that raises becomes a block.
**GateCascade.evaluate()** enforces two invariants:
```python
decision = Decision.ALLOW                     # provisional
for gate in gates:
    try: res = gate.check(action, ctx)
    except Exception as exc:                  # cascade-level fail-closed
        res = GateResult(gate_name, BLOCK, "gate_exception", ..., HIGH)
    if not isinstance(res, GateResult):       # deny by default: invalid type = block
        res = GateResult(..., BLOCK, "invalid_gate_result", ..., HIGH)
    if res.blocked:
        decision = BLOCK; severity = max_severity(...)
        if stop_on_critical and res.severity is CRITICAL: break
```
**Gate order (policy.build_cascade):** kill_switch → permission → finite_input → rate_limit →
budget → threshold → predicate.

**Governor.govern()** wraps everything:
```python
try: return self._govern(action, context)
except Exception as exc:                      # outer backstop
    verdict = BLOCK / CRITICAL / "governor_error"
    audit.record(...)                          # best-effort
    return verdict
```
Order inside `_govern`: (1) global halt wins over everything, (2) unknown/benched agent denied,
(3) policy cascade, (4) review gate if required → denial flips to BLOCK, (5) `_finalize` records
an audit entry with `audit_id`.

**Verdict:** *"There is no path that throws its way to an ALLOW."* This is the reference
implementation of fail-closed. `FiniteInputGate` screens finiteness **before** any numeric
comparison (the `infinity`-slip lesson). Portable design, though the repo is PolyForm-NC.

---

## 6. agidb — `hdc.rs` (331 lines) — real, rigorous math

```rust
pub const D: usize = 8192;          // bits per hypervector
pub const D_BYTES = 1024;
pub const D_U64 = 128;
#[repr(C, align(64))] pub struct HV(pub [u8; 1024]);

bind(a,b)   = XOR                       // self-inverse, commutative
bundle(hvs)= per-bit STRICT majority    // tally*2 > n  (even-N tie → 0)
hamming(a,b)= POPCOUNT(a XOR b)         // AVX-512 vpopcntdq / NEON vcntq_u8 / portable
similarity  = 1.0 - hamming/D
from_name(s)= xorshift64 expansion of DefaultHasher(s)   // deterministic, seed.max(1)
```
**phi_from_counts(n, pa, pb, hamming) — the important one:**
```rust
if pa<=0||pa>=n||pb<=0||pb>=n { return 0.0 }      // degenerate → 0
n11 = (pa + pb - hamming) / 2.0
num = n*n11 - pa*pb
den = (pa*pb*(n-pa)*(n-pb)).sqrt()
return num/den                                    // phi coefficient (Pearson on binary)
```
**Why it matters:** *"raw hamming similarity does not guarantee independence for sparse vectors —
majority-bundling an even number of HVs yields AND-like ~25%-dense vectors that inflate raw
agreement."* Phi is **density-corrected**: independent vectors score ≈0 regardless of sparsity.
This is a real correctness fix that most vector-memory implementations get wrong.
**Perf target:** 8192-bit hamming scan over 100k signatures <5ms on M2.

---

## 7. Summary table

| Mechanism | Repo | File | Real? | Reusable as-is? |
|---|---|---|---|---|
| Self-model semantic diff | becomussy | diff_engine.py | ⚠️ set-diff only, 2/8 categories | partly |
| Risk classifier | becomussy | revisions.py | ✅ substring match | as a starting policy |
| Audit-every-mutation | becomussy | revisions.py | ✅ | **yes** |
| [CORE] snapshot tamper check | EvoClaw | validate_soul.py | ✅ 40 lines | **yes** |
| stillMe() drift gate | anima | identity.ts | ✅ verified weights | **yes** (heuristic) |
| Hash-chained receipts | harness-pack | receipt_chain.py | ✅ 133 lines stdlib | **yes** |
| Fail-closed gate cascade | LandoArtisen | gates.py | ✅ | **yes** (design) |
| Governor backstop | LandoArtisen | governor.py | ✅ | **yes** (design) |
| HDC + phi correction | agidb | hdc.rs | ✅ rigorous | **yes** (Rust) |
