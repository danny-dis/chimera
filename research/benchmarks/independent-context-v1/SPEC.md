# Draft specification: independently labelled context-selection benchmark v1

**Status: offline intake tooling implemented under the subsequent continuation request; actual independent data, protocol freeze and comparative execution remain pending. Not a completed benchmark or a preregistered experiment.**

Current executable slice: [PACKET-FORMAT.md](PACKET-FORMAT.md). Actual evidence and remaining boundaries: [OFFLINE-INTAKE-STATUS.md](OFFLINE-INTAKE-STATUS.md). The preparation verification in section 8 below is historical; the linked status records the later implementation and synthetic compatibility run.

Prepared against local checkpoint `2656f60eef42ff906d3c62dcf7aff75490bc6162`, branch `feat/ghost-research-m0`. The user selected benchmark preparation with **no inference**. This packet contains static baseline configurations, empty annotation/provenance forms and a proposed experiment contract. It contains no independently labelled source corpus, no hidden confirmation set, no campaign results and no scientific-gain claim. Approval must precede implementation of the orchestration/converter and any scoring on new data.

## 1. Assumptions and objective

Assumptions proposed for approval:

1. Keep the current workload: configuration-only retrieval of exact evidence from frozen software source/documentation. Do not broaden this into code generation, medical fact verification or Factory adoption.
2. Prefer new human-curated, independently double-labelled repository material over relabelled synthetic fixtures. Actual curator/annotator identities and source snapshots are not yet available.
3. Use a small, descriptive first study on this CPU host, with equal search-evaluation caps. This is not a powered population-level or model-superiority study.
4. Restrict both methods to the same small declared configuration domain. Keep the registered ranker/scorer and all existing manual-grid and cancellation rules unchanged.
5. No model/dependency installation, downloads of weights, paid calls, inference, push, merge or deployment follows from this preparation. Any future model-backed arm needs separate authorization.

Question for the later experiment: does feedback-conditioned model configuration search find a frozen configuration that retrieves more complete evidence than a budget-capped, non-AI search on independent confirmation data, without cohort or negative-query regressions?

Preparation success means a reviewable contract, a reproducible non-AI candidate schedule and usable blank annotation forms. **Execution readiness additionally requires genuine source/label provenance, frozen manifests and implemented/tested budget/domain/finalist orchestration.**

## 2. Source-backed compatibility findings

The current implementation imposes these real constraints:

- `research/context-selection/protocol.py::validate_manifest`: schema v1; exactly 512 context bytes; at most 256 sources and 128 queries; both positive and negative queries; exact UTF-8 byte intervals and literal `sha256:`-prefixed source digests. Unknown fields are rejected.
- `research/context-selection/evaluator.py::covers` / `evaluate`: complete coverage of every listed obligation; macro recall over positive queries; negative false positive means any nonempty packed context for a negative query. Obligations are AND, not alternative evidence sets.
- `research/context-selection/ranker.py::admit_work`: at most 50,000 conservative window visits. Configurations do not authorize arbitrary source/code execution.
- `crates/ghost-research/src/confirmation_registry/validation.rs::AdmissionManifest::validate`: exploration, selection and confirmation must be pairwise disjoint in source digests, task families and case IDs. A two-split design is insufficient. Names alone cannot establish semantic independence.
- `crates/ghost-research/src/program/bundle.rs::init_with_policy`: registered script bytes must match; finite-grid campaigns admit no more than 16 candidates; current limits include a one-hour campaign and 30-second per-trial ceiling.
- `crates/ghost-research/src/program/runner.rs::campaign`: selection requires strict macro-recall and satisfied-obligation improvement, with no positive-cohort recall or aggregate negative false-positive regression. Highest macro recall wins; equal-recall eligible candidates retain first occurrence. Nonpaired execution reconstructs its selected configuration.
- `crates/ghost-research/src/program/confirmation.rs`: one frozen baseline/finalist confirmation pair, followed by finalist reconstruction. Independent search arms must not each consume the same holdout in separate sessions.
- `bundle.rs`, `confirmation.rs`, `program/context.rs` and `runner.rs` currently construct fixture-conformance plans/provenance/reports. `compare.rs` explicitly refuses confirmatory-study acceptance. **Changing dataset files does not lift those claim restrictions.** A separately reviewed provenance/evidence path is needed before the program can issue qualified non-fixture findings; this packet does not implement it.

