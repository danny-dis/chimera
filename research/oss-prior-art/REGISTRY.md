# OSS Prior Art Registry — DANNY / ZOEY

Scope: systems that overlap DANNY (digital self-model) or ZOEY (persistent companion).
Compiled 2026-10-07. Deep-dig pass = niche repos found via GitHub search beyond the obvious list.

## Tier 1 — direct architectural overlap

| # | Repo | Stars | Lang | License | Overlaps | Mined |
|---|------|-------|------|---------|----------|-------|
| 1 | mojomast/becomussy | 3 | Python | ? | DANNY self-model boundary | yes |
| 2 | slhleosun/EvoClaw | 86 | Python | MIT | self-model boundary + governance levels | yes |
| 3 | PsycherosAI/Psycheros | 39 | Deno/TS | MPL-2.0 | ZOEY identity-outside-runtime, many interfaces | yes |
| 4 | rohansx/agidb | 6 | Rust | Apache-2.0 | NOESIS memory taxonomy | yes |
| 5 | NovasPlace/CSM (AgentBook) | 44 | TypeScript | ? | DANNY receipts + continuity | yes |
| 6 | elophanto/EloPhanto | 106 | Python | PolyForm-NC | ZOEY identity + DANNY autonomy gate | yes |
| 7 | VITASID57/dudulove-memory | 27 | JS | ? | ZOEY identity-vs-memory, multi-surface | yes |
| 8 | Abhi-mishra998/aegis | 5 | Python | Apache-2.0 | DANNY scope-guard + receipts | yes |
| 9 | mohsinsheikhani/governed-agent-memory | 2 | Python | ? | governed memory / contradiction | yes |
| 10 | strangeadvancedmarketing/Adam | 46 | Python | MIT | 5-layer memory + identity | partial |

## Tier 2 — same problem, weaker or narrower

| Repo | Stars | Note |
|------|-------|------|
| GetAnima/anima | 6 | identity + behavioral state + drift detection |
| menonpg/soul.py | 62 | SOUL/MEMORY split, arXiv multi-anchor paper |
| Rezzyman/meridian | — | signed hash-chained receipts, memory-poisoning bench |
| kiyotakali/Miru | 120 | desktop companion, long-term memory |
| haowenGuo/AILIS | 4 | VRM companion, LongMemEval 71.6% |
| LucieEveille/kiwi-mem | 329 | memory gateway, Dream consolidation |
| rohansx/agidb | see T1 | (also listed above) |
| Accenture/ContextEcho | 17 | persona-drift benchmark |
| Rishav1996/LLMDriftExperiment | 1 | drift quantification |

## Tier 3 — SOUL.md file-format standard cluster

| Repo | Note |
|------|------|
| clawsouls/soulspec | "open standard for agent personas, one file" |
| AntonioTF5/soul-spec | SOUL.md spec + JSON schema + validator |
| sene1337/soulkeep | identity preservation protocol |
| opena2a-standards/awesome-agent-souls | curated integrity-verified soul files |
| cobibean/soul-grader-skill | rubric grading of SOUL.md |
| baairon/ethagent | soul+memory+skills onchain (ERC-8004 + IPFS) |

## Tier 4 — fail-closed governance cluster

| Repo | Note |
|------|------|
| pietro-falco/harness-pack | fail-closed guard, hash-chained receipts, pinned constitution, HALT |
| LandoArtisen/agent-governance | gate cascade, kill switch, deny-by-default |
| NickAiNYC/Birkin | local-first tamper-evident audit, pre-execution gate |
| ryanwi/agent-control-plane | policy engine, approval gates, event sourcing |
| MonetiseBG/circuit-breaker | cost ceilings + kill switches |
| permission-protocol/governance-framework | spec: kill switch + audit trail |
| massivescale-ai/agentic-trust-framework | 4-level maturity model (CSA) |

## Tier 5 — named ancestors (already known)

| Repo | Note |
|------|------|
| danielmiessler/LifeOS (ex-PAI) | TELOS + Cortex + Algorithm, named DA |
| asi-alliance/OmegaClaw-Core | MeTTa neural-symbolic continuous loop |
| microsoft/agent-governance-toolkit | policy + kill switch + Merkle audit |

## Search queries that worked

```
gh api search/repositories -f q="<term> in:name,description"
```
High-yield terms: `digital twin`, `AI companion memory`, `agent soul identity`,
`persistent identity agent`, `agent persona drift`, `self-model agent`,
`agent memory poisoning defense`, `agent governance kill switch`,
`companion AI self-hosted`, `AI twin chat history clone`.

Anti-pattern: `in:name,description,readme` → drowns in awesome-lists. Scope to name,description.
