# Offline intake JSON packet format v1

Entry point: `scripts/research_benchmark_intake.py`. This is an offline compiler for **exposed exploration/selection data only**. It does not verify human truth, execute search, manage hidden custody or qualify a scientific result. No confirmation packet is accepted.

The CSV files remain human collection forms, not executable inputs. Curators must assemble the JSON packet below from preserved review records; no CSV-to-JSON conversion or automatic annotation is implied. Do not fill unknown values with plausible placeholders. Blank or incomplete packets must fail.

## Top-level object (exact keys)

- `schema_version`: integer `1`, not boolean.
- `origin`: `engineering_fixture` for synthetic tests, or `declared_human` for independently supplied, human-declared records. Neither value verifies independence.
- `split`: `exploration` or `selection`.
- `curator_id`: ASCII identifier, 1–128 bytes, using letters/digits/period/underscore/hyphen.
- `sources`: list of source records, below.
- `queries`: list of query/review records, below.

The input file is bounded to 2 MiB and must be a regular file with one hard link. Linked/reparse paths, recursive duplicate keys, nonfinite/floating-point values, unknown fields, excessive JSON nesting and invalid UTF-8 are rejected. Output must be a new directory under an existing parent; linked/reparse ancestors and existing output paths are refused.

## Source record (exact keys)

- `id`: ASCII identifier.
- `path`: meaningful original relative POSIX-style path. No traversal, absolute path, backslash or drive colon. This is metadata, never a path the tool reads.
- `text`: nonempty exact UTF-8 source text, no normalization by the compiler.
- `digest`: literal `sha256:` followed by the lowercase SHA-256 of `text` encoded as UTF-8.
- `repository_url`: credential-free HTTPS metadata URL, no query/fragment. Not fetched.
- `commit_sha`: full 40-character lowercase SHA-1 Git commit. Other source-identity schemes require a versioned extension; do not silently normalize them.
- `license_id`: ASCII license identifier.
- `license_url`: credential-free HTTPS metadata URL. Not fetched or legally verified.
- `lineage_id`: curator-declared repository/fork/copy lineage identity.
- `source_snapshot_id`: unique immutable source-record identity.
- `line_ending_policy`: exactly `exact_utf8`; any upstream transformation must already be documented and frozen by the curator.
- `curator_id`: matches the packet curator.

Limits: at most 64 sources, at most 16,384 UTF-8 bytes per source and 32,768 text bytes total. Require at least two distinct **declared** lineages and no identical source digests. These checks do not prove repository ownership, full-commit authenticity, license rights or semantic independence.

## Query record (exact keys)

- `id`, `family`, `author_id`: ASCII identifiers. Query IDs are unique within the packet.
- `cohort`: `lexical_decoys`, `multiple_sources`, `unicode`, `large_files` or `negative`.
- `query`: nonblank text, at most 4,096 UTF-8 bytes.
- `annotations`: one `annotator_a`, one `annotator_b`, and optionally one `adjudicator` review.

Exploration has 16 queries: three positives in each of the four positive cohorts plus four negatives. Selection has 32: six positives in each positive cohort plus eight negatives. Cohort presence/counts are checked; the tool cannot prove that a curator's semantic cohort classification is true.

## Review record (exact keys)

- `annotation_id`: globally unique ASCII review identity within the packet.
- `annotator_id`: ASCII declared actor identity, distinct from this query's author, the curator and the other actors reviewing this query. An actor cannot switch roles across queries.
- `role`: `annotator_a`, `annotator_b` or `adjudicator`.
- `judgment`: `positive` or `negative`. Unresolved reviews are not accepted.
- `corpus_digest`: binds the precise source records reviewed, including metadata.
- `query_digest`: binds the precise query metadata reviewed, excluding reviews themselves.
- `obligations`: exact `{source_id, start_byte, end_byte}` objects. Positive reviews need at least one; negative reviews need none. Byte intervals are nonempty, in-bounds and UTF-8 aligned. Duplicates are rejected.
- `required_fact`: nonblank rationale for the required fact for positives; empty string for negatives.
- `rationale`: nonblank explanation, at most 8,192 UTF-8 bytes.
- `negative_search_record`: nonblank full-corpus absence-review record for negatives; empty string for positives. The tool checks its presence, not whether the review really occurred.
- `alternative_evidence_status`: `unique_required_set` for positives, `not_applicable` for negatives. Cases with alternative sufficient rationales are unsupported, not flattened into AND obligations.
- `completed_at_utc`: ISO-8601 UTC timestamp with explicit `Z` or zero UTC offset. This is a declaration, not a timestamp attestation.

Positive gold spans must fit within a 512-byte packed context. Overlapping/adjacent spans in the same source count once; newline separators between distinct packed spans count toward the budget. A/B judgment or interval-set disagreements require a third distinct adjudicator. Preserve original A/B records; the export records disagreement/adjudication counts rather than manufacturing perfect agreement.

### Exact digest procedure

Canonical encoding is Python `json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=False, allow_nan=False).encode('utf-8')`. A digest is the literal prefix `sha256:` plus lowercase SHA-256 hex of those canonical bytes.

- For `corpus_digest`, `value` is the complete `sources` array in its frozen order, including every source-record field.
- For `query_digest`, `value` is exactly the query's `id`, `family`, `cohort`, `query` and `author_id` fields. Do not include `annotations`.

Compute these before reviews are completed. If a source record or query changes, obtain new source/query-bound review records; do not silently rewrite old reviews' digests. These hashes detect inconsistent reuse, not a malicious actor capable of rewriting every declaration.

## Actual commands

From `C:/Users/pc/Documents/projects/ghost-research-m0`:

```bash
python -B scripts/research_benchmark_intake.py --help
python -B scripts/research_benchmark_intake.py --packet C:/path/to/exposed-selection-packet.json --output C:/path/to/new-export
python -B -m unittest discover -s research/benchmarks/tests -p 'test_*.py' -v
```

The packet/output paths in the second command are operator-supplied examples, not existing independent data. Do not point at possible hidden confirmation material. Current blank CSV forms are not valid packets.

Successful structural intake exits zero and writes:

- `packet.json`: exact original packet bytes, retaining provenance declarations and original A/B/adjudicator records.
- `benchmark.json`: strict registered evaluator schema, with resolved obligations.
- `ranker-input.json`: strict label-free workload schema; obligations and reviewer/provenance fields are not sent to the ranker.
- `intake-receipt.json`: final completion receipt binding input/export/tool/helper hashes, actual review counts, origin and limitations.

The completion status is always `structurally_valid_unqualified`, with `scientific_qualification: false`, `independence_verified: false`, `adoption_eligible: false` and cross-split validation `not_performed`. Engine fixture-conformance claims remain unchanged. The directory is a data export, not a complete campaign root: it has no registered scripts, baseline or campaign policy.

Any validation failure exits 2 before creating output. Publication I/O failure can leave an incomplete new directory; preserve it rather than retrying into the same path. A missing/malformed receipt or file/hash mismatch is not a completed intake. Exclusive creation, fsync and path checks do not constitute hostile-writer isolation, an OS sandbox or a hardware-power-loss guarantee.
