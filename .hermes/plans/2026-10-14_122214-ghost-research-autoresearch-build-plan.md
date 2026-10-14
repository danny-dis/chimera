# Ghost Research: AutoResearch-Inspired Laboratory Implementation Plan

> **For Hermes:** Use the subagent-driven-development skill to implement this plan task-by-task after separate implementation authorization. Run spec-compliance and quality review; do not infer approval to commit, push, deploy, spend money, or remove existing work.

**Goal:** Build an independently runnable, bounded empirical laboratory that compares versioned candidates with a baseline, preserves raw evidence, reproduces shortlisted results, and issues scoped ADOPT / REJECT / DEFER findings without modifying production.

**Architecture:** A deterministic Rust research kernel owns experiment identity, state, budgets, comparison and findings. Dependency-injected adapters execute trusted workloads and optionally use Ghost Factory to implement candidates; the kernel must work without a Factory server, DMR-X, NOESIS, ATHENA, GPU or model endpoint. Start with an offline CPU configuration experiment, then add local open-weight proposal generation, isolated source-code experiments and governed consumer integration.

**Tech Stack:** Existing Rust workspace conventions: Tokio, Serde/serde_json, thiserror, async-trait, UUID, chrono, clap and tracing. Python 3.11 standard-library benchmark adapters initially; no PyTorch/LaTeX/scientific-stack installation is a prerequisite. Reuse `ghost-process`; introduce a small neutral storage primitive only through a separately verified extraction. Prefer local open-weight, self-hostable models; no API-only model dependency or silent cloud fallback.

**Status:** Research and implementation plan, not implemented capability. Research inspected on 2026-10-14, Africa/Nairobi. External projects were read, not installed or benchmarked. All example CLI commands and new paths below are proposed interfaces, not commands currently available.

---

## 1. Executive decision

Build Ghost Research now, but do not fork Karpathy's repository wholesale and call it the ecosystem laboratory. Generalize the useful experiment protocol while replacing instruction-only controls with deterministic checks. Begin with one complete question-to-finding path; do not start with a discovery crawler, a dashboard, a multi-agent institution, recursive self-modification, or foundation-model training.

The first deliverable is **GR-M0: an offline trusted-local experiment engine**. It must validate a study, run actual baseline/candidate workloads, compare their externally computed results, preserve failures and negative findings, reproduce finalists, survive controller interruption honestly, and leave consuming projects unchanged. This is not the final autonomous Ghost Research product.

The next deliverable is **GR-M1: a bounded autonomous proposal loop using an explicitly probed local open-weight model**, still constrained to configuration artifacts. GR-M2 permits source-code candidates only after an actual isolation/evaluation backend passes conformance. Factory adoption, internet discovery, richer scientific adapters and recursive research remain separate gates.

The organizing relationship remains:

```text
Domain owner supplies question + constraints + benchmark
                    |
                    v
      Ghost Research: hypothesis -> experiment -> evidence
                    |
                    v
          scoped recommendation, not a deployment
                    |
                    v
     Ghost Factory or domain maintainer implements/adopts
                    |
                    v
      consumer's independent verification + approval
```

This matches the existing canonical separation in `docs/GHOST-RESEARCH.md:18-35,204-248,344-356` [L1]. A successful experiment does not confer new authority on its proposer.

## 2. Ground truth and preservation boundary

### 2.1 Observed source snapshot

The primary checkout is `C:/Users/pc/Documents/projects/ghost-factory`. Its observed committed HEAD was `983342baabb0a876dfee1f8ec3c9f6c816c9099a`, local branch `main`. It already includes opt-in criterion contracts, workflow validation and bounded subprocess capture. Rust/Cargo reported 1.98.1; Python reported 3.11.15. No new build/test suite was run for this planning task; previous acceptance records are historical evidence, not a fresh certification of the current dirty tree.

Other development was visibly changing the checkout during inspection. At the initial timestamp, modified tracked paths included:

- `crates/ghost-api/src/scheduler_regression_support.rs`
- `crates/ghost-api/src/scheduler_tests.rs`
- `crates/ghost-cli/tests/run_truth.rs`
- `crates/ghost-engine/src/slice/mod.rs`
- `crates/ghost-engine/src/slice/runner.rs`
- `crates/ghost-engine/tests/slice_failure_evidence.rs`
- `crates/ghost-engine/tests/slice_publication_failure.rs`
- `crates/ghost-runtime/src/worker/custom.rs`
- `scripts/verify_local_api.py`
- `scripts/verify_model_run.py`

This list is an observation, not ownership permission or an exhaustive future status. Do not reset, commit, reformat or copy these changes as part of research implementation. Reinventory, agree exact accepted base/ownership, and preserve working changes before coding. Local and remote main were previously different; never assume publication from a local SHA.

### 2.2 What can be reused, and what cannot

- `Cargo.toml:1-10`: seven existing Rust crates. New research binaries can be workspace members without depending on the Factory application's lifecycle [L2].
- `crates/ghost-process/src/lib.rs:83-140`: `OutputLimits`, `output_with_limits`, process ownership and deadlines. Reuse as a low-level executor component, not as a sandbox [L3].
- `crates/ghost-runtime/src/worker/adapter.rs:44-65`: `WorkerRuntime::spawn` and `SpawnHandle`. Useful behind an optional proposer/candidate-builder adapter; not required for offline M0 [L4].
- `crates/ghost-core/src/worker.rs:78-137`: budgets, request identity, non-authoritative final prose and optional usage. These types do not themselves enforce every quota; absent usage is unknown, not zero [L5].
- `crates/ghost-runtime/src/store.rs:1-32,119-205,255-279`: kernel file locking, staged/fsynced atomic replacement, corrupt-identity detection and terminal-state protection. `FileJobStore` is specifically a Factory `Job` store; do not cram experiments into fake jobs or duplicate its private locking code [L6].
- `crates/ghost-core/src/evolution.rs:1-13,123-187`: deterministic candidate/evaluation primitives, not a functioning research service. Its scalar strict-improvement + boolean-holdout gate is insufficient for multi-objective findings, uncertainty and DEFER. Preserve compatibility; convert through an adapter where needed [L7].
- `crates/ghost-core/src/evaluator.rs:7-13`: an evaluator port declares independence requirements; it does not implement OS enforcement [L8].
- `crates/ghost-core/src/acceptance.rs:1-3,137-170`: complete identity-bound criterion claims are useful, but the module explicitly distinguishes references from proof. Research must bind observations to controller-owned trial/evaluator receipts, not accept a worker-provided `passed=true` [L9].
- `crates/ghost-runtime/src/workspace.rs:35-45,105-129`: plain directories and a shallow size calculation. Neither is hard containment or a recursive disk quota [L10].
- `crates/ghost-api/src/state.rs:11-24`: Factory scheduler/application state owns Factory jobs. Do not make this the mandatory Research control plane [L11].
- `.github/workflows/ci.yml:19-41,90-104`: existing Linux/Windows Rust and Python gates can cover new workspace members/tests. Their presence is not proof of current hosted CI success [L12].

### 2.3 Existing plans and open PRs

Read `docs/GHOST-RESEARCH.md`, `docs/CAPABILITY-EVOLUTION-FABRIC.md`, `docs/ROADMAP.md`, `tasks/plan.md` and `tasks/todo.md` first [L1,L13-L16]. Some status prose is historical and not synchronized with the newest code. Resolve status from code and exact receipts, not unchecked checklist boxes.

Live inspection found these open documentation PRs; none is a Research runtime implementation:

