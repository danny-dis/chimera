# Ghost Research real-model qualification implementation plan

> **For Hermes:** Use the subagent-driven-development skill for any subsequent runtime implementation. This document is an operational qualification draft, not authorization to provision models, expose confirmation data, commit, push or merge.

**Goal:** Qualify a real self-hosted open-weight proposer and run an independently labelled, evaluation-budget-matched descriptive pilot without manufacturing scientific improvement.

**Architecture:** Keep the existing Rust controller, registered Python adapter, ranker and evaluator unchanged for the first pilot. Run non-AI and model development searches, freeze their winning configurations, then use a separate manual paired comparison for one-use confirmation. Native campaign reports remain fixture-conformance reports until a separately reviewed provenance interface exists.

**Tech Stack:** Existing Rust CLI, Python standard library, explicit IPv4-loopback OpenAI-compatible endpoint; no new dependencies authorized.

---

## Observed checkpoint and evidence

- Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.
- Branch: `feat/ghost-research-m0`; HEAD: `2656f60eef42ff906d3c62dcf7aff75490bc6162`.
- Resume contract: `docs/GHOST-RESEARCH-NEXT-SESSION.md`.
- Fresh local receipt: `.agent-work/qualification/20261018T044141Z-55016464/receipt.json`.
- Fresh checks: 9 proposer tests and 35 benchmark tests passed, with enumerated names, retained logs and unchanged scoped source hashes. Frozen CLI help, init help and capabilities returned success. These are not new Rust/full-journey acceptance or live inference results.
- Frozen executable: `.agent-work/adaptive/resume-20261017/frozen-v4/ghost-research.exe`; SHA-256 `af1b1efeb094806cf8258d744383d8df05703565047199a64dde572f13a4487d` matches the handover. Current `target/debug/ghost-research.exe` differs; do not silently substitute it.
- Default Ollama, LM Studio and common compatible-server probes did not discover a running endpoint. Ollama/llama-server/llama-cli/lms were absent PATH; checked standard Ollama/LM Studio installs were absent. This is bounded discovery, not proof no possible endpoint exists anywhere.
- Host discovery observed 8,451,002,368 bytes RAM, Intel i5-2540M and Intel HD Graphics 3000. Free RAM/disk observations are transient; recheck before provisioning. No download, install or completion call was performed. The model-source approval question received no answer.
- Existing untracked `research/benchmarks/independent-context-v1/` preparation appeared during the read-only review. Ownership is unknown. Its contents were not inspected, adopted or modified; resolve ownership before working there or accessing possible holdouts.

## Source-backed limitations

1. `crates/ghost-research/src/program/bundle.rs:165-173` hardcodes fixture-conformance evidence, narrow claims and campaign budgets. `crates/ghost-research/src/program/confirmation.rs:40-54` hardcodes fixture/exposed provenance. `crates/ghost-research/src/contracts/study.rs:19-25` rejects confirmatory-study plans. Do not promote those reports by changing JSON labels.
2. `crates/ghost-research/src/compare.rs:83-102` requires strictly higher recall AND satisfied-obligation count, no negative-query false-positive increase, and no positive-cohort recall regression. The shipped fixture's historically perfect recall cannot establish primary improvement. Do not weaken baseline/data/objective after observing results.
3. `crates/ghost-research/src/program/runner.rs:72-132` searches the captured `benchmark.json` and uses first-wins on equal winning recall. The proposer receives development summaries; development is not an untouched holdout.
4. `crates/ghost-research/src/program/runner.rs:129-170` conditionally confirms only a development-improving finalist. An unchanged winner/no admitted gain is a valid result, not permission to retry on another corpus.
5. `crates/ghost-research/src/confirmation_registry/validation.rs:36-74` checks exact source digests, declared families and case IDs. It cannot prove semantic independence, unseen provenance or absence from model training.
6. `research/proposer/local_model.py:30-48,105-109` uses explicit IPv4-loopback completion transport, no proxy/redirect or credentials, temperature zero and a 1,024-token cap. Local transport does not establish local inference. Adapter timeout is capped again by the controller's 30-second trial allowance; measure actual feasibility rather than silently changing limits.
7. Adaptive `reproduce` rejects stochastic replay (`crates/ghost-research/src/program/reproduction.rs:19-23`). A separate frozen-config comparison is not adaptive replication.

## Task 1: Resolve prerequisites without altering the checkpoint

**Files:** Read the receipt above and current Git status; do not modify unknown benchmark preparation or sibling worktrees.

- Obtain either an existing self-hosted endpoint/model identity or explicit approval for a small local model and compatible runtime. No paid/API-only/cloud fallback.
- Recheck available RAM, disk, architecture/instruction compatibility and runtime ownership before provisioning; preserve unrelated processes/caches/evidence.
- Resolve corpus ownership and independent annotator/custodian availability. No invented annotations or assumed private labels.
- Retain the original local checkpoint; no commit/push/merge is authorized.

**Acceptance:** A documented source/owner is available for both the model and corpus, or the gate remains explicitly blocked.

## Task 2: Qualify the actual endpoint

**Artifacts to create only after approval:** A new unique `.agent-work/qualification/<run>/model-readiness.json` and raw bounded request/response/runtime logs. Do not reuse the existing receipt directory.

