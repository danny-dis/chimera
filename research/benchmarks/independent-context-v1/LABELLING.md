# Independent context benchmark — curator and annotator packet

Status: **blank preparation packet, not a labelled benchmark**. No source snapshots, completed annotations or hidden confirmation inputs are included. Do not execute a campaign from this directory: it intentionally has no `benchmark.json` or registered workload scripts.

## Roles and independence

- The operator approves the specification before source selection or scoring.
- An independent curator supplies licensed, immutable source snapshots and realistic evidence-seeking questions. Neither this assistant's generated examples nor the checked-in conformance corpus qualify as independent data.
- Two human annotators label each query independently. They see the assigned frozen source bundle and query, but not each other's labels, candidate configurations, ranker outputs, model proposals or scores.
- An adjudicator resolves disagreements without optimizer results. Preserve both original submissions, the resolution and reasons. Do not invent annotator identities, timestamps, agreement measurements or provenance.
- The confirmation custodian retains confirmation source text, questions and labels outside optimizer-accessible working directories until both arm finalists and the final access schedule are frozen. Same-user directory separation is procedural, not an OS sandbox.

## Files to complete

`source-inventory-template.csv` records one row per source document. `annotations-template.csv` records one row per obligation for positive queries and one row per annotator for negative queries. These checked-in templates contain headers only; blank cells are not accepted evidence.

Maintain a separate curator-owned query inventory containing `query_id`, `split`, `family_group_id`, `cohort`, exact query text, author identity and immutable creation record. Do not place confirmation queries in this public preparation directory. The final compiled workload manifest does not support extra provenance fields; retain inventories and annotations as hash-bound sidecars, not extra keys inside `benchmark.json`.

## Source collection

1. Capture source bytes from immutable repository commits; record repository URL, full commit SHA, original path and applicable license/attribution. Do not execute source code from the collected repositories.
2. Freeze the precise UTF-8 text representation before any offsets are labelled. Retain the original Git blob or captured file, and document any line-ending conversion. Never silently normalize Unicode, whitespace or CRLF after annotation.
3. Assign source IDs independent of relevance. Keep meaningful original relative paths: the ranker uses path tokens. Do not encode split labels, expected answers or relevance classes into source IDs or paths.
4. Keep repository/fork/copy lineages and semantically related task families wholly within one split. Different IDs or commit SHAs do not establish independence. Reject identical source hashes across splits, including empty files; review near-duplicate text, copied snippets, shared dependencies and paraphrased tasks manually.
5. Proposed per-split limits: at most 64 nonempty source documents, 32,768 total UTF-8 text bytes and 16,384 bytes per document. Collect at least two unrelated repository lineages per split. Apply limits without observing any configuration's scores. Record a coverage shortfall rather than padding with synthetic text.

## Query and cohort allocation (proposed)

- Exploration: 16 queries, comprising 12 positive and 4 negative.
- Selection/development: 32 queries, comprising 24 positive and 8 negative.
- Confirmation: 32 queries, comprising 24 positive and 8 negative.
- Positive cohorts: lexical decoys, multiple required sources, Unicode/identifier handling, and evidence in longer documents. Allocate three positives per cohort in exploration and six per cohort in each other split. Cohorts may recur; task families and source lineages must not cross splits.
- Negative queries must be plausible evidence requests, not random absent words. Include lexically tempting irrelevant content where genuinely present. The negative judgment is scoped to the entire frozen split corpus, not to the open world.

## Positive annotation rubric

- Record the smallest complete set of facts that must be retrieved to satisfy the question, using one or more exact source byte intervals. `start_byte` is inclusive; `end_byte` is exclusive. Offsets count UTF-8 bytes, not Unicode code points, characters, lines or tokens.
- Each interval must be nonempty, within the exact source text, and start/end on UTF-8 boundaries. Record a literal `sha256:`-prefixed source digest matching those bytes. Preserve the supporting text and rationale in the restricted annotation evidence.
- The current evaluator interprets obligations as **AND**: every listed span is required, with no OR over alternative valid evidence sets. Do not flatten alternative rationales into additional mandatory spans. Exclude ambiguous/multiple-alternative cases from this first version with a recorded reason, or block conversion until a separately approved scorer extension exists.
- Confirm that a valid context can cover the union of all required intervals within 512 UTF-8 bytes, including newline separators between packed chunks. Merged overlapping/adjacent intervals in the same source need not be counted twice. Feasibility must be judged from gold spans, not from whether the shipped ranker succeeds.
- A partial span counts as unsatisfied under the existing scorer. Do not trim gold spans in response to a candidate's output. Do not treat a contradictory statement as absence of evidence: contradiction can itself be relevant evidence for an evidence-seeking query.

## Negative annotation rubric

A negative has no sufficient evidence in the complete frozen corpus. Both annotators must examine the corpus, record their search strategy and tempting near matches, and agree that the requested fact cannot be supported. Missing a public relevance judgment, lack of keyword hits or an unlabelled dataset row does not establish a negative. If uncertain, mark `unresolved`; do not compile the query as negative.

## Annotation values

- `judgment`: `positive`, `negative` or `unresolved`.
- `role`: `annotator_a`, `annotator_b` or `adjudicator`.
- Positive rows require source identity, offsets, source hash, required fact and rationale. Multiple rows may share one query/annotator.
- Negative rows leave source interval fields empty and require a nonempty `negative_search_record`.
- `alternative_evidence_status`: `unique_required_set`, `ambiguous_alternatives` or `not_applicable`.
- Keep genuine role identities and completion times. A draft, blank, assistant-authored or copied label is not accepted as an independent annotation.

## Freeze and access checklist

Before baseline scoring, freeze source and query inventories, original A/B labels, adjudication, exclusions, split/family assignments, licenses, agreement/disagreement counts, exact compiled manifest bytes, evaluator identity and the approved experiment contract. Report raw disagreements before adjudication; do not fabricate an agreement percentage while forms are blank.

The custodian initially releases only exploration and selection data. Confirmation is released for one predeclared paired baseline/finalist session after both search-arm winners are frozen. Log every access; interrupted/failed access consumes the set. Do not clear the registry, create a new store or rename families to reuse confirmation. If optimization-relevant confirmation content leaks, invalidate that holdout and obtain genuinely new data.

## Conversion acceptance checks

The implemented offline compiler is documented in `PACKET-FORMAT.md`; current verification is in `OFFLINE-INTAKE-STATUS.md`. It rejects unresolved/missing role declarations, stale source/query-bound reviews, invalid UTF-8 boundaries, impossible 512-byte obligations, absent negative-review records, ambiguous alternatives and duplicate identities. It preserves provenance and original reviews as sidecar evidence without adding unsupported workload fields. Cross-split independence/custody checks and real human/label authenticity remain unqualified: a populated review record cannot prove that a person actually performed the review.