The repository's `ghost-research` graph was refreshed index-only to checkpoint `2656f60`; final `gitnexus status` reported up to date. No existing function/class/method was modified, so no symbol-edit impact gate was invoked. Future converter/runner changes require exact-symbol impact analysis before edits.

## 3. Independent data and labelling contract

Primary route: independent human curation of immutable, licensed software source/documentation, with two independent human annotations per query and recorded adjudication. See `LABELLING.md` for operational instructions. Forms are deliberately empty; no identities, offsets, timestamps or agreement rates have been invented.

Proposed allocation:

- Exploration: 16 queries — 12 positive, 4 negative.
- Selection/development: 32 queries — 24 positive, 8 negative.
- Confirmation: 32 queries — 24 positive, 8 negative.
- Total: 80 queries. Positive cohorts: lexical decoys, multiple required sources, Unicode/identifier handling and longer-document evidence. Exploration has three positives per cohort; selection and confirmation each have six.

Per split: at least two unrelated repository lineages, at most 64 nonempty source documents, at most 32,768 total UTF-8 text bytes and at most 16,384 bytes per source. These are proposed study limits, not changes to product admission bounds. Verify actual conservative work estimates for every configuration before scoring. Failure means revise the draft before freeze, not silently omit data or widen runtime limits after outcomes are known.

Freeze repository URLs, full commits, original paths, licenses, exact text representation and source digests before annotating byte spans. Record any transformation from raw source to the manifest. Keep fork/copy lineages, near-duplicates, shared source content and related task families within one split. Do not manufacture split separation by adding prefixes to identifiers.

Positive obligations must represent a unique required evidence set that is feasible within 512 bytes including packing separators. Exclude and record ambiguous alternative-rationale cases rather than changing AND semantics. Negatives require two independent corpus-wide absence reviews; an unjudged public pair is not a negative.

Confirmation material remains with a separate custodian and outside optimizer workspaces. Do not put confirmation queries, labels or source text in this preparation directory, prompts or progress reports. This is procedural access control on a same-user host, not hostile-process isolation. Record any prior public/model/operator exposure honestly; public annotations may be independent of the optimizer while still being model-training-contaminated or previously seen.

### Public-data alternatives considered, not adopted

- **CodeSearchNet:** official human relevance judgments are realistic query/snippet pairs with 0–3 relevance labels. They are not exact mandatory byte-span annotations or exhaustive corpus-wide negatives. The official challenge uses NDCG, not the current scorer. A bulk download and automatic score-to-obligation conversion is not approved by this draft. Source-code licenses are separate from the repository code/docs license.
- **SciFact:** expert claims have sentence rationales, including multiple alternative rationales. This is a different scientific-text task. Flattening its alternatives into mandatory spans would alter the task, and a missing cited-document rationale does not prove absence across an arbitrary corpus. The official license separates claims/annotations (CC BY 4.0), abstracts (ODC-By 1.0) and code (Apache 2.0); do not substitute a stale secondary dataset-card license.

Authoritative sources retrieved during preparation:

- https://github.com/github/CodeSearchNet#human-relevance-judgements
- https://github.com/github/CodeSearchNet#licenses
- https://github.com/allenai/scifact/blob/master/doc/data.md
- https://github.com/allenai/scifact/blob/master/LICENSE.md

No dataset was imported or converted. Selecting either alternative requires a revised, approved task/metric/provenance contract, not a silent substitution for software evidence retrieval.

## 4. Frozen non-AI baseline and common domain

The initial incumbent in `baseline.json` is the shipped configuration:

```json
{
  "case_sensitive": false,
  "path_weight": 2,
  "body_weight": 1,
  "min_match_score": 0,
  "chunk_bytes": 128,
  "overlap_bytes": 16
}
```

Proposed common search domain:

- `case_sensitive`: false or true.
- `path_weight` and `body_weight`: each one of 0, 1, 2, 4; not both zero.
- `min_match_score`: one of 0, 2, 4, 8.
- `chunk_bytes`: one of 64, 128, 256.
- `overlap_bytes`: one of 0, 16, 32.

There are 1,080 configurations including the incumbent. Freeze the same domain for both arms. The kernel's general config validator permits a wider domain; **the proposed experiment-domain gate is not implemented by these files**. A future harness must check domain membership before candidate workload dispatch. Out-of-domain/malformed/duplicate model proposals consume their proposal slot; they do not receive replacement slots or a hidden retry budget.

`nonai-search-space.json` contains 16 unique, non-incumbent configurations, chosen without seeing any source labels or scores:

