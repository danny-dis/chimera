# Ghost Research offline intake — next-agent handoff

## Resume here

- Repository: `danny-dis/ghost-factory`; worktree `C:/Users/pc/Documents/projects/ghost-research-m0`.
- Branch: `feat/ghost-research-m0`; implementation parent checkpoint `2656f60eef42ff906d3c62dcf7aff75490bc6162`.
- The separate qualification lane was committed during closeout as `9fedb8a36221f2b69f588c5dde0e54be304bd8be`; it is the intake commit's expected Git parent, not intake qualification evidence. Its own handoff is `docs/GHOST-RESEARCH-QUALIFICATION-HANDOFF.md`. Preserve it; do not infer its claims from this intake review.
- This handoff belongs to the user-authorized **local intake save-point**. Obtain its actual SHA with `git log -1 --oneline -- docs/GHOST-RESEARCH-INTAKE-HANDOFF.md`; do not invent or copy either earlier checkpoint as the new commit.
- Read this file, `research/benchmarks/independent-context-v1/PACKET-FORMAT.md`, `OFFLINE-INTAKE-STATUS.md`, `SPEC.md`, `preparation-status.json` and portable receipts under `docs/validation/ghost-research-intake/`.
- The earlier adaptive-engine checkpoint remains documented in `docs/GHOST-RESEARCH-NEXT-SESSION.md`. Its historical 522 Rust/136 Python/231 journey counts are not new tests of this intake slice.

## Delivered

`python -B scripts/research_benchmark_intake.py --packet <explicit-exposed-packet.json> --output <new-directory>` checks one exploration/selection annotation packet and exports:

1. Exact original packet/review/provenance declarations.
2. Strict registered-protocol `benchmark.json` with resolved evidence obligations.
3. Label-free `ranker-input.json`.
4. A final hash-bound `intake-receipt.json`.

Checks include input size/shape, source byte identities and metadata syntax, exact source-and-question-bound reviews, declared distinct A/B roles, adjudication, negative-review records, UTF-8 spans, feasible 512-byte evidence, cohort allocation, source/work limits, no-overwrite and linked/reparse-path refusal. Confirmation packets are refused. No network, inference or campaign dispatch is implemented by this helper.

The preparation packet includes a deterministic 16-configuration non-AI schedule from a declared 1,080-configuration domain. It is prepared, not executed as an independent experiment. Forms remain blank. The CSV forms are collection templates; the actual importer accepts the JSON format documented in `PACKET-FORMAT.md`.

## Verified scope

The prior current-source run reconciled **48 new intake + 35 benchmark + 9 proposer + 92 Factory Python tests = 184 passes**, no skips. Exact expected/named test IDs, log hashes, new source hashes and all 273 historical product hashes matched. Current-source real CLI intake → registered ranker → registered evaluator compatibility also passed on an explicitly synthetic engineering packet. That fixture satisfied 12 positive obligations and produced unwanted context for all 4 negative queries. It is a compatibility check, not independent labels, research gain or product speedup.

Commit closeout separately checks the selected index/export, independent source review and exact commit tree. Read the portable closeout receipts for what actually completed. No full Rust rerun or new Rust acceptance is required/claimed for unchanged Rust/workload sources. Portable summaries are not full raw test logs or binaries; local raw evidence remains under `.agent-work/` and another machine must rerun.

Original execution evidence:

- `.agent-work/benchmark-intake-verification-20261018T071139755409Z/reconciliation.json`: authoritative 184-test reconciliation.
- The original sibling `receipt.json` is a retained **failed log parser**, not failed tests: Factory logging/docstrings separated some names from final `ok`. Reconciliation verifies all 92 named cases against discovered IDs without rerunning unchanged successful tests.
- `.agent-work/benchmark-intake-cli-20261018T071336673103Z/receipt.json`: exact exported hashes, real helper/ranker/scorer invocation and preserved export after overwrite refusal.
- `.agent-work/benchmark-intake-red-20261018T065748295609Z/` and `.agent-work/benchmark-intake-binding-red-20261018T070926107504Z/`: reproduced initial missing implementation and later stale-question/whitespace counterexamples.
- `.agent-work/intake-commit-20261018T084910179313Z/`: commit scope inventory, source review, selected-index verification and publication readback; inspect final receipts rather than inferring acceptance from folder existence.