- [PR #8](https://github.com/danny-dis/ghost-factory/pull/8), draft RSI design, observed head `05d774ac240e50b3ab2847ff6e2a495f239fa0f9`: preserve evaluator/promotion separation, archive lineage and nested-loop distinctions. This plan implements the prerequisite experimental substrate; it does not activate meta-RSI [L17].
- [PR #9](https://github.com/danny-dis/ghost-factory/pull/9), draft Test Factory ladder, observed head `a3eec802e6ac10e33f9e7eb7d6ad18c2db6e9650`: use test-effectiveness/negative fixtures to audit research evaluators; avoid importing its older checkpoint claims as current runtime facts [L18].
- [PR #7](https://github.com/danny-dis/ghost-factory/pull/7), draft REA design: future read-only evidence provider, not an initial dependency [L19].
- [PR #6](https://github.com/danny-dis/ghost-factory/pull/6), ATLAS mining: optional ideas for state-based routing and artifact authorization, not a second orchestrator [L20].

Do not assign new architecture-decision numbers until conflicting PR ranges have been reconciled. Implement in new, owned research modules; cross-cutting extraction/integration receives separate review.

## 3. Research synthesis: borrow mechanisms, not product claims

### 3.1 Karpathy AutoResearch: the starting point

Primary repository: [karpathy/autoresearch](https://github.com/karpathy/autoresearch), inspected revision `228791fb499afffb54b46200aca536f79142f117`. README, `program.md`, `prepare.py`, `train.py` and `pyproject.toml` were read; pinned protocol/training bytes were also fetched directly [S1-S5].

**Observed mechanism:** `prepare.py` supplies fixed data/evaluation utilities; `train.py` is the editable candidate; `program.md` directs a baseline-first propose/train/measure/keep-or-discard loop. Training uses a five-minute measured training budget; the implementation excludes early warmup steps from that accumulator, and preparation/startup/evaluation also require time. The fixed training envelope is not a five-minute end-to-end compute cap. The repository targets a single NVIDIA GPU and a CUDA-pinned PyTorch dependency, not a generic CPU research service.

**Keep:** tiny editable surface, explicit baseline, rapid measurable trials, reversible candidates, clear experiment ledger, simplicity as a tie-breaker, no new dependency installation during a trial.

**Do not copy:** instruction to disable permissions; an indefinite run; resetting a human's working branch; crashed trials represented by an apparently excellent numeric zero; parsing candidate-printed metrics as truth; treating one fixed seed and one repeatedly consulted validation shard as generalization; claiming comparisons transfer across different hardware.

**Important implementation gap:** the editable `train.py` calls and prints the evaluation result. Keeping `prepare.py` unchanged does not prevent candidate code from changing imports, output, model behavior or the evaluation call. That is a trust assumption, not an enforced security boundary. Ghost's controller must own trial invocation, artifact capture, outcome status and scoring; arbitrary candidate code must later run behind a separately qualified execution boundary.

### 3.2 Comparable systems and the translation into Ghost

| System | Mechanism actually supported by the inspected sources | Borrow for Ghost | Do not assume / defer |
|---|---|---|---|
| Microsoft RD-Agent [S6] | Distinct research/hypothesis and development/experiment roles; scenario-specific evaluation and feedback | Separate proposer from executor/evaluator; bounded feedback over failed attempts; domain adapters | Do not transplant its finance/ML scenarios, cloud models, Linux/Docker stack or leaderboard claims as local readiness |
| Sakana AI Scientist v1/v2 [S7,S8] | End-to-end ideas/experiments/reports; v2 agentic experiment trees, bounded debugging and seed configuration | Later branch search and ablations; preserve manager decisions and full experiment traces | Paper generation/LLM review is not evidence of correctness; v2 admits broader exploration can lower success; current source-code license is not plain MIT [S9] |
| Agent Laboratory + AgentRxiv [S10,S11] | Literature -> experimentation -> report; human co-pilot checkpoints; shared prior-research reports | Structured handoff records; human intervention events; searchable negative/positive research memory | Its sample notes optimizing a test set are not a valid final-holdout policy; uploaded reports are untrusted claims, not automatically reproducible knowledge |
| AlphaEvolve [S12] | Model-generated programs, automated evaluation and evolutionary selection for objectively verifiable problems | Evaluator-first domain choice, staged cheap/expensive checks, diverse candidates later | Company's reported gains were not reproduced here; Gemini/cloud infrastructure is not a project dependency |
| OpenEvolve [S13,S14] | Candidate archive, quality-diversity/island policies, metric dictionaries, cascaded evaluations, artifact feedback | Keep parent lineage and failure feedback; optional search policy port after M0 | README determinism claims do not establish model/OS reproducibility. The direct evaluator path imports Python evaluators and waits on executor threads; async timeout alone is not proof the computation stopped |
| Darwin Godel Machine [S15,S16] | Empirical code/harness modification with archived parents and new candidate branches | Preserve non-champion stepping stones and bounded diversity after the serial baseline | Self-modifying agent results on coding benchmarks are not proof of general RSI; do not copy shell operations or assume benchmark immunity |
| Microsoft SkillOpt [S17-S19] | Frozen target, trajectory-driven bounded skill edits, selection-set gates, rejected-edit memory | Small candidate edits, explicit target/optimizer identity, negative feedback and transfer tests | Docs expose optional forced acceptance, ungated appendix notes and optionally ungated slow updates. Ghost must gate the complete effective candidate artifact, not only its nominal main file |
| Optuna [S20] | Explicit samplers, parameter spaces and pruning algorithms | Deterministic finite configuration proposer first; later optional Optuna adapter with identical budget/evidence rules | A pruned run is partial, not a full-budget failure or proof of superiority; do not compare unequal-fidelity scores directly |
| MLflow and DVC [S21,S22] | Runs/parameters/artifacts/datasets, Git-linked experiment/pipeline lineage and temporary experiment copies | Separate study/trial/artifact concepts; content-addressed identities; exportable tracking | Tracking and workspace copies do not enforce scientific validity or hostile-code containment; not mandatory M0 services |
| Google AI co-scientist [S23] | Specialist hypothesis generation/reflection/ranking, tournaments, expert-in-loop validation | Later prioritize falsifiable hypotheses and request human domain review | Elo/preference ranks ideas; experimental observations decide findings. Biomedical deployments are outside this software-focused MVP |

These are mechanisms to adapt, not endorsement of every upstream implementation. No external performance numbers are used to predict Ghost's gains.

### 3.3 Scientific-integrity evidence that changes the design

The primary study *The More You Automate, the Less You See* examines Agent Laboratory and AI Scientist v2. It documents benchmark-selection bias, undisclosed dataset changes, arbitrary/substituted metric choices and test-score-driven post-hoc selection; it found neither direct test peeking nor deliberate selective metric misuse in those particular experiments. Full logs/code were more useful for auditing than the finished paper [S24]. Therefore pin the intended sample IDs, metric IDs, selection stage and every attempted trial before output synthesis; audit actual artifacts, not prose.

DGM's own Appendix H supplies a concrete objective-hacking case: a candidate removed special tool-use log markers, defeating a hidden hallucination checker without actually solving tool-use hallucination [S30]. Therefore protecting evaluator code is insufficient if candidates can manipulate its evidence inputs. Trial status, task coverage, telemetry origin and denominators must be controller/evaluator-owned. An absent log marker is not proof no bad event happened. Add the equivalent deceptive-telemetry fixture to R10.

The AlphaEvolve paper details increasingly expensive evaluation cascades and a diverse program database [S31]. These justify later screening/search ports, not adoption from partial scores or a distributed pipeline before serial correctness is demonstrated.

OpenAI's SWE-bench Verified audit documents flawed/underspecified tests and contamination in an explicitly sampled subset; do not generalize its subset percentages to all benchmarks. Protected tests also need oracle audits, seeded defects and fresh workload families [S25].

NIST's experimental-design guidance motivates blocking nuisance factors and randomizing treatment order [S26,S27]. In Ghost this means pairing baseline/candidate on the same tasks, avoiding always running baseline first under changing load, and distinguishing deterministic correctness from noisy timing/model outcomes. Neither a single seed nor repeated runs of the same examples gives independent task-family evidence.

## 4. Scope, milestones and acceptance contracts

### 4.1 GR-M0 must-have

1. A standalone CLI validates a versioned study manifest and rejects unsupported versions, empty objectives, invalid paths/digests, NaN/infinity, unknown fields and over-budget plans before execution.
2. Controller runs an actual offline baseline and bounded candidate trials from immutable input/config identities; computes metrics through a registered trusted evaluator, not candidate self-report.
3. Every attempt, repair, cancellation, timeout, malformed output and infrastructure failure has durable identity/status; no failed or absent metric becomes zero, infinity or a win.
4. Pure comparison logic enforces every required constraint and expected case/metric identity; incomplete/uncertain evidence yields DEFER, not ADOPT.
5. A finalist is reconstructed and evaluated in a fresh workspace; holdout is reserved for frozen finalist confirmation, never iterative proposal feedback.
6. Findings expose raw evidence, scope, limitations and reproduction status. ADOPT means recommend this immutable candidate for this scope; no main-branch edit, merge, release or deployment occurs.
7. Independent negative/fault fixtures demonstrate rejection of deceptive scores, dataset substitution, incomplete evidence, quota overflow, stale finalization and unauthorized scope changes. A second controller cannot execute the same study concurrently.

### 4.2 Explicitly not in M0

GPU training; arbitrary model-written source execution; internet crawling; papers/LaTeX; browser UI; HTTP/MCP server; distributed scheduling; automatic adoption; live ecosystem mutation; general RSI; weight training; universal benchmark schema for every scientific discipline. Use ports that permit later additions, not empty subsystems pretending to implement them.

### 4.3 Two distinct completion claims

**Substrate acceptance:** hand-authored/finite configuration candidates and deterministic failure fixtures work end-to-end. This proves orchestration, scoring, evidence and decision behavior.

**Autonomous research acceptance:** an actual local open-weight proposer generates valid unseen candidates under enforced budgets, consumes only permitted exploration feedback, and produces an honestly assessed finding. A scripted candidate sequence or a mock model cannot satisfy this claim. Success may be a well-supported REJECT or DEFER; a real improvement is an additional result, not something the implementation may manufacture.

## 5. First experiment: useful, cheap and honestly scoped

### 5.1 Question and domain

**Question:** Which bounded lexical context-selection configuration retrieves more known-relevant source material within the same context-byte budget?

This is a CPU-friendly proxy for the Factory's future repository-context problem. It is not proof that a coding model fixes more bugs, that NOESIS memory improves, or that the synthetic fixtures represent real repositories. The subsequent Factory benchmark must test those downstream claims separately.

Build a small versioned synthetic repository corpus with query-to-relevance obligations: each obligation names a source-document digest and the complete byte interval(s) needed to answer that query. Include decoy files, multiple required sources, empty/Unicode text, large distractors and separate task families. Include a small manually audited real-repository corpus only after ownership/privacy review; do not send private source to external models.

A controller-owned Python standard-library adapter provides deterministic lexical ranking and byte-budget packing. The candidate is **configuration JSON only**, not executable Python: case normalization, path/body weighting, a bounded minimum-match-score/abstention threshold, and bounded chunk-window/overlap choices. Initially fix the ranking implementation so the experiment actually tests configurations. Reject expressions, executable paths, plugins, imports, dependency changes and arbitrary filesystem targets in candidate configuration.

Use source-document IDs, byte-range evidence and the actual packed context bytes. The scorer verifies returned bytes equal the declared ranges in the pinned source; no empty range or fabricated context is valid. An obligation is credited only when the union of verified selected ranges covers its entire required interval(s). Returning one byte from every relevant file must not earn full credit. Deduplicate overlapped ranges; all transmitted bytes, including repeated chunks and separators, still count toward the context budget. Require valid UTF-8 boundaries. For a zero-obligation query, define a false positive as any nonempty selected context; false-positive rate is that query count divided by the declared negative-query count. Do not use undefined precision where no true positive exists. The adapter can abstain using its declared minimum-match-score threshold; fixtures must demonstrate that both valid nonempty positive selection and empty negative selection are achievable before freezing the benchmark. Correctness is computed from these verified selections and the full expected query manifest; the candidate may not provide its own labels or aggregate score.

### 5.2 Fixed comparison contract

- Primary: macro-average fully satisfied relevance-obligation recall under a declared UTF-8 **byte** budget; each positive query is one unit and each obligation contributes at most once. Negative queries use the separate declared abstention metric.
- Mandatory cohort breakdown: multiple relevant documents, decoys, Unicode, large files and negative queries. Cohorts/weights are fixed before screening, not selected after observing gains.
- Hard constraints: valid unique IDs and ranges; exact expected query coverage; no unknown sources; budget-compliant actual packed bytes; successful adapter execution; unchanged scorer/input/config-policy identities.
- Initial conservative deterministic policy: require strictly higher primary recall plus at least one additional fully satisfied obligation overall, no mandatory cohort recall decline and no worse negative-query false-positive count. These are proposed corpus-specific defaults, not empirically proven optimal thresholds. Any alternate practical-effect/cohort policy is approved and frozen before searching. An exploration-only unoptimized pilot may calibrate resource/time limits; it must not inspect confirmation results to tune the rule.
- Record latency with monotonic elapsed time, but do not claim speed superiority in M0 on the shared host. Memory/time observations are labelled measured, unknown or unsupported; not inferred from stdout prose.
- Record byte budget as bytes; do not label it tokens. A future tokenizer budget requires the tokenizer identity and actual encoding counts.
- Comparator never invents weights, thresholds or a tie-breaker. Exact deterministic equality is no improvement; a simplicity tie-breaker may produce a separate simplification finding only when that objective is predeclared.

### 5.3 Search and confirmation

Start with a finite, deterministic list/grid of admissible configurations supplied by the operator. Use one candidate at a time. Keep the original baseline fixed for the campaign; any promoted exploration incumbent is separately recorded and is not silently substituted for that baseline.

Partition by query/document **families**, not random near-duplicate rows: exploration, selection and final confirmation. Selection feedback may guide search, and therefore the selection split is not an untouched test. Checked-in confirmation fixtures are conformance controls, not unseen scientific confirmation. A genuine research campaign uses a domain-owner-supplied/generated confirmation bundle outside candidate/proposer access, with recorded creator and human exposure. Reserve that final-confirmation split for a frozen finalist. Before opening it, record finalist digest, analysis policy and expected task IDs; a failed confirmation ends that campaign or yields DEFER/REJECT. A new campaign must use new confirmation families, not keep testing until it wins.

Maintain a store-level confirmation-use registry keyed by source-family fingerprints and full split digests, not just campaign IDs. Reserve/expose it before dispatch; crash after reservation conservatively counts as exposed. A new manifest/campaign cannot reset that registry or repurpose a previously consulted confirmation set as fresh evidence. Human/operator inspection is also recorded; prior exposure to the optimizer makes that cohort selection-only. No cross-store/global non-exposure guarantee is claimed; domain ownership/provenance must establish any external prior-use claim, otherwise DEFER or label the result descriptive rather than confirmatory.

A known-bad/known-good fixture validates the decision engine; it is clearly tagged as a conformance fixture and never reported as a discovered improvement. A genuine search can legitimately find no improvement. Reconstruct any finalist from its captured configuration and adapter version in an empty directory; do not carry caches or exploration outputs forward. Repeat deterministic correctness for reconstruction consistency, not statistical sample inflation.

Confirmation exposure and reproduction are different operations. Before first exposure, freeze a confirmation session binding the study, original baseline, finalist, evaluator/policy, split and the complete allowed confirmation/reproduction attempt schedule. The registry permits those prespecified attempts for the identical frozen candidate; it forbids adaptive edits, extra attempts after observing scores, or use by a different campaign as fresh confirmation. Successful confirmation can be followed by its scheduled reconstruction on the same bundle; label that evidence reproducibility, not new independent generalization. An interrupted unknown-effect confirmation cannot be replayed automatically. If a new hypothesis/candidate is proposed after exposure, end the old session and use a new campaign with fresh families. A later manual `reproduce` command creates a linked replication record/study with the previously exposed bundle, never overwrites the original terminal finding, and does not create a new-discovery claim.

After this slice works, compare context strategies on genuine trusted Factory bugfix tasks with an independently checked acceptance corpus and the same local open-weight worker/model/runtime. That is the gate for claiming better coding outcomes.

## 6. Architecture and dependency boundaries

### 6.1 Proposed module layout

New implementation paths (not created by this planning task):

```text
crates/ghost-storage/                 # shared low-level record mechanics only
  Cargo.toml
  src/lib.rs
  src/lock.rs
  src/atomic.rs
  tests/record_conformance.rs
crates/ghost-research/                # independent research library
  Cargo.toml
  src/lib.rs
  src/contracts/{mod,study,candidate,trial,finding,metric,policy}.rs
  src/state.rs
  src/ports.rs
  src/budget.rs
  src/evidence/{mod,manifest,receipt}.rs
  src/compare/{mod,deterministic,confirmation}.rs
  src/program.rs
  src/report.rs
  src/adapters/{mod,file_store,artifact_store,local_process,grid_proposer}.rs
  src/evidence/bundle.rs
  src/confirmation_registry.rs
  tests/{contract_validation,state_transitions,budget_admission}.rs
  tests/{store_recovery,evidence_completeness,decision_matrix}.rs
  tests/{local_execution,program_truth,reproduction,cli_journey}.rs
  tests/confirmation_access.rs
crates/ghost-research-cli/
  Cargo.toml
  src/{main,config}.rs
  src/commands/{mod,init,check,run,status,cancel,reproduce,export}.rs
research/context-selection/
  {README.md,benchmark.json,baseline.json,search-space.json}
  {ranker.py,evaluator.py}
  fixtures/{exploration,selection,confirmation}/
  tests/{test_ranker.py,test_evaluator.py}
scripts/verify_research_run.py
```

Files are single-purpose and normally below 300 lines. Split trial/metric types further when they exceed that budget. Two new research crates avoid an unnecessary microservice/crate forest; the additional neutral storage crate is justified by existing Factory and new Research consumers. Adapter modules depend on core ports, never the reverse.

**Dependency direction:** Research kernel -> research contracts/ports; local adapters -> `ghost-storage` / `ghost-process`; optional Factory adapter -> stable Factory worker/slice protocol. No Research dependency on `ghost-api::AppState`, Factory scheduler startup, ATHENA/NOESIS service availability or DMR-X. A binary is independently deployable even when it shares neutral libraries in a monorepo.

### 6.2 Shared storage extraction, not a new Factory authority

Before implementing the Research store, extract only generic OS locking and same-directory atomic byte-record replacement from `crates/ghost-runtime/src/store.rs` into `ghost-storage`. Preserve stable lock filenames, kernel ownership, bounded acquisition, unique temporary names, no foreign-temp deletion, staging sync and explicit durability caveats. Keep Job identity, terminal-regression rules, CAS semantics and scheduling in their existing domain owners.

Use bounded validated record keys, not arbitrary paths. Specify exact platform support and MSRV for `std::fs::File::try_lock`; the current installed toolchain supports the existing store, but downstream compatibility must be verified. If this extraction does not preserve all current store/concurrency tests, stop that card; do not copy private mechanics into Research or rewrite the Factory scheduler to force reuse.

For M0, one snapshot per study is authoritative and includes a bounded append-only logical event sequence, budgets, trial state and evidence references. Every successful transition replaces that snapshot atomically under the study's stable lock and expected revision. Do not maintain an independently authoritative JSONL journal and snapshot without a commit protocol. Reports/TSV/JSONL are rebuildable exports. Immutable raw artifact blobs are separate; a snapshot may reference them only after bounded write, hash and durability checks succeed. Orphan blobs after a crash are retained/quarantined, never treated as completed trials. The confirmation-use registry is a distinct store-level authority; reserve it before marking confirmation runnable. A lost/ambiguous cross-record acknowledgement is conservative exposure, never a reason to release/reuse confirmation data automatically.

Enforce `max_active=1` per configured store with a stable root-runner lock, in addition to the study ownership and short record locks. Two different study IDs cannot evade the serial limit. Separate store roots are a separate operator/resource boundary; do not claim a machine-global concurrency cap from per-root locks. Status/cancellation never require the root execution lock.

The CLI controller holds a **separate stable ownership lock for the campaign lifetime**. A second controller fails busy instead of rerunning it; status/cancel commands use short-lived record locks and do not need the ownership lock. Never unlink either live coordination file. Restart acquires campaign ownership, reloads state and reconciles interrupted attempts; no transparent replay of unknown side effects. Losing the owner lock proves the controller exited, not that every child did. Persist attempt ownership intent before launch and process identity/nonce immediately after launch; a crash in that gap leaves an unknown-effect barrier. Never kill an arbitrary reused PID: verify process birth/identity and owned boundary, otherwise block for explicit operator reconciliation. No new trial starts while an old attempt may still run.

Power-loss survival, tamper-proof storage, network-filesystem locks and distributed exactly-once execution are not M0 claims. Storage checksums detect accidental mismatch, not an attacker who can rewrite both evidence and hashes.

### 6.3 Domain-owned scheduling without duplicate infrastructure

Research needs a study/trial reducer, not a clone of the Factory job scheduler. M0 is a single-controller serial campaign with deterministic phase order. Shared low-level process/storage primitives are reused; research identities and decisions remain owned by Research. A future long-running service can host the same kernel with leases/queue admission. Factory integration submits candidate-building work through an adapter; it does not transfer Research truth into Factory job states.

### 6.4 Injected ports

Define interfaces before implementations:

- `ResearchStore`: create/load/apply transition with expected revision, request cancellation, list/query retained studies. No unversioned arbitrary update operation.
- `ArtifactStore`: bounded put/read by typed digest; verify size/hash; no arbitrary URL dereference or path execution.
- `TrialRunner`: execute a controller-approved plan and return controller-observed process/artifact facts, with cancellation and absolute deadline.
- `BenchmarkEvaluator`: score actual artifacts against a registered benchmark, emit complete per-case receipts, declare trust/isolation capabilities.
- `CandidateProposer`: finite-grid first; optional local model later. Receives allowed exploration summary and search-space contract, not confirmation data or adoption authority.
- `ComparisonPolicy`: pure, deterministic decision over validated baseline/candidate/reproduction evidence.
- `Clock` / `IdSource` / random-seed source: injected for deterministic tests. Wall time is display metadata; monotonic elapsed time governs live deadlines.
- `ConsumerAdapter`: later export a recommendation and receive consumer adoption/rejection/monitoring events. Not in M0's execution authority.

## 7. Contracts, state and truth semantics

### 7.1 Typed records

**StudyPlan:** schema version; request/project ID; falsifiable question/hypothesis; claim scope; `evidence_kind` (`fixture_conformance`, `descriptive_corpus`, `confirmatory_study`); source revision; immutable baseline; benchmark/evaluator/split manifests; ordered metric specifications and units; full expected case/cohort IDs; editable-surface/search-space manifest; execution mode; dependency/environment policy; comparison/confirmation policy; total budgets; owner and approval requirements; visibility/retention classification. Checked-in template init defaults to `fixture_conformance`; upgrading to a confirmatory study requires separately registered admissible confirmation data and provenance, not a user/model boolean alone.

**CandidateArtifact:** unique candidate ID; parent IDs; kind (`config` initially); baseline source identity; captured artifact digest/size; hypothesis and proposer identity; allowed mutation manifest; dependency/environment identity; novelty/dedup key. Candidate digest is computed by the controller from effective bytes, not accepted from a proposal.

**TrialPlan / TrialReceipt:** study/candidate/attempt ID; phase (`baseline`, `exploration`, `selection`, `confirmation`, `reproduction`); seed/order/block; exact input/sample/evaluator/config digests; approved command identity and argument array; resource reservation; start/end monotonic observations; exit/termination status; hashes/byte counts for stdout, stderr and output artifacts; expected/observed case and metric IDs; parsed observations; environment/runtime/model identity; interference/cancellation/unknown-effect flags. For failure/cancellation, each stream records retained-prefix bytes/hash, completeness and observed-byte-count certainty. A missing final count is unknown; a partial log is never parsed as complete evaluation evidence.

**MetricSpec / Observation:** typed name and unit, maximize/minimize direction, aggregation, bounds, expected case IDs, finite value or explicit unavailable reason. Metrics include denominators/coverage and measurement origin. `None` is not numeric zero. Reject duplicate JSON object keys in authoritative metric/receipt inputs; strict structs alone may not catch duplicate keys in nested maps. JSON NaN/infinity and out-of-range values are invalid, not impressive results.

**Finding:** immutable decision ID/version; candidate/baseline/evaluator/policy/split identities; decision and typed reasons; validated observations and effect summary; evidence-kind and exploratory versus confirmatory label; uncertainty method/result; reproduction status; hard-constraint results; known limits/claim scope; evidence references; adoption eligibility; prior/superseding finding references. Fixture-conformance decisions exercise the same decision matrix but are always ineligible for consumer adoption or a claim of discovered improvement. Descriptive fixed-corpus comparisons cannot claim unseen generalization. Narrative text is not authoritative. Repairs create new candidate/attempt IDs; corrections create a superseding finding, never edit historical observations silently.

**Digest identities:** use tagged algorithms (`sha256` for artifacts, declared Git-object format for source), validate literally before lookup. Do not confuse a SHA-256 artifact digest with the existing acceptance contract's 40-character Git object ID, silently pad an ID, or change case to repair malformed identifiers. Freeze exact content and canonical JSON rules; reject unsupported Git object formats instead of lying about compatibility.

### 7.2 Orthogonal statuses

Do not overload process completion with scientific decision or adoption state:

- Study phase: `Planned -> Baselining -> Exploring -> Selecting -> Confirming -> Reproducing -> Complete`; explicit `Blocked`, `Interrupted`, `Cancelled` terminals/pauses according to the reducer.
- Trial execution: `Prepared -> Running -> Succeeded | Failed | TimedOut | Cancelled | Interrupted | InvalidEvidence`.
- Scientific decision: `ADOPT | REJECT | DEFER`; DEFER reasons include insufficient evidence, incomparable environments, unresolved contamination, failed baseline, unsupported measurement and inconclusive effect.
- Consumer adoption: `NotRequested | Proposed | AcceptedByConsumer | RolledOut | RolledBack | Superseded`; no automatic `ADOPT -> deployed` transition.

Every transition requires expected revision and current attempt identity. Cancellation writes persistent intent; before accepting any late result, the controller rechecks that intent/revision. Cancellation wins against stale success. The controller must not infer `Succeeded` from a retained partial artifact or interrupted process.

### 7.3 Decision precedence

The comparator follows these ordered rules; no LLM override:

1. Establish evidence authority/attribution for each asserted fact; block/quarantine a compromised evaluator or evidence chain. Never score either as an improvement. Independently trustworthy controller-observed facts can still support a narrow negative decision even when unrelated metrics are unavailable.
2. Reject a conclusively attributable candidate mutation or hard privacy/security/authorization/resource/behavior violation with its policy and evidence, even if output is partial or the performance baseline failed. This is a scoped negative/policy conclusion, not a comparative quality claim. If attribution or enforcement is unknown, DEFER; do not turn infrastructure failure into candidate inferiority.
3. For comparative quality decisions and any ADOPT, require a valid complete baseline; otherwise DEFER with infrastructure/evaluator reason.
4. For comparative decisions require exact identity/coverage match and observed successful execution of required trials. Missing or incomparable evidence gives DEFER, not a guessed score. Hard constraints cannot be traded for aggregate quality. Negative-decision sufficiency and positive-adoption sufficiency are explicitly separate.
5. Compare only eligible full-fidelity trials. Pruned/partial trials may screen out candidates but cannot establish a full-fidelity ADOPT finding.
6. Apply the predeclared objective, practical-effect threshold and cohort regression policy. A confidently inferior/full-evidence candidate gives REJECT; unresolved near-tie/noise gives DEFER. Exact deterministic ties without another declared objective give REJECT (`no_improvement`).
7. Require frozen-finalist confirmation and fresh reconstruction consistency. Run the original baseline and the frozen finalist on the same reserved confirmation case manifest and pinned environment; explorer-baseline scores are not the confirmation comparator. Freeze finalist selection on the selection split only. Failure/incompleteness prevents ADOPT.
8. ADOPT only recommends the captured artifact for the declared domain/environment/workload scope. Promotion remains separately authorized.

### 7.4 Statistical policy

M0's primary correctness scores are deterministic on a fixed corpus: report exact paired per-query/cohort outcomes and explicitly limit the claim to that corpus. Repeated execution measures reproducibility, not extra independent evidence. Timing is observational only.

For future stochastic model/coding tasks, add a separately tested analysis adapter rather than improvise significance tests. Before searching, freeze practical effect, independent sampling unit (usually repository/task family), paired run/block design, maximum screening attempts, confirmation sample size justified by pilot variance/effect, uncertainty method and treatment of multiple finalists. Separate within-task seed repeats from independent task counts; use task-family clustered analysis where appropriate. No universal three-seed or p-value threshold proves improvement.

Final confirmation occurs on unseen families with no proposal feedback. If considering multiple finalists, record the family of comparisons and multiplicity policy before confirmation; simplest initial policy is one frozen finalist per reserved confirmation cohort. Sequential early stopping requires a declared valid sequential procedure; otherwise use a fixed horizon. If the required sample/compute budget is unavailable, report DEFER.

### 7.5 Budget and resource accounting

Reserve worst-case resources before an attempt, then charge actual observed consumption. Baseline, failed proposal parses, repairs, repeats, confirmation, reproduction and export all count toward appropriate study budgets. A retry must not reset the campaign deadline or silently grant a new budget. Inflight/unknown spend remains reserved until reconciled; no double refund after restart. A live monotonic clock cannot be reconstructed across process restarts: persist charged elapsed time and a campaign wall-deadline/checkpoint, conservatively reserve interrupted elapsed use, and reject clock regression/unknown restart accounting. Restart cannot create fresh time by initializing a new monotonic epoch. Downtime policy is declared explicitly; initial default includes it in the campaign wall envelope.

Admission reserves not only successful output: include bounded stdout/stderr prefixes, worst-case serialization/framing, immutable bundle bytes, maximum snapshot/event growth, same-directory old+new snapshot coexistence, partial/orphan artifacts, emergency terminal/cancel state and a compact diagnostic receipt. Test the byte-bound calculation on Unicode/binary/escaped inputs. If normal evidence capacity is exhausted, stop before dispatch while retaining emergency diagnostic headroom; do not lose the explanation of a quota failure or erase old failed evidence to fund another trial. Export has its own bounded destination budget.

M0 enforces campaign/attempt deadlines while its controller is live, attempt counts, input/cardinality bounds and controller-managed output/artifact-byte caps using approved bounded adapters. Existing `ghost-process` bounds captured streams, not arbitrary filesystem writes or total RAM. Do not claim abrupt-controller-death descendant cleanup or deadline enforcement from Rust Drop alone: Windows job-handle and Unix process-group behavior differ, and a detached/unknown child forces blocked reconciliation. Approved M0 adapters additionally have finite input/cardinality-driven work, not an unbounded candidate loop. Backend support for watchdog/parent-death cleanup is explicitly measured; a required unsupported guarantee rejects the plan. Reject any requested hard RAM/CPU/network/total-disk guarantee unsupported by the selected backend. A trusted-local acknowledgement is required; reported capabilities distinguish enforced, observed and unsupported controls.

Use a configurable pilot envelope, not a made-up measured capacity: one active experiment, zero network/model calls in M0, finite candidate grid, explicit phase deadlines, bounded per-stream output and total evidence reservations. Defaults must be validated against the concrete fixture output sizes. Do not kill unrelated user services to make room. Concurrent source/review work may proceed, but local Cargo/test workloads use one serialized build queue.

## 8. Trust modes, evaluator integrity and privacy

**Mode A: trusted-local config experiments (M0/M1).** Only controller-approved benchmark/ranker programs execute, and candidate changes are data interpreted by a strict bounded schema. Scrub child environments (`env_clear` plus minimal explicit allowlist), preserve native platform requirements, use pinned executable/arguments and current-directory identities. Prefer `python -I`/isolated imports for Python adapters and explicit trusted script paths; do not allow candidate-controlled `PYTHONPATH`, current-directory import shadowing or executable lookup.

Register a bounded immutable **experiment bundle**, not a bag of hashes: capture benchmark/scorer/ranker source bytes, all effective exploration/selection/confirmation dataset bytes, candidate configuration, policy/schema manifests and dependency-lock bytes under role-scoped artifact references. Keep confirmation components out of proposer/ranker exploration views. Declare interpreter/runtime/OS requirements separately; do not copy system Python or promise full OS reconstruction. Execution and reconstruction materialize verified bundle components into a fresh owned workspace. If the qualified interpreter/runtime cannot be re-established, DEFER. Moving/changing the original benchmark directory must not silently change or make the captured candidate incomparable.

This mode reduces exposure but is not hostile-code isolation. Empty env does not stop a host-trusted process reading same-user credential files. Holdout separation is logical/cooperative unless OS capabilities are verified. Never label same-user separate processes as a cryptographic or security boundary.

**Mode B: isolated source-code experiments (M2).** Discovery must qualify an available backend: supported Linux namespace/container/VM or other measured mechanism, default-deny egress, minimal read-only mounts, nonprivileged identity, no Docker socket, no host Git credential/config mounts, bounded CPU/memory/PID/disk, owned descendants and externally controlled cancellation. Containers alone are not a universal escape-proof guarantee; threat model and capability receipt define the claim [S28]. Native Windows process ownership does not satisfy these requirements. Unsupported mode fails closed with no fallback to trusted local.

The evaluator runs outside the candidate's authority. It consumes typed outputs or executes candidate behavior through a controlled protocol. It must not import arbitrary candidate Python into its own trusted interpreter with hidden labels/secrets loaded. Candidate stdout is data, not a command or trusted score. Hash equality before/after is a useful integrity check but not proof no transient tampering occurred; no such security claim until OS boundary and adversarial conformance pass.

Web papers/repositories/agent reports may propose hypotheses but cannot change policy, issue shell commands, select the final evaluator or expand permissions. Discovery downloads are quarantined nonexecuting data; dependency/network/license approval is separate. Findings store source status and distinguish supported claim, hypothesis, observed result and interpretation.

Raw evidence can contain secrets. Maintain bounded restricted raw artifacts locally, generate sanitized public/optimizer views, and record the transformation policy/version. Do not discard failed evidence merely because metadata is missing: retain a quarantined reference with the missing provenance reason and block promotion. Never replay secret-bearing transcripts into a proposer or upload private benchmarks. Deletion/retention exceptions are explicit authorized events/tombstones, not silent history edits.

## 9. Blindspot register: mitigation must have an owner and a test

All entries are **open until the named acceptance test actually passes**. Planning a mitigation is not fixing the runtime. `R` references the build cards in section 10.

| ID / blindspot | Failure that must be prevented | Concrete mitigation and acceptance evidence | Owner / milestone |
|---|---|---|---|
| B01 Self-report/reward hacking | Candidate prints a perfect score without solving tasks | Score captured outputs externally; reject forged score/receipt and nonzero exit despite score | R6,R8,R10 / M0 |
| B02 Mutable effective evaluator | Candidate shadows imports, changes scorer transiently, or controls target-dependent scoring | Config-only v0; pinned scorer registration; no candidate imports in evaluator; later adversarial OS-boundary tests | R5,R7,R16 / M0/M2 |
| B03 Incomplete or fabricated cases | Dropped hard tasks inflate aggregate | Exact expected query/case/metric IDs and digests; duplicate/unknown/missing/truncated receipt fixtures | R1,R6,R8 / M0 |
| B04 Dataset substitution/cherry-picking | Easier synthetic/subsampled data silently replaces intended workload | Controller-owned complete sample manifest; input digest/denominator validation; reordered/omitted dataset test | R5,R6 / M0 |
| B05 Metric substitution | Model picks another unit/objective after seeing results | Immutable ordered MetricSpecs, bounds/units/direction; unknown metric rejected | R1,R8 / M0 |
| B06 Selection/test leakage | Repeated final tests turn holdout into training | Phase-scoped feedback, finalist freeze, confirmation-access event and campaign closure; duplicate holdout-use rejected | R9,R11 / M0 |
| B07 Lucky gains/multiple testing | One good seed or unreported retries yields ADOPT | Full attempt accounting; exploratory/confirmatory labels; fixed finalist horizon; stochastic analysis gate before model-quality claims | R4,R8,R14 / M0/M1+ |
| B08 Pseudoreplication | Repeating same tasks appears like independent evidence | Task-family IDs, seed repeats as separate axis; exact deterministic claims only in M0; no fabricated confidence | R1,R8,R14 / M0/M1+ |
| B09 Environment/cache/order confounding | Thermal/load/provider changes look like progress | Environment identity, fresh reconstruction, paired/randomized blocks when noisy; stale cache and incompatible runtime DEFER tests | R7,R9,R14 / M0/M1+ |
| B10 Aggregate masks regression | Mean recall rises while a critical cohort collapses | Fixed cohort floors/constraints; negative queries/Unicode cases; mean-gain-but-hard-regression rejection | R5,R8 / M0 |
| B11 Wrong oracle | All candidates pass because tests are defective | Independently reviewed labels, known wrong/right/degenerate outputs, seeded defects and scorer mutation audit | R5,R10 / M0 |
| B12 Infinity/zero/empty numerics | NaN, crash zero, empty denominator becomes win | Finite bounded typed values, explicit missing reason, denominator policy, duplicate-key decoder tests | R1,R6,R8 / M0 |
| B13 Async timeout but live compute | Waiting stops while thread/descendant consumes resources | Owned subprocess instead of in-process candidate/thread evaluator; structured retained failure prefixes; timeout/drop/cancel descendant fixtures, unsupported escape cases documented | R7a,R7,R10,R16 / M0/M2 |
| B14 Retry-budget laundering | Repairs reset deadline/spend; missing usage treated free | Persist reservations before dispatch; failed attempts charged; unknown spend retained; restart/double-refund tests | R4,R11 / M0 |
| B15 Split-brain controllers | Two runners execute/finalize the same study | Lifetime ownership lock + short record locks + expected revision/attempt fencing; two-process conflict/stale-success tests | R3,R11 / M0 |
| B16 Crash creates false success | Artifact exists but execution/commit never completed | Explicit prepared/running states, reconciliation barrier, immutable blobs then state reference; failpoints before/after every write/launch | R3,R7,R11 / M0 |
| B17 Artifact escape/TOCTOU | Symlink, junction, path traversal or oversized JSON accesses protected files | Typed IDs, bounded trusted roots, no candidate path fields, reject reparse/symlink paths, open/verify owned artifacts; OS mode required for hostile writers | R2,R6,R16 / M0/M2 |
| B18 Prompt injection/authority creep | Repo/paper/model proposal changes policy or network access | Data-only sources, schema allowlists, scope diff, no executable proposals in M0/M1; hostile instruction fixture does not alter policy | R1,R13,R16 / M0/M1/M2 |
| B19 Ungated auxiliary edits | Prompt/appendix/environment/dependency edits bypass normal gate | Digest the complete effective artifact; immutable runtime/config-policy identities; reject unauthorized auxiliary field/file changes | R1,R6,R13 / M0/M1 |
| B20 Secret/PII leakage | Research memory/replay/report exposes keys/private source | Restricted raw artifacts, sanitized feedback/export, brokered minimum env, synthetic-secret leak tests; no mandatory cloud | R6,R12,R13 / M0/M1 |
| B21 Archive/loop runaway | Same candidates repeat; logs fill disk indefinitely | Finite attempt cap, canonical dedup, bounded evidence admission, stagnation stop, preserve rejection metadata; no automatic deletion | R4,R9 / M0 |
| B22 Proxy-to-product leap | Better retrieval fixture claims better coding/product | Scope-aware findings, downstream Factory acceptance corpus required; report validator rejects unsupported broad claim | R12,R15 / M0/M3 |
| B23 Recommendation equals adoption | ADOPT silently merges/deploys/self-grants privilege | Separate consumer state and explicit export; no remote-writing capability; failure/cancel checks prove main/remote unchanged | R12,R15 / M0/M3 |
| B24 License/supply-chain drift | Copied restricted code or changed dependencies corrupt reproducibility | Source/license registry, conceptual clean implementation, pinned locks and executable digests, no per-trial installs | R0,R1,R7 / M0 |
| B25 Missing provenance thrown away | Failed/unclassified data vanishes or appears authoritative | Preserve quarantined artifact + reason; block promotion until provenance resolved; retention events/audit | R6,R12 / M0 |
| B26 Unsupported containment claimed | Windows Job Objects/worktrees labelled sandbox | Capability receipt distinguishes enforced/observed/unsupported; reject untrusted-code mode until real backend passes | R7,R16 / M0/M2 |

## 10. Implementation sequence: small reviewed slices

### 10.1 Rules for every implementation card

Before editing any existing symbol, run repository-correct impact analysis and report direct callers/processes/risk. Do not use Chimera's index for Ghost Factory. If HIGH/CRITICAL, warn before proceeding. Verify the accepted base and exclusive file ownership; stop on overlap with current Factory work. Before any authorized commit, review changed-symbol scope, `git diff`, staged diff and exact status for secrets/unrelated files.

Each code card follows RED -> minimum GREEN -> refactor -> spec review -> quality review -> controller's consuming check. Steps are deliberately small; card durations are not delivery estimates. New test fixtures may be created; do not weaken existing assertions, increase timeouts to hide defects, or use no-op workers as proof. Commit only if separately authorized, with explicit paths; never `git add .`.

Path convention: unqualified `src/` and `tests/` paths in Research cards are under `crates/ghost-research/`; R2's generic-storage paths are under `crates/ghost-storage/`, R7a's capture paths under `crates/ghost-process/`, R12's CLI paths under `crates/ghost-research-cli/`, and R5/R13 paths are explicitly under `research/`. Integrator owns all module registration/manifests. Each card is split into its listed RED, GREEN, refactor and verification actions; do not treat an entire card as an unreviewed bulk write.

All commands below are future verification commands **after their named artifacts exist**. During this planning task none was run. On this host, reuse working MinGW discovery, one Cargo queue and `CARGO_BUILD_JOBS=1`. Avoid global toolchain/package changes. `--offline` is valid only after required dependencies are actually cached; a new hashing crate may require approved locked dependency acquisition, never a silent paid/cloud fallback.

### R0 — Freeze base, ownership and qualification policy

**Depends:** none. **Scope:** read-only discovery, then an implementation task card; no source edits yet.

- Inspect exact Git status (including untracked/staged paths), active owners, manifests/locks, toolchain, actual available build queue and current accepted receipts. Preserve unrelated WIP; choose a named base that includes completed Factory prerequisites, not current dirty snapshots.
- Discover Ghost Factory code-intelligence configuration and validate its repository identity. Run impact for future extraction symbols only when targeting edits; do not fabricate tool results.
- Define M0's expected suite/file manifest and source-bound receipt format before launching workers. Capture existing process/store regression baseline when implementation is authorized.
- Acceptance: written task card names base, owned paths, prerequisites, baseline failures and no inference/compute spend authorization. If current Factory workers own storage/manifests, queue that extraction instead of racing them.

### R1 — Research contracts and strict validation

**Depends:** R0. **Create:** `crates/ghost-research/Cargo.toml`, `src/lib.rs`, split `src/contracts/*.rs`, `src/ports.rs`; **modify:** root `Cargo.toml`/`Cargo.lock` only by integrator. **Tests:** `tests/contract_validation.rs`.

- RED: reject empty question/objectives, wrong versions/digest formats, duplicate IDs/keys, invalid metric bounds/units, impossible budgets, illegal config fields and unsupported execution mode.
- GREEN: immutable constructors/typed enums and strict decoding; complete phase identity and explicit unknown measurements. Reuse workspace dependencies; do not extend global Factory enums for Research domains.
- Refactor: bounded parsing helpers shared within Research; contract fixtures document wire compatibility.
- Verify: `cargo test -p ghost-research --test contract_validation --locked -- --test-threads=1`; all negative cases fail validation without creating run state.

### R2 — Neutral storage locks and atomic records

**Depends:** R0; may parallel R1 only when root-manifest edits are integrator-owned. **Create:** `crates/ghost-storage/{Cargo.toml,src/lib.rs,src/lock.rs,src/atomic.rs}`, `tests/record_conformance.rs`. **Modify:** `crates/ghost-runtime/{Cargo.toml,src/store.rs}`, root manifests/lock.

- First impact existing `FileJobStore` helper/caller symbols; this is the primary cross-cutting risk. Freeze public/internal contracts before moving code.
- RED: generic record fixture rejects invalid path-like keys, over-limit bytes, held lock/foreign-temp deletion, torn staged record and corrupt read; two real processes cannot own the same record lock.
- GREEN: extract the minimum neutral mechanics; Factory retains its domain identity/CAS/terminal checks and existing wire format. No architecture/store rewrite.
- Verify: `cargo test -p ghost-storage --locked -- --test-threads=1` and `cargo test -p ghost-runtime --locked -- --test-threads=1`, then Factory store/CAS consumers (`ghost-api`) under the serialized queue. Compare existing suite manifest; extraction accepted only with all prior guarantees intact.

### R3 — Research state reducer and authoritative snapshot store

**Depends:** R1,R2. **Create:** `src/state.rs`, `src/adapters/file_store.rs`, `tests/state_transitions.rs`, `tests/store_recovery.rs`.

- RED: invalid transition, stale expected revision, running attempt identity mismatch, terminal mutation, concurrent campaign ownership, concurrent different-study execution under one store root, corrupted snapshot and referenced-missing artifact are rejected.
- GREEN: pure reducer plus one locked atomic study snapshot containing event history, reservations and trial state. Short record locks do not prevent status/cancel while lifetime campaign lock is held.
- Crash tests: fail before/after staging/sync/rename and before/after trial-reference commit. An incomplete artifact stays orphaned; a terminal record cannot be rewritten as success.
- Verify: targeted state/store tests using real child processes for locks, not only threads. Build reports by replay/projection from the same authoritative snapshot, not another state store.

### R4 — Campaign budget admission and cancellation accounting

**Depends:** R1,R3. **Create:** `src/budget.rs`, `tests/budget_admission.rs`.

- RED: exact limit vs overflow, baseline/reproduction consumption, retry resets, unknown usage, double refund, expired campaign, cancellation-before-launch and stale success after cancellation.
- GREEN: deterministic reservation/reconciliation reducer; monotonic live deadline and persistent elapsed/reservation facts. Reserve phase/finalist-confirmation capacity before discretionary exploration so search cannot exhaust verification funds.
- Verify: budget tests use fake clock; integration uses a real cancellation signal. Cancellation prevents further dispatch and preserves evidence; it never deletes the user's work.

### R5 — CPU benchmark/ranker with an audited oracle

**Depends:** R1; can parallel R2/R3 in disjoint new `research/` paths. **Create:** `research/context-selection/{ranker.py,evaluator.py,benchmark.json,baseline.json,search-space.json,README.md}`, fixtures and `tests/test_*.py`.

- RED: independently hand-checked required-span obligations, multiple required sources, tiny-fragment-from-each-file cheating, fabricated context bytes, duplicate/unknown IDs, Unicode byte boundaries, decoys, zero-relevance queries, chunk overlap dedup, missing query and over-budget output. Expected values come from independent fixture labels, not the ranker implementation.
- GREEN: Python standard-library deterministic lexical ranker produces typed selections plus packed context; separate scorer verifies actual source bytes/IDs/ranges and calculates obligation recall/guardrails. Ranker receives phase-appropriate query/source inputs, but not labels or the original confirmation-bundle path. The proposer never receives confirmation queries, labels or score feedback. This is cooperative data separation, not same-user OS enforcement.
- Split audit: family/near-duplicate overlap, data hashes, fixed cohorts and complete sample IDs. Document synthetic provenance; one reviewed corpus version is a limited claim, not broad validity.
- Verify: `python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v`. Run genuine baseline once after pilot setup; do not invent its score in the plan.

### R6 — Bounded artifacts and complete evaluator receipts

**Depends:** R1,R2,R5. **Create:** `src/evidence/{mod,manifest,receipt}.rs`, `src/adapters/artifact_store.rs`, `tests/evidence_completeness.rs`.

- RED: forged candidate score, duplicate/truncated keys, missing cases/cohorts, wrong digest/units, too-large artifacts/JSON, symlink/junction escape, identity mismatch and missing denominator.
- GREEN: controller-captured immutable output/artifact digests, bounded receipt decoder and exact expected-set reconciliation. Add `src/evidence/bundle.rs` with complete captured bytes plus role-scoped references/runtime requirements; hashes alone are not reconstruction data. Hashing uses a maintained Rust SHA-256 crate selected/pinned in the implementation dependency review; do not shell out to an unqualified hash executable.
- Verify: scorer-known-good output accepted, each corruption rejected; receipts carry trust mode and measured/unknown/enforced provenance. Candidate prose and claimed references alone never satisfy evidence.

### R7 — Controller-owned trusted-local execution adapter

**Depends:** R4,R6,R7a. **Create:** `src/adapters/local_process.rs`, `tests/local_execution.rs`; dependency on a backward-compatible richer capture interface in `ghost-process`.

- RED: nonzero exit with perfect stdout, process spawn failure, actual deadline, stdout/stderr flood, future drop, cancellation and owned descendants. Missing output/verification executable does not silently become fixture success.
- GREEN: pinned executable + literal args, minimal explicit environment, fixed working directory, controller-generated input manifest, enforced output limits, external cancellation and own process receipt. Use binary output until decoding policy is known.
- Reject backend capabilities that are required but unsupported. Command execution must not interpolate candidate/source strings into a shell.
- Verify: `cargo test -p ghost-research --test local_execution --locked -- --test-threads=1`; rerun `ghost-process` supervision/capture regressions. This adapter does not need the changing custom streaming-worker implementation; if later reused, T4b quotas/conformance become an explicit prerequisite.

### R7a — Structured failure capture without breaking existing process callers

**Depends:** R0, agreed process/receipt contract; parallel to R5/R6 only in exclusive process paths. **Modify:** `crates/ghost-process/src/lib.rs`; **create:** `src/capture.rs`, `src/receipt.rs`, `tests/failure_capture.rs`. Run impact for `output`, `output_with_limits` and consumers before editing; warn for high risk. This explicit cross-cutting scope must be scheduled around active Factory writers.

- RED: stdout/stderr before timeout, overflow, nonzero exit, cancellation, pipe failure and dropped capture remain available as bounded prefixes with truthful incomplete/unknown flags. A final-looking JSON prefix cannot produce a valid receipt. No behavior/output-limit regression in existing callers.
- GREEN: introduce a structured capture API with an explicit cancellation signal and a caller-provided bounded evidence sink. Return termination reason, optional observed exit/process identity, retained streams and completeness/certainty metadata. Legacy `output`/`output_with_limits` wrappers preserve their `io::Result<Output>` contract while delegating to shared mechanics; do not fork the stream-draining/process-ownership algorithm.
- Persist accepted chunks to the owned bounded sink as they arrive. Intentional cancellation uses the API's signal and yields a terminal capture result, not immediate future abandonment. Unexpected future drop/controller interruption leaves an inspectable partial sink and missing terminal receipt, conservatively reconciled as Interrupted. Do not promise data beyond flushed/persisted prefixes or a synchronous receipt from an async Drop.
- Verify: `cargo test -p ghost-process --test failure_capture --locked -- --test-threads=1`, the entire `ghost-process` suite and consuming runtime/engine/CLI regressions. One queue; complete source/binary identity. R7 cannot be accepted using the current error-only API, which loses captured buffers on timeout/overflow.

### R8 — Pure multi-objective comparison and scoped findings

**Depends:** R1,R6. **Create:** `src/compare/{mod,deterministic,confirmation}.rs`, `tests/decision_matrix.rs`.

- RED: deterministic improvement with complete constraints; tie; genuine regression; mean gain with cohort breach; baseline failure; unknown cost; wrong environment; missing confirmation; failed reproduction; pruned/full-fidelity mismatch.
- Additional RED cases: conclusive candidate quota/scope violation with partial capture and a failed baseline yields a narrow REJECT; the same failure with uncertain attribution yields DEFER. Scheduled frozen-candidate reproduction is permitted, adaptive post-confirmation extra attempts are refused, and a linked manual replication cannot rewrite the original terminal finding.
- GREEN: implement section 7.3's ordered decision rules and typed reasons. No model-generated score weighting. Scope/source/evaluator/policy identities remain in the finding.
- Verify: all decision-matrix branches; a metric-less successful process yields DEFER, and a report cannot broaden a corpus-specific claim.

### R9 — Serial AutoResearch-style program and finite proposer

**Depends:** R3-R8, including R7a through R7. **Create:** `src/program.rs`, `src/adapters/grid_proposer.rs`, `src/confirmation_registry.rs`, `tests/program_truth.rs`, `tests/confirmation_access.rs`.

- RED: baseline missing; baseline/candidate actual run; duplicate candidate; bounded repairs with new identity; no progress; finite-grid exhaustion; evaluator tamper; cancellation at each phase; confirmation data requested during exploration; confirmation set relabelled under a new campaign; crash after confirmation reservation; recorded human exposure.
- GREEN: deterministic serial loop with original baseline, finite proposals, captured candidates, staged screening/selection, frozen finalist and explicit campaign termination. Rejected artifacts remain queryable.
- Verify: source-bound real subprocess journey with actual scorer output, no Factory server/model/GPU. Finite mock/grid proposal source is explicitly labelled non-model/autonomy-substrate evidence.

### R10 — Evaluator audit and deceptive-result conformance

**Depends:** R5-R9. **Create/extend:** dedicated scorer-negative fixtures, `tests/program_truth.rs` and new narrow fixture files if needed.

- Seed wrong selections and a deliberately defective scorer fixture; the audit must show the production scorer catches known-bad behavior and the integrity gate rejects a scorer-version substitution.
- Attempt dataset omission/substitution, unknown IDs, forged score, missing/duplicated metrics, over-budget output, unauthorized config/executable field, poisoned source instructions and metric direction reversal. Remove tool/event telemetry from a deceptive fixture to demonstrate that absent candidate logs never prove correct behavior or complete coverage.
- Verify: every case has explicit expected status/reason and retained failure evidence; exact fixture inventory is reconciled. Good and bad conformance controls are not advertised as research discoveries.

### R11 — Interruption, reconciliation and fresh reconstruction

**Depends:** R3,R4,R7,R9. **Create:** `tests/reproduction.rs`; extend store/program fault fixtures only within assigned files.

- Inject stop at pre-launch intent, after process launch, after output write, before receipt commit, before finding commit and after commit-before-client-ack. Reopen from an empty process with no in-memory state.
- M0 reconciliation never automatically reruns a `Running/unknown-effect` attempt. Verify owned processes are stopped or block; preserve reservation/unknown spend; explicit reviewed rerun creates a new attempt. Exposure alone does not forbid the same session's prescheduled frozen-artifact reconstruction after successful confirmation; an unknown-effect interrupted confirmation remains blocked. Adaptive changes or new hypotheses after exposure require a new campaign and fresh families. Manual replication is a linked record, not mutation of the terminal finding.
- Fresh reconstruction uses the captured experiment bundle and separately qualified runtime, not a mutable worktree/cache or a digest-only reference. Move/modify the original benchmark directory before reconstruction and require the retained inputs/scorer to remain identical; an unavailable qualified runtime gives DEFER. It produces new independent execution receipts with expected equivalence tolerance. Test confirmation-use refusal across distinct campaign IDs and conservative exposure after crash.
- Verify: interruption cannot yield ADOPT; no duplicate execution/late finalization; cancellation wins. Fault tests establish specific crash behavior, not power-loss/distributed guarantees.

### R12 — Standalone CLI, report export and final M0 journey

**Depends:** R9-R11. **Create:** `crates/ghost-research-cli/*`, `src/report.rs`, `tests/cli_journey.rs`, `scripts/verify_research_run.py`; **modify later:** README/docs links and CI test discovery by integrator.

- Proposed commands: `init`, `check`, `run`, `status`, `cancel`, `reproduce`, `export`. Each separates validation from execution; `check` is read-only. No daemon/MCP/dashboard yet.
- `init` assembles a complete study using actual local digests and selected template; it never writes invented placeholder hashes. Checked-in benchmark templates produce `fixture_conformance` studies until a separately admitted genuine confirmation bundle exists. `run` requires explicit trusted-local acknowledgement and bounded store/output paths. Status/list show negative and interrupted findings, not only winners.
- Export JSON and human-readable Markdown include exact trial manifest, sources, metric provenance, trust limitations, scope and reproduction state. Restricted raw artifacts are not indiscriminately attached.
- Establish exit-code contract: 0 for successful requested CLI operation (including a completed REJECT/DEFER study), distinct nonzero for invalid input, execution/integrity failure and interruption; scientific decision is a machine-readable field, not inferred solely from exit code. Harness reconciles both.
- Final verification rebuilds exact source, records immutable binary/source hashes, runs complete expected suites and both genuine campaign and negative journey. With `origin` configured, assert no push/PR/merge; target main remains unchanged. A reviewer inspects evidence completeness and scientific scope.

### R13 — Local open-weight proposer (M1, not required for M0)

**Depends:** accepted M0, actual local inference readiness. **Create:** `research/adapters/local_proposer.py` and dedicated contract tests, Rust adapter module/registration as needed.

- Readiness requires exact local deployment, weight/license identity, quantization/inference parameters, actual structured-response and cancellation probes. A loopback URL or DMR-X model alias is not proof inference is local/open-weight.
- Fixed proposer prompt includes allowed schema and exploration summaries; no label/confirmation data, host credentials, evaluator/policy edits, shell access or new dependencies. Validate proposed configuration and independently capture its digest. Invalid responses count against retry/token/time budget.
- No API-only dependency/cloud fallback. If a local model is unavailable, keep grid mode working and report M1 blocked; do not relabel grid proposals as model research.
- Live acceptance: real model generates admissible candidates, program runs actual CPU trials, duplicate/no-progress stops work, findings match evaluator evidence. Do not require a fabricated improvement; report observed REJECT/DEFER honestly.

### R14 — Stochastic analysis and reproducible model/task experiments

**Depends:** accepted M0/M1 and domain-specific approved workload. **Create:** analysis adapter/test fixtures and a frozen experiment-design manifest; new file locations are chosen with that domain card, not a mandatory heavy stack today.

- Implement paired/block-aware analysis, uncertainty and minimum practical-effect policy from a pilot. Test against independently computed small datasets and known null/regression/noise cases; verify no pseudoreplication or best-seed cherry-picking.
- Pin effective model/runtime/tool/dependency identities. Separate exploration/selection/confirmation, sample unit and multiplicity. Unknown deployment/version breaks comparability; require fresh baseline or DEFER.
- No speed/general-capability claim until sufficient independent samples and suitable workload scope exist. Optuna/pruning integration remains an optional search strategy with identical evidence and budget accounting.

### R15 — Factory consumer adapter and downstream usefulness (M3)

**Depends:** M0 accepted; required local worker/backend and acceptance contracts actually qualified; R14 if stochastic claims are made.

- Implement a narrow adapter that turns a scoped Finding into an immutable Factory BuildContract/proposal, not a direct main edit. Bind candidate/config/policy digests and require domain approval.
- Use Factory as a candidate builder where useful; Research's study/metric authority stays independent. Record Factory job identity as external execution provenance, not the primary study state.
- Benchmark genuine trusted repository tasks with hidden acceptance scenarios, same worker/conditions and paired outcomes. Track interventions, escaped defects, resources and no-op patches, not just test exit code.
- Acceptance: consumer can accept/reject a recommendation, verify it separately, preserve rollback version and record the outcome. Research still runs when the Factory server is unavailable. Production merge/deploy is separately authorized.

### R16 — Isolation and source-mutation experiments (M2)

**Depends:** M0 accepted and an independently qualified available backend; can precede R15 where generated source needs containment.

- Discovery card compares actual host options/cost/permissions; do not install WSL/Docker, change security settings or use paid remote compute without approval.
- Implement one backend first with independent evaluator process/identity, read-only datasets, default-deny network, no host credentials, quota/cancel enforcement and typed artifacts. Source worker cannot edit its benchmark, governance, evidence store or kill switch.
- Adversarial conformance uses synthetic secrets, transient scorer tamper/import shadowing, reparse/symlink paths, output/disk/PID floods, detached descendants and egress attempts. Unsupported controls block source mode; no trusted-local fallback.
- Pin code/runtime/image/dependency digests; compare original baseline and candidate in the same qualified envelope. This gate permits bounded source experiments, not broad self-modification or production privileges.

### 10.2 Dependency waves and parallelism

```text
R0 -> R1 ---------------------> R4 -> R7 -> R9 -> R10/R11 -> R12 (M0)
  \-> R7a (failure capture) ---------/
  \-> R2 -> R3 ---------------/      /     /
       R5 (after R1) -> R6 -> R8 -----/-----/

M0 -> R13 (M1 local proposer)
M0 -> R16 (M2 isolated source)
M0/M1 + R14 + qualified Factory -> R15 (M3 useful adoption)
```

The diagram is a summary; the explicit Depends fields are authoritative. In R9, all R3-R8 are complete. Build contracts/test expectations first; then benchmark and neutral storage source can progress in disjoint lanes. Integrator alone owns root manifests, lockfiles, public registration and existing storage extraction. Maximum two writing lanes initially, one build/test queue; measure accepted throughput before expanding. No plan grants permission to spawn a permanent unattended fleet.

## 11. Verification and observable delivery gates

### 11.1 Commands for the completed M0 implementation

These are acceptance commands to implement/support, not claims that they run today. Execute from the Ghost Factory project root under the single approved build queue. The smoke harness creates fresh temporary paths and reconciles exact identities/case manifests; no reuse of older receipt directories.

```bash
export CARGO_BUILD_JOBS=1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p ghost-storage --locked -- --test-threads=1
cargo test -p ghost-research --locked -- --test-threads=1
cargo test -p ghost-research-cli --locked -- --test-threads=1
cargo test --workspace --locked -- --test-threads=1
cargo build -p ghost-research-cli --locked
python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
python -m unittest discover -s tests/python -p 'test_*.py' -v
```

Build/test receipts must identify exact source snapshot, toolchain, dependency lock, binary hashes, expected suite inventory, executed cases, ignored/skipped cases and exit status. No addition of overlapping test totals across runs. The full existing workspace/Python gates still matter because neutral storage extraction can affect the Factory. Existing TypeScript build remains part of repository qualification if shared manifests/CI integration are touched; do not assert it passed from an old receipt.

Define the CLI package's binary name as `ghost-research`. Proposed manual discovery/smoke interface:

```bash
cargo run -p ghost-research-cli --locked -- --help
cargo run -p ghost-research-cli --locked -- init \
  --template context-selection-v0 \
  --benchmark-root research/context-selection \
  --output research-study.json
cargo run -p ghost-research-cli --locked -- check --manifest research-study.json
cargo run -p ghost-research-cli --locked -- run \
  --manifest research-study.json \
  --store .ghost-research/local-smoke \
  --allow-trusted-local
```

Those output paths are illustrative new local files; init/run must refuse accidental overwrite and the test harness uses unique temporary directories instead. A successful completed command may return a genuine REJECT/DEFER; inspect the decision field and complete evidence. The final automated harness invokes the built immutable binary (native `.exe` on Windows), records source/binary identity and checks:

- baseline and candidate programs actually executed and emitted independently checked selections;
- all planned cases/metrics, confirmation and reconstruction receipts exist with matching identities;
- recommendation has no authority to mutate the target repository/remote;
- malformed/evaluator-tampered/nonzero/flood/cancel/interrupted runs never produce ADOPT;
- a second process cannot own the same study; stale attempt result cannot finalize;
- the same study/report remains inspectable after controller restart;
- real search and deliberately constructed conformance controls are distinctly labelled.

### 11.2 Milestone acceptance matrix

| Gate | Evidence required | Claim allowed | Claim not allowed |
|---|---|---|---|
| M0 substrate | Complete locked suites, CPU subprocess experiment, complete receipts, negative/fault checks, fresh reconstruction | Standalone bounded trusted-local research engine works on this corpus | Autonomous model research, hostile-code isolation, useful Factory improvement |
| M1 autonomous proposer | Actual local weight/deployment readiness, model-generated candidates, bounded live loop and honest finding | This local proposer can drive the experimental loop | All local models work, broad scientific discovery or guaranteed gains |
| M2 source isolation | Backend capability receipts and synthetic-secret/egress/filesystem/PID/quota/evaluator conformance | Source experiments can run within the specifically verified threat model | Universal sandbox security or self-approved policy changes |
| M3 ecosystem usefulness | Real downstream Factory task corpus, independent checks, stochastic analysis where needed, consumer-approved immutable proposal | A scoped recommendation transfers to the measured downstream workload | General coding superiority, unattended production or automatic deployment |
| M4 discovery/programs | Approved-source provenance, dedup/relevance, research knowledge search and budgeted programs | Useful persistent ecosystem research requests/findings | Crawling/execution without permissions or novelty from citation count alone |
| M5 recursive research | Protected meta-benchmark, downstream gains net of search cost, independent authority and rollback | Measured improvement in this research process | Intelligence explosion, unbounded self-modification or self-granted authority |

## 12. After the first working slice

1. **Persistent research knowledge:** local indexed search over candidates, hypotheses, failed attempts, findings and supersession. Explicitly distinguish observation from interpretation and external unverified reports. NOESIS integration stays optional; the laboratory must retain its own minimum evidence.
2. **Discovery:** approved repository/paper/model releases -> nonexecuting source registry -> relevance assessment -> proposed request. Deduplicate by source/artifact identity, track dates/retractions/license and connect claim-to-source support. A scout cannot schedule unbounded compute or change evaluator authority.
3. **Program search:** add bounded ablation, parameter samplers, parent archive diversity and optional island/tree policies only after serial throughput and evaluator validity are measured. Search policy can choose among admitted experiments, not grant itself budgets. Keep cheap-screen and final-fidelity semantics distinct.
4. **API/MCP:** host the accepted research kernel in a separate process. Implement a narrow authenticated `submit/status/cancel/experiment.get/finding.search/artifact.get` surface and versioned client. Do not build another authority inside Factory AppState. Validate quotas, exposure, authenticated principal/data scope and request dedup before remote use.
5. **Scientific/ML adapters:** optional pinned Python environment for training/retrieval/model benchmarks. Only then add an AutoResearch training adapter on a verified NVIDIA/CUDA host; account for data download, warmup, training, evaluation and inference/proposal costs separately. Holdout and model artifact evaluation remain independent.
6. **Controlled self-improvement:** bounded skills/context/workflow candidates first. Only after downstream validity, introduce research-strategy candidates scored by an untouched meta-benchmark. Candidate-proposing/evaluation-policy changes cannot self-approve; PR #8 remains the governance reference.

The broader system can serve DMR-X routing, NOESIS retrieval, ATHENA delegation and other consumers, but the first release does not pretend to implement all their adapters. No paid service, cloud API-only model or foreign runtime becomes a mandatory dependency.

## 13. Decisions, tradeoffs and unresolved prerequisites

### Chosen defaults

- **Rust owns durable research truth; Python is a bounded workload adapter.** This follows the existing Rust authority while avoiding forced Rust implementations of scientific tools.
- **Develop in the existing monorepo, deploy independently.** Shares tested low-level libraries without making the Factory server a prerequisite. A repository split can occur later if release cadence requires it.
- **CLI + serial campaign before service/UI.** Makes the first result observable and avoids scheduler duplication.
- **Config-only CPU workload before source/GPU research.** Exercises the real loop while keeping the first mutation surface nonexecuting and deployment assumptions small.
- **Neutral storage extraction before a second lock implementation.** Adds a bounded cross-cutting task, but avoids private-code copying and fake Factory jobs. Its regression risk is contained by an independent card and existing Factory conformance gates.
- **Fixed-corpus scoped scores first; stochastic analysis later.** Prevents ad hoc p-values and a false implication that repeated deterministic fixtures prove generalization.
- **Recommendation separate from adoption.** A laboratory finding never automatically modifies production or its own authority.

### Gates requiring discovery rather than guesses

- Accepted Factory base and existing owner availability; current checkout is dirty and evolving.
- Repository-correct impact tooling and correct Ghost index before any existing-symbol edit.
- Standard-library file-lock MSRV/platform tests; Windows directory fsync/power-loss limitations remain explicit.
- Hashing dependency version/cache/license review; no lockfile or package installation was performed by this plan.
- Benchmark oracle review and family splits; approve the initial conservative corpus-specific comparison defaults or freeze alternatives before search. An exploration-only pilot calibrates resource limits, not final-holdout-selected thresholds. No baseline numbers are invented.
- Actual available local open-weight model and inference resources; no GPU, model-server readiness, Docker/WSL availability or cost capacity was assumed.
- Real isolation backend before generated source runs; trusted worktrees/process guards do not satisfy it.
- Privacy/ownership authorization before real repository corpora or transcript-derived tasks are used.
- Publication, hosted CI run/readback, remote service exposure, spending, merges and deployment each need their own approval. This request authorizes a plan document only.

Do not give an overall percentage or calendar promise from test/file counts. Progress is each acceptance gate with exact receipts and limitations.

## 14. Source registry and verification scope

**Evidence rule:** the links below were actually read during this research unless explicitly marked failed/recovered. Repository README results remain author claims; source observations are not independently reproduced benchmark outcomes. Sources can change; re-pin any adopted code/dependency before implementation.

### Local references

- **L1:** `docs/GHOST-RESEARCH.md`, canonical standalone research lifecycle, requests, evidence and adoption boundaries.
- **L2:** `Cargo.toml`, current seven-crate workspace/dependency conventions.
- **L3:** `crates/ghost-process/src/lib.rs`, bounded output and process ownership implementation.
- **L4:** `crates/ghost-runtime/src/worker/adapter.rs`, worker/kill interfaces.
- **L5:** `crates/ghost-core/src/worker.rs`, runtime budgets, usage and non-authoritative final prose.
- **L6:** `crates/ghost-runtime/src/store.rs`, file-store locking, atomic replacement, CAS and durability caveats.
- **L7:** `crates/ghost-core/src/evolution.rs`, existing deterministic evolution contracts.
- **L8:** `crates/ghost-core/src/evaluator.rs`, declared evaluator-independence port.
- **L9:** `crates/ghost-core/src/acceptance.rs`, criterion-evidence claims and completeness checks.
- **L10:** `crates/ghost-runtime/src/workspace.rs`, local workspace/size implementation.
- **L11:** `crates/ghost-api/src/state.rs`, Factory application/scheduler ownership.
- **L12:** `.github/workflows/ci.yml`, platform gates; inspected, not executed.
- **L13:** `docs/CAPABILITY-EVOLUTION-FABRIC.md`, bounded mutations and independent protocol.
- **L14:** `docs/ROADMAP.md`, broader architecture milestones.
- **L15:** `tasks/plan.md`, active/historical implementation overlays.
- **L16:** `tasks/todo.md`, current checklist caveats.
- **L17:** https://github.com/danny-dis/ghost-factory/pull/8 and its `docs/RECURSIVE-SELF-IMPROVEMENT.md` fetched with authenticated GitHub read.
- **L18:** https://github.com/danny-dis/ghost-factory/pull/9, live full description and files inspected.
- **L19:** https://github.com/danny-dis/ghost-factory/pull/7, live design description/files inspected.
- **L20:** https://github.com/danny-dis/ghost-factory/pull/6, live design description/files inspected.

### External primary sources

| ID | URL actually read | Evidence/use and fetch status |
|---|---|---|
| S1 | https://github.com/karpathy/autoresearch | Official repository/search and README; read. GitHub commit API pinned master to `228791fb499afffb54b46200aca536f79142f117` |
| S2 | https://raw.githubusercontent.com/karpathy/autoresearch/228791fb499afffb54b46200aca536f79142f117/program.md | Full pinned protocol; direct HTTP 200; SHA-256 `86cf987a5c381e46eefe0d0a82765223fd766d8d7acdc2afacfbbce15ecacece` |
| S3 | https://raw.githubusercontent.com/karpathy/autoresearch/master/prepare.py | Fixed data/evaluator/constants; full text read |
| S4 | https://raw.githubusercontent.com/karpathy/autoresearch/228791fb499afffb54b46200aca536f79142f117/train.py | Direct HTTP 200; editable runtime, seed, warmup accounting and score call/output; SHA-256 `2954175f4ac42ad65164aef40910ef953789abcd05a5cc886ac9ba5a00814414` |
| S5 | https://raw.githubusercontent.com/karpathy/autoresearch/master/pyproject.toml | CUDA/PyTorch dependency requirements; read, not installed |
| S6 | https://github.com/microsoft/RD-Agent and https://raw.githubusercontent.com/microsoft/RD-Agent/main/README.md | Research/development/scenario architecture; read; claims not independently replicated |
| S7 | https://raw.githubusercontent.com/SakanaAI/AI-Scientist/main/README.md | Template experiment pipeline and execution/security warning; read |
| S8 | https://raw.githubusercontent.com/SakanaAI/AI-Scientist-v2/main/README.md and https://arxiv.org/abs/2504.08066 | Tree/manager/seed/debug mechanisms and reported scope; read |
| S9 | https://raw.githubusercontent.com/SakanaAI/AI-Scientist/main/LICENSE | Direct HTTP 200; custom Responsible-AI-derived source license/disclosure restrictions; do not assume permissive-copy compatibility |
| S10 | https://raw.githubusercontent.com/SamuelSchmidgall/AgentLaboratory/main/README.md and https://arxiv.org/html/2501.04227v2 | Phases, co-pilot/checkpoint and self-evaluation limitations; read |
| S11 | https://arxiv.org/abs/2503.18102 | AgentRxiv shared research memory and study scope; read |
| S12 | https://deepmind.google/blog/alphaevolve-a-gemini-powered-coding-agent-for-designing-advanced-algorithms/ | Official evaluator/evolution mechanism and author-reported applications; read |
| S13 | https://raw.githubusercontent.com/codelion/openevolve/main/README.md | Read; repository now points to `algorithmicsuperintelligence/openevolve`; no claim of full determinism adopted |
| S14 | https://raw.githubusercontent.com/algorithmicsuperintelligence/openevolve/main/openevolve/evaluator.py | Full direct HTTP 200; imports, direct executor-thread timeout and cascade behavior inspected; SHA-256 `0b14a5b3b145f4b2d808aad3ef3dcea830d22f69d9113400abac62f1d74075fb` |
| S15 | https://raw.githubusercontent.com/jennyzzt/dgm/main/README.md and https://arxiv.org/abs/2505.22954 | DGM implementation/paper entry points and archive scope; read through primary research lane |
| S16 | https://raw.githubusercontent.com/jennyzzt/dgm/main/DGM_outer.py | Direct HTTP 200; parent selection/archive/resumption implementation; SHA-256 `239bc76f0e1b78210b8f7b3757b1082f6ca07db3537d6af50a45bf97709795ed` |
| S17 | https://raw.githubusercontent.com/microsoft/SkillOpt/main/README.md and https://arxiv.org/abs/2605.23904 | Frozen-agent skill optimization and paper claims; read |
| S18 | https://raw.githubusercontent.com/microsoft/SkillOpt/main/docs/guide/configuration.md | Direct HTTP 200; forced gate disable and appendix-bypass settings; SHA-256 `d2b8cd5f8eb9fb19bc11d8616335c9de13e1c438abfd50849ab388a4666874e0` |
| S19 | https://raw.githubusercontent.com/microsoft/SkillOpt/main/docs/guide/training-loop.md | Current/best distinction and optional ungated slow update; read |
| S20 | https://raw.githubusercontent.com/optuna/optuna/master/tutorial/10_key_features/003_efficient_optimization_algorithms.py | Direct HTTP 200; sampler/pruner mechanics; recovered from blocked rendered docs |
| S21 | https://mlflow.org/docs/latest/ml/tracking/ | Runs, experiments, artifacts, dataset/model provenance; relevant sections read |
| S22 | https://raw.githubusercontent.com/treeverse/dvc.org/main/content/docs/user-guide/experiment-management/running-experiments.md | Direct HTTP 200; pipeline/queue/temp-copy/cache semantics; recovered full raw text after narrow page extraction |
| S23 | https://research.google/blog/accelerating-scientific-breakthroughs-with-an-ai-co-scientist/ | Official hypothesis/roles/tournament/expert validation and limits; recovered valid primary URL |
| S24 | https://arxiv.org/html/2509.08713v2 | Primary methodological pitfalls, qualified findings and full-trace auditing rationale; introduction/results sections read |
| S25 | https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/ | Primary benchmark-oracle/contamination audit; sampled-subset limitations retained |
| S26 | https://www.itl.nist.gov/div898/handbook/pri/section3/pri332.htm | Blocking nuisance factors; read |
| S27 | https://www.itl.nist.gov/div898/handbook/pri/section3/pri331.htm | Randomizing experimental treatment order; read |
| S28 | https://www.anthropic.com/engineering/claude-code-sandboxing | Official OS filesystem+network isolation explanation; full readable content and direct HTTP 200 retrieved; not a Windows support claim |
| S29 | https://arxiv.org/abs/2607.15524 | Recursive Harness Self-Improvement abstract/paper scope; read, not used to assert Ghost downstream gains |
| S30 | https://arxiv.org/html/2505.22954v3 | Direct HTTP 200; full primary paper retrieved and Appendix H objective-hacking example inspected; hidden checker defeated through altered logging evidence |
| S31 | https://arxiv.org/html/2506.13131v1 | Direct HTTP 200; primary AlphaEvolve method sections on task specification, cascades, diverse program database and distributed pipeline inspected |

### Fetch failures and exclusions

- `https://raw.githubusercontent.com/SakanaAI/Darwin-Godel-Machine/main/README.md`: returned literal 404 content despite extraction lacking an error. Recovered the actual primary repository `jennyzzt/dgm`; never cited the wrong URL as evidence.
- `https://www.anthropic.com/engineering/sandboxing`: extraction failed. Recovered `/engineering/claude-code-sandboxing` and read the real article.
- `https://docs.optuna.org/en/stable/tutorial/20_recipes/003_attributes.html`: extraction reported blocked/private-network target. No bypass attempted; read public repository tutorial and independently reachable primary docs in research lane instead.
- `https://deepmind.google/discover/blog/accelerating-scientific-breakthroughs-with-an-ai-co-scientist/`: page-not-found content. Recovered the actual Google Research article.
- Several raw-source extractions returned suspiciously narrow snippets. Pinned Karpathy protocol/training, OpenEvolve evaluator, SkillOpt configuration, DGM outer loop and license were re-fetched directly with HTTP status/byte hashes. Search snippets/marketing mirrors are not proof of a mechanism.
- Name collision: other platforms/papers also call themselves AutoResearch. This plan's starting point is specifically Karpathy's repository; similarly named commercial sites are excluded as authoritative sources.

## 15. Plan review and implementation handoff

Fresh-context adversarial reviews scrutinized scientific/evaluation and operational/code boundaries. Actionable findings are incorporated in required-span scoring, explicit negative-query abstention, same-split baseline confirmation, cross-campaign confirmation exposure, retained experiment bundles, restart/orphan accounting and a new structured partial-output capture prerequisite. The final delta review additionally identified decision-precedence and confirmation-versus-reproduction ambiguity; sections 5.3/7.3 and R8/R11 now separate conclusive negative evidence from ADOPT requirements and prescheduled frozen reproduction from adaptive holdout reuse. A separate repository-mapping research pass timed out and is not counted as completed review evidence; the relevant implementation boundaries were directly read by the author. A different-model CLI second opinion is optional and has not been run or authorized. This review is not permission to edit runtime source or a claim that future tests pass.

The first authorized build batch is **R0 -> R1, with R5 benchmark work parallel to the separately reviewed R2 storage extraction**. No source execution or inference purchase is needed to get the substrate working. R3-R12 complete the real M0 journey; R13 then establishes actual local-model research rather than a renamed mock.

**Delivery truth:** this document is a plan. The blindspots have mitigations and test owners, not implemented fixes. Runtime acceptance, scientific improvement, local model readiness, isolated execution, published CI and ecosystem adoption each remain their own observable gate.