- Record model publisher/revision, weight identity/quantization/license, runtime executable/version, hardware and actual inference placement. A `/v1/models` listing alone is not qualification.
- Prove a minimal completion, then an actual strict candidate/Stop response through the registered adapter with representative development-only feedback. Preserve malformed, empty, timeout and no-gain outcomes.
- Verify no automatic download, external routing, silent model fallback or unmeasured background inference is being mistaken for local computation.
- Measure request latency/context fit under the existing controller deadline before starting a campaign. Retain model tokens/runtime counters when available; report unknowns as unknown.

**Acceptance:** A real returned proposal can be parsed and bound by the controller within its budget. This qualifies transport/proposal behavior, not research efficacy.

## Task 3: Freeze a small independent protocol

**Artifacts:** New owner-approved dataset workspace with development `dev/`, exploration identity `exploration/`, custodian-held `confirmation/`, annotation/adjudication ledger and preregistration. Exact paths must be chosen after ownership resolution; no current templates are accepted data.

- Use task/source evidence independent of ranker output or model suggestions. Independently annotate complete required UTF-8 byte intervals; adjudicate disagreements and justify negative cases before running configurations.
- Separate source/project families, semantic near-duplicates, case IDs and source bytes across E/D/H. Each split needs valid positive and negative queries. Respect current 512-byte context and workload/cardinality limits.
- Keep H hidden from optimizer/operator until both development winners are frozen. Hash/commit its identity through a custodian without disclosing labels to the optimizer. Same-user filesystem access is cooperative, not OS isolation.
- Record prior human/optimizer exposure and possible training contamination honestly. E is captured for split identity; current ordinary search does not separately execute an exploration phase.
- Freeze the same sensible baseline for both arms, two distinct preregistered non-AI configs and two model proposal opportunities. Do not choose an artificially bad baseline or select tasks because it fails.
- Freeze the existing improvement/tie rule, failure treatment, no replacement calls after invalid/duplicate/Stop proposals, and a no-gain stopping rule. One pilot supports descriptive conclusions only; it does not establish general efficacy or statistical significance.

**Acceptance:** Independently adjudicated labels, source/family separation, immutable identities and a dated protocol exist before outcome-dependent search. No synthetic fixture can fulfill this gate.

## Task 4: Execute the two development arms

**Inputs:** Each benchmark root needs byte-identical registered `ranker.py`, `evaluator.py`, `protocol.py`, plus benchmark/baseline inputs; manual mode also needs `search-space.json`. Adaptive initialization ignores the grid.

- Use one fresh store and distinct study IDs for non-AI, model and final comparison. Initialize immediately before each run; downtime counts toward campaign wall time.
- Non-AI arm: baseline plus exactly two preregistered candidate evaluation opportunities.
- Model arm: identical baseline/data with `max_proposals: 2`; second proposal may use measured first-trial feedback. Policy must contain the actually qualified endpoint/model and a timeout within current limits, not placeholders.
- Preserve report, event history, response/config identity, process receipts, actual trial counts, elapsed time and failures. Freeze each winner according to the current rule; baseline remains winner if no candidate qualifies.
- Call this evaluation-budget matching, NOT compute matching: proposal inference is additional work. Current generated limits are 8 trial reservations for a two-candidate manual study and 10 for a two-proposal adaptive study. Report all overhead and final phases separately; claim no speedup.

**Acceptance:** Both development arms settle conservatively with immutable winning configurations or explicit failure. Do not replace failed proposals with extra calls.

## Task 5: Compare frozen winners once

**Artifacts:** A separately prepared `final/` benchmark root and an independently audited descriptive pilot report; native report labels remain unchanged.

- If winners are identical, record no superiority and do not expose H.
- Otherwise, set the final manual baseline to the non-AI winner and its sole candidate to the model winner. Use unchanged D and separately captured E/H. This is a new frozen-config comparison, not adaptive replay.
- The current runner accesses H only if the model configuration strictly beats the non-AI winner on D. No development superiority means no confirmation claim; preserve H rather than forcing access.
- For an admitted finalist, execute confirmation baseline/finalist in the frozen order and reconstruct from retained bytes. Verify raw score/config/artifact identity independently.
- Confirmation failure/exposure consumes the opportunity. Never create a new store, rename families or relabel campaigns to pretend the same H is fresh.

**Acceptance:** Report no-gain/failure faithfully, or a narrow observed descriptive difference with all prerequisites/evidence. No native scientific/adoption qualification is claimed.

## Task 6: Separate later runtime work

A reviewed provenance/intake interface, automated cross-arm orchestration, compute-budget parity, frozen adaptive manual replication, generated-code isolation and Factory adoption are separate implementation cards. Before editing any existing symbol, run repository-correct impact analysis and report broad warnings; reproduce failures and run consuming source-bound checks. Do not relax fixture or confirmatory-study safeguards merely to make this pilot look accepted.

## Current gate result

Offline readiness checks PASS within the recorded scope. Model endpoint, independent labels and scientific provenance remain UNQUALIFIED. No live model-backed experiment, gain, speedup, adoption, runtime source change or publication is established by this plan.