1. Enumerate all valid domain configurations; exclude the exact incumbent.
2. Serialize each with Python `json.dumps(config, sort_keys=True, separators=(',', ':'))`, encoded UTF-8. Fields/values are ASCII.
3. Hash `seed UTF-8 || NUL byte || canonical config UTF-8`, using SHA-256 and seed `ghost-research-context-v1-nonai-01`.
4. Order by ascending hexadecimal digest, then canonical bytes as tie-break. Retain the first 16.

This is a deterministic hash-ranked sample without replacement, not an empirically proved random distribution or optimized grid. Do not change the seed after scoring. Select the baseline arm's winner by the same eligibility and tie rules used for the model arm; if nothing improves the incumbent, freeze the incumbent and retain that no-gain result.

Do not treat these files alone as a runnable campaign. They intentionally omit `benchmark.json` and registered scripts, and the candidate file is named `nonai-search-space.json` rather than a live bundle's `search-space.json`.

## 5. Budget matching and performance accounting

Future search-arm caps:

- One initial incumbent evaluation per arm.
- At most 16 search proposal/candidate slots and 16 candidate evaluations per arm.
- Same 512-byte context limit, compiled selection manifest, evaluator bytes, interpreter identity, hardware and execution settings.
- One hour per arm and 30 seconds per workload trial, no automatic retries or replacement slots after failures/unknown effects.
- Model Stop may end its arm early; disclose actual attempted, admitted and evaluated counts. Equal caps are not equal actual consumption.

The non-AI arm uses its frozen candidate order. The model arm may condition only on permitted development feedback, within the same approved domain. Independent labelling, exclusions and confirmation access are not available to either optimizer.

Account for final verification separately from search opportunities: the current nonpaired runner may perform a development reconstruction; the joint confirmation bridge needs fixed-input validation plus paired holdout evaluation and reconstruction. Declare every extra dispatch before execution and charge both arms' verification work explicitly. Do not count a repeated deterministic reconstruction as another independent sample.

Report measured candidate-evaluation time, proposer time, total wall time, process CPU time, available/peak memory where observable, retained evidence bytes and actual slot consumption. Model/runtime/placement identity and model cost remain unknown until separately qualified. Equal evaluation caps do not establish equal total compute, cost or time. No performance run occurred in this preparation; no runtime speedup is claimed.

## 6. Frozen comparison, one-use confirmation and outcome rules

Before opening confirmation, freeze both search-arm winners, all source/label/config/evaluator identities, exclusion log, proposed metric rule and final access schedule. Neither search arm should initialize with the hidden confirmation dataset attached.

Proposed first-study success rule, to be approved before scoring:

- The model winner must first improve over the non-AI winner on development: at least 0.05 absolute macro-obligation-recall gain, strictly more satisfied obligations, no positive-cohort recall decline and no increase in negative false positives.
- If it fails that development gate, report no demonstrated advantage and leave confirmation unopened. A ceiling incumbent, tie, worse result or early Stop is a valid outcome, not permission to change metrics, domain or dataset.
- If it passes, perform one frozen paired holdout comparison of the **non-AI winner as baseline** and the **model winner as finalist**. Require the same threshold/constraints on confirmation and exact finalist reconstruction.
- Any unknown effect, missing coverage, failed integrity/provenance check or incomplete required phase makes qualification blocked/inconclusive, not an invented losing metric or successful gain.
- All reports remain adoption-ineligible. The small corpus supports at most a scoped descriptive result after provenance review; do not claim statistical significance, population generalization, better coding quality or scientific discovery.

The 0.05 threshold is a proposed practical effect threshold, not a power calculation. No inferential test or confidence interval is qualified by this draft. A later inferential study needs an independently reviewed sampling/unit/dependence and power plan before collecting outcomes.

### Required bridge, not implemented here

The current runner compares one campaign baseline with one finalist and consumes confirmation once. Do **not** run the model and non-AI search campaigns against the same holdout in two stores or two sessions. A future reviewed frozen-finalist bridge can place the two already-frozen configurations into the existing manual baseline/candidate path, retaining their original search receipts and proving there is no new optimization. That bridge must be tested for exact configuration identity, domain/budget accounting, development gating, split separation, no hidden-input feedback and one-use access.

This is not adaptive manual replication and must not silently rerun stochastic proposals. Current explicit refusal of adaptive reproduction stays intact. The CLI also remains fixture-conformance-only until the separate provenance/evidence qualification path is approved and verified; changing report strings or manually setting adoption flags is not an acceptable bridge.