## Run the offline checks

Git Bash; `python`, not `python3`; no installs or model service needed:

```bash
python -B scripts/research_benchmark_intake.py --help
python -B -m unittest discover -s research/benchmarks/tests -p 'test_*.py' -v
python -B -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v
python -B -m unittest discover -s research/proposer/tests -p 'test_*.py' -v
python -B -m unittest discover -s tests/python -p 'test_*.py' -v
```

Run suites serially on this shared low-resource Windows host. Do not use `-s tests` for Factory. Existing output paths are exclusive; preserve incomplete/export-failure directories and use new names. A missing/malformed receipt or mismatched output hash is not a valid intake. Do not run intake on a possible hidden confirmation packet.

## Ordered next work and honest limitations

1. Resolve **data ownership/custody** before touching the separate local qualification lane. This commit's forms contain zero genuine independent annotations. Identify an independent source curator and two human annotators/adjudication route, or obtain approval for a different public-data/task contract. Do not manufacture human identities or call assistant-generated examples independent ground truth.
2. Freeze the actual source snapshots, query/corpus-bound review records, exclusions, labels and experimental protocol. Source/URL/license/actor metadata in a valid packet is still a declaration, not attestation of truth or legal rights.
3. Design/test cross-split source/lineage/family checks and confirmation custody. The intake checks one exposed split only. Paired registry admission needs **three genuinely disjoint splits**: exploration, selection and confirmation. Different IDs alone do not prove independence.
4. Add and test shared-domain admission and evaluation-budget accounting before comparing model versus non-AI search. Equal caps are not equal actual consumption or total compute. The prepared non-AI schedule must stay frozen before scoring; do not change seed/domain/metrics after seeing outcomes.
5. Separately review a frozen-winner bridge into one baseline/finalist confirmation session. Never rerun adaptive proposals as manual replication, clear the one-use registry, rename families or switch stores to reuse holdouts.
6. Qualify the non-fixture evidence/provenance path separately. Current Rust plans/reports remain fixture-conformance-only; the importer always emits structurally valid **unqualified**, with scientific/independence/adoption flags false. Better data does not authorize changing report strings into scientific acceptance.
7. Only after separate approval: choose and qualify a real model source and bounded inference. **No inference remains the active restriction.** Do not download/install/provision models, make paid/API-only substitutions or infer locality from loopback transport.

Generated-code isolation, Factory integration/adoption, push/PR/remote CI/merge and deployment remain separate work and approvals. No scientific gain, general model advantage or runtime speedup is established.

## Preserve other work

At scope capture, the inherited local tooling plus `.hermes/plans/ghost-research-real-model-qualification.md`, `docs/GHOST-RESEARCH-REAL-MODEL-PILOT.md` and `research/qualification/` belonged to a separate unverified lane and were excluded. Its SQuAD-named files were inventoried by name/hash only; their code, data, hidden inputs, tests and claims were not adopted or certified. That lane's own agent subsequently committed its work as `9fedb8a36221f2b69f588c5dde0e54be304bd8be`; it is preserved in the intake parent, not included as newly changed intake paths. Its own handoff is separate. Do not delete/revert it, and recheck current ownership before integration.

Stashes were preserved. No push or merge follows from this local save-point. `tracked files clean` must not be described as a globally clean worktree while excluded untracked files remain. Use repository alias `ghost-research`, not the stale `ghost-factory` name in generated local agent boilerplate. Impact-check symbols before future edits and run `detect_changes` before any authorized commit.
