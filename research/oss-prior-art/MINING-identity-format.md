# Mining — Identity File-Format Standard Cluster

Repos: clawsouls/soulspec, AntonioTF5/soul-spec, sene1337/soulkeep, opena2a-standards/awesome-agent-souls,
cobibean/soul-grader-skill, baairon/ethagent, plus EvoClaw/Anima/Soul.py SOUL.md lineage.

There is an emerging **de-facto file-format standard** for "one file = persistent agent identity."
Two competing specs. Relevant because DANNY/ZOEY's identity core is exactly this layer.

## Spec A — Soul Spec (clawsouls)

- **"One file. Persistent identity."** Code Apache-2.0, docs CC-BY-4.0. npm CLI (`npx clawsouls`).
- Package layout:
```
my-soul/
├── soul.json       # Metadata — name, version, tags   (required)
├── SOUL.md         # Who am I? Personality, values, boundaries  (required)
├── IDENTITY.md     # Name, emoji, appearance
├── AGENTS.md       # How I work — workflows, tools, rules
└── USER.md         # Who I work with — human preferences
```
Only `soul.json` + `SOUL.md` required. **Note the file split: SOUL (identity) vs USER (the human) vs AGENTS (behavior)** — this is structurally the same separation DANNY makes (self-model vs internal state vs policy).
- **SoulScan** — 53 automated security checks for: identity contradictions, boundary gaps, **persona hijacking vulnerabilities**, governance compliance. "A soul that passes SoulScan is safe to deploy."
- 4-tier memory referenced (detail in their docs).
- Claims research-backed: +33% safety on aligned models with structured identity files; **100% defense on abliterated LLMs when combined with governance frameworks**; 85% persona consistency across 1000+ message sessions. (Treat numbers as vendor claims.)
- Spec versions: v0.5 current (2026-02-23) — added robotics/sensors/hardware-aware personas; v0.4 multi-framework + skills + progressive disclosure; v0.3 specVersion + soul.json + license allowlist.
- Ecosystem: CLI, registry (80+ souls), SoulScan, MCP server, web editor, SoulClaw runtime, VS Code ext.

## Spec B — SOUL.md (AntonioTF5 / Agenturo)

- Markdown + **YAML frontmatter**. MIT. Reference impl: agenturo.app. Production for months.
- **Positions itself as the identity layer of a 4-layer stack** — the cleanest framing I've seen:
| Layer | Standard | Governs |
|---|---|---|
| Naming | ENS | Who owns an agent's name |
| Communication | MCP (Anthropic) | How agents talk to tools |
| Codebase context | AGENTS.md (Linux Foundation) | How coding agents read repos |
| **Identity** | **SOUL.md** | **Who the agent is — personality, voice, values** |
- Candidate spec for the **NCCoE AI Agent Interoperability Profile** (NIST), Q4 2026 target.
- Frontmatter schema (real field names):
```yaml
name: ""            # required
version: "1.0.0"    # required, semver
description: ""     # required, one sentence
personality: ""     # required
tone: ""            # optional
values: []          # optional
constraints: []     # optional
knowledge_domains: []
communication_style: ""
memory_mode: stateless   # stateless | session | persistent
goals: []
relationships: []
language: en             # BCP 47
platform_hints: {}
```
- Optional Markdown body for extended prose.
- **`memory_mode: stateless|session|persistent`** — identity explicitly declares its memory contract. Good idea: identity file states *how much continuity it expects*.
- Key distinction they draw: SOUL.md = identity (YAML, machine-readable, portable) vs system prompt = instructions (plain text, API-specific, opaque). **"They follow rules instead of having character."**
- Validator/scorer/generator CLI (`soul-md-cli`), MCP server, curated examples (11 souls).

## Convergent design principles (both specs agree — these are the reusable invariants)

1. **Identity is a file, not a prompt.** Prompts decay, drift, and are API-specific; a structured file is loadable on every session, survives context overflow, model swap, and resets.
2. **YAML frontmatter = machine-parseable metadata; Markdown body = human-writable prose.** Both specs use this hybrid. Portable, git-native, diffable, versionable.
3. **Identity is separate from memory and separate from the human's data.** SOUL vs MEMORY vs USER are distinct files.
4. **Validation before deployment.** Identity files get scanned (SoulScan 53 checks) — contradictions, boundary gaps, hijack surface.
5. **Cross-model portability is the point.** Same identity file → Claude, GPT, Llama, Gemini. "Identity must exist outside model weights and transient prompts" (ZOEY's thesis, independently arrived at).
6. **Git-native** — version, diff, publish, fork.

## Anti-patterns named

- System prompts written as *instructions, not identity*.
- Tied to a single platform's API format.
- Opaque blobs with no structure a tool can parse.
- No way to version, diff, or share → "rebuilt from scratch every time deployed on a new platform."

## What DANNY/ZOEY should adopt

1. **Split the identity file the way both specs do**: identity (SOUL) / human model (USER) / behavior (AGENTS) / memory contract. DANNY currently mixes self-model + internal-state in code; a portable file format would let the identity core travel across DMR-X models and ATHENA workers.
2. **`memory_mode` declaration** — let ZOEY's identity core declare its continuity expectation (stateless/session/persistent), which pairs naturally with her degraded-memory mode.
3. **Adopt the "identity layer of the stack" framing** for ZOEY's docs — it's the clearest articulation of *why* the identity layer must be separate from memory/routing/orchestration, and it's already being standardized (NIST NCCoE).
4. **A SoulScan-equivalent** — DANNY already has red lines and a self-model; add an automated identity-contradiction / boundary-gap / hijack-surface scan as a pre-deploy gate.
5. **Align or deliberately diverge from soulspec** — if the identity core is meant to be portable, choosing a side (or emitting a compatible `soul.json`) costs little and buys interoperability.

## Licenses

- soulspec: code Apache-2.0, docs CC-BY-4.0.
- soul-spec (AntonioTF5): MIT.
- Both are safe to reuse/adapt with attribution.
