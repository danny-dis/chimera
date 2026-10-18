# Offline benchmark intake — verified implementation status

## What works

`python -B scripts/research_benchmark_intake.py --packet <exposed-packet.json> --output <new-directory>` validates a complete exploration/selection annotation packet and exports exact registered-protocol benchmark data, label-free ranker input, original review/provenance declarations and a hash-bound completion receipt. See [PACKET-FORMAT.md](PACKET-FORMAT.md) for the exact schema and commands.

It checks source bytes/hashes, full commit/URL/license metadata syntax, query/source-bound annotation digests, declared distinct annotator roles, resolved evidence/adjudication, explicit negative-review records, UTF-8 byte intervals, feasible 512-byte contexts, exact cohort counts and source/workload bounds. It refuses confirmation packets, unknown/duplicate JSON fields, existing output and linked/reparse paths. It never fetches URLs, invokes a model or runs a campaign.

Successful intake means **structurally valid but unqualified**, not that the metadata is true, humans reviewed independently, sources are legally usable, task families are genuinely independent or a hidden holdout exists. Human-declared packets and engineering fixtures both remain scientifically unqualified and adoption-ineligible.

## Actual verification

- **48 new intake tests passed**, including real CLI export/refusal, source and question binding, disagreement/adjudication, whole-context byte feasibility, hardlink refusal and actual Windows junction input/output-parent refusal. No tests were skipped.
- Unchanged consuming suites passed: **35 context-selection + 9 proposer + 92 Factory Python tests**. **184 tests total**, reconciled by expected/discovered IDs and named successful results, not by adding overlapping runs.
- All **273 historically reviewed product-source hashes** matched; the new helper/tests also matched before/after execution. No Rust, registered ranker/scorer/protocol or existing Factory source was edited.
- Initial missing-module RED and four later stale-question/whitespace RED counterexamples are retained. They were reproduced before their fixes. The current combined suite passed after the fixes.
- Actual intake → ranker → scorer subprocess compatibility passed on an explicitly synthetic engineering packet. The scorer returned 12 positive queries, all 12 obligations satisfied, and 4 false positives across 4 negative queries. Those numbers are engineering fixture output, not an independent benchmark or measured improvement. Existing export bytes were rehashed and remained unchanged after a refused overwrite.
- No full Rust rerun, scientific gain or runtime speedup is claimed. The final intake test stage took about 4.34 seconds on the observed shared host; this is test-suite duration, not product performance evidence. A subsequent independent pre-commit source review passed with no concrete security/logic findings; exact reviewed diff/source hashes are preserved in `docs/validation/ghost-research-intake/independent-review.json`. Its nonblocking suggestion is to add explicit 512/513-byte boundary regressions; the reviewer independently probed both boundaries successfully. Those overlapping checks are not added to the 184-test total.

## Evidence

- `.agent-work/benchmark-intake-red-20261018T065748295609Z/`: initial RED.
- `.agent-work/benchmark-intake-binding-red-20261018T070926107504Z/`: four reproduced counterexamples and successful context/junction controls.
- `.agent-work/benchmark-intake-verification-20261018T071139755409Z/`: final four suite logs and receipts. **`reconciliation.json` is the acceptance summary.** The original `receipt.json` records a failed log parser: Factory logs/docstrings separate some test names from their final `ok`, so a same-line expression counted only 60 of 92. The raw run exited zero with 92 passes. Reconciliation reparsed every named test segment against discovered IDs and source/log hashes without rerunning or changing tests; the original failed reconciliation remains preserved.
- `.agent-work/benchmark-intake-cli-20261018T071336673103Z/receipt.json`: real CLI/ranker/scorer compatibility, exported bytes and refused-overwrite readback.

GitNexus impact on the new intake validator/review functions was LOW: one direct caller each, isolated to the new compile/CLI path. The index refresh encountered an FTS inconsistency; documented `--repair-fts` succeeded, then a full index-only recovery completed before exact-symbol impacts. Generated agent files were not regenerated.

## What is still missing

1. Genuine independent source snapshots and completed human annotations/adjudication. Current CSV forms are still blank. Synthetic test people, sources and cohorts cannot supply this requirement.
2. Cross-split source/lineage/family independence checks with honest custodian/provenance review. This tool checks one exposed split only and does not create, import or release confirmation data.
3. Runtime enforcement of the shared search domain, equal search-evaluation caps and cross-arm accounting; the frozen 16-configuration non-AI schedule is prepared but was not run as an experiment.
4. A reviewed frozen-finalist bridge into one paired confirmation session. Current adaptive reproduction refusal and one-use registry safeguards remain unchanged.
5. A separately reviewed non-fixture evidence/provenance path, plus separately authorized model-source qualification and inference. Native campaign reports still have their existing fixture-conformance limitations.

## Ownership and Git state

This slice added `scripts/research_benchmark_intake.py`, `research/benchmarks/tests/` and scoped preparation documentation. At the original verification capture the changes were **uncommitted** on `feat/ghost-research-m0` at parent checkpoint `2656f60`. The user subsequently authorized a local save-point and handoff; see `docs/GHOST-RESEARCH-INTAKE-HANDOFF.md`, its closeout receipts and actual Git history for publication state. No push or merge is authorized. Existing tooling, stashes, the older Factory task files and the separate `.hermes/plans/ghost-research-real-model-qualification.md` remain outside this slice.

A separate `research/qualification/` lane appeared during execution. Its owner/source/data/tests were not inspected, modified, imported or accepted here. It was subsequently saved by its own agent in `9fedb8a36221f2b69f588c5dde0e54be304bd8be`, now the expected parent of the intake checkpoint; see its separate `docs/GHOST-RESEARCH-QUALIFICATION-HANDOFF.md`. This intake review does not certify that lane or its data/model claims. Coordinate ownership before any future cross-lane integration.