## 7. Files, style and commands

This directory:

- `SPEC.md`: this unapproved experiment design.
- `LABELLING.md`: curator/annotator instructions and acceptance rubric.
- `annotations-template.csv`: header-only independent-label form.
- `source-inventory-template.csv`: header-only immutable-source/provenance form.
- `baseline.json`: exact incumbent configuration.
- `nonai-search-space.json`: frozen 16-configuration schedule.
- `preparation-status.json`: explicit pending state; no results.

Keep readable UTF-8 JSON, exact source identities, literal digest tags and unknown-field rejection. Preserve all existing evidence; future outputs use exclusive creation under a new `.agent-work` directory. Do not place a private holdout in tracked files.

From `C:/Users/pc/Documents/projects/ghost-research-m0`, this existing-protocol check validates the static configurations without ranking, labels, network or inference:

```bash
python -B -c 'import sys,json; from pathlib import Path; sys.path.insert(0,"research/context-selection"); from protocol import validate_config; p=Path("research/benchmarks/independent-context-v1"); validate_config(json.loads((p/"baseline.json").read_text())); cs=json.loads((p/"nonai-search-space.json").read_text())["candidates"]; assert len(cs)==16; [validate_config(c) for c in cs]; print("16 candidate configurations valid; no campaign executed")'
git diff --check
```

Existing workload regression command for a later behavioral implementation:

```bash
python -B -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
```

The broader Rust/proposer/Factory verification commands and resource restrictions remain in `docs/GHOST-RESEARCH-NEXT-SESSION.md`. No new campaign/converter CLI is advertised here: it has not been implemented. Do not point the live CLI at blank forms and describe refusal as a failed scientific experiment.

## 8. Preparation verification actually performed

- Validated all 1,080 proposed domain configurations with the unchanged registered `protocol.validate_config` implementation.
- Recomputed the deterministic hash order and matched all 16 selected configurations; checked uniqueness and incumbent exclusion.
- Parsed both CSV templates, checked unique headers and confirmed zero completed annotation/source rows.
- Checked that no `benchmark.json` exists in this preparation directory, avoiding an accidentally runnable fake benchmark.
- Rechecked all 273 reviewed product-source hashes: zero drift. The earlier frozen executable identity also matched its historical receipt.
- `git diff --check` passed before this final documentation file was created. File-write confirmation covers this spec; no new full Rust/Python suite execution is claimed for static data/document preparation.
- No ranker campaign, scorer campaign, inference request, source-data import, commit, push or merge was performed. Existing stashes and the nine inherited untracked tooling files remain preserved.

These are static preparation checks, not research results, independent source review or qualification of the future orchestration.

## 9. Testing strategy after approval

Implement no runner changes before exact-symbol GitNexus impact checks. A later test-first slice should prove rejection of missing/forged provenance, unresolved/missing independent labels, changed source bytes, UTF-8 offset errors, impossible context obligations, ambiguous alternative rationales, duplicate identities and cross-split overlap. Counterexamples should demonstrate those checks actually fail closed.

Then verify sanitized ranker inputs, independently reconciled per-case metrics, actual baseline candidate order, common-domain admission, failures consuming slots, no confirmation access before finalist freeze, both frozen identities bound to the one-use session, no reuse after interruption and exact reconstruction. Existing manual/adaptive regression consumers must remain unchanged and pass on new current-source receipts.

A static form validator cannot prove human independence; that remains a provenance/role review. A valid JSON corpus is not a qualified benchmark, and passing unit tests does not establish scientific gain.

## 10. Boundaries and approval questions

Always: preserve raw source/annotation/evaluation evidence; retain negative/no-gain outcomes; measure rather than infer performance; distinguish preparation, engine conformance and independent-data qualification.

Ask first: approve this source/labelling route, corpus size/cohorts, common domain, 16-slot baseline and effect threshold; designate an independent curator/annotators or choose a revised public-data route; approve any future product evidence-path change or model inference separately.

Never: fill empty forms with assistant-authored labels and call them independent; reveal confirmation to optimizers; reinterpret public missing judgments as negatives; tune the baseline seed after outcomes; bypass confirmation with new stores; weaken limits or replay fences; publish, deploy or auto-adopt from a fixture result.

**Next human decision:** approve or revise this draft design, and identify the independent data/annotation route. Until then the contract remains draft, forms remain blank and comparative execution is blocked.
