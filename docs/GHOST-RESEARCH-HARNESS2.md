# Harness2-inspired context-component research

Status: **accepted trusted-local engineering integration** for the registered context-selection configuration component. Independent readback verified 215 Rust tests, 105 Python tests and 289 scripted checks on unchanged source/binary identities. This is not real-model efficacy, scientific qualification or full eight-component worker-profile optimisation. See `validation/ghost-research-harness2/acceptance.json` and `GHOST-RESEARCH-HARNESS2-HANDOFF.md` for exact scope and evidence.

## What this adds

An explicit mode of the existing Ghost Research experiment engine:

1. Execute the captured baseline configuration.
2. Ask for a general-process proposal; run it through the registered ranker and independent evaluator.
3. Ask for a domain/task-specific proposal; execute and measure it.
4. Ask for a composed configuration using the actual probe contrasts; execute and measure it too.
5. Optionally repeat the three slots for another round, starting from the best independently improving previous-round result, otherwise the original baseline.
6. Keep the original baseline eligible, freeze the selected finalist, then use the existing confirmation/reconstruction/report path.

This is optimisation of the registered **context-selection configuration component**, not full coding-worker prompts, skills, generated scripts or plugins. The existing strict `CandidateConfig` is unchanged. Model text cannot authorise scores, change the evaluator or expand authority. Neither a selected configuration nor a stored lesson automatically changes Factory.

The mode reuses Research's native attempt ledger, process capture, cancellation, cumulative reservations, independent score validation, confirmation custody and reports. It does not start another service or scheduler.

## Explicit policies

Keep the normal proposer policy, with an explicitly approved local endpoint/model and `max_proposals` exactly three times `rounds`. For example, one round requires three proposal slots. The separate harness policy has exactly:

```json
{"schema_version":1,"rounds":1,"experience_studies":[]}
```

Supported rounds: 1–4. At most four distinct source study IDs may be supplied. Unknown/duplicate JSON fields, unsupported versions, invalid IDs and budget mismatch are refused.

The existing init command adds `--harness-policy <absolute-policy-path>`, which requires `--proposer-config <absolute-proposer-policy-path>`:

```text
ghost-research init --store <store> --study-id <new-id> --benchmark-root <registered-benchmark> --python <absolute-python> --proposer-config <proposer.json> --harness-policy <harness.json>
ghost-research run --store <store> --study-id <new-id> --allow-trusted-local
ghost-research status --store <store> --study-id <new-id>
ghost-research export --store <store> --study-id <new-id> --output <new-export-directory>
```

These are command templates, not a claim that a model endpoint is running. No model is downloaded, provisioned, discovered or silently selected. All model/worker identity and inference-location limitations of the existing proposer remain in force.

## Evidence-backed experience

To explicitly consult a previous eligible completed study in the **same store**:

```json
{"schema_version":1,"rounds":1,"experience_studies":["earlier-study"]}
```

Init freezes sanitised structured experience and content-addressed references to the original native report and source bundle. Import requires successful resolved attempts, an independently improving selected development result, exact retained config/score evidence and successful reconstruction. Failed, cancelled, baseline-retaining or missing-evidence sources cannot become successful lessons. Each imported entry is revalidated against its frozen source artifacts.

The proposer sees configurations and aggregate **development** comparisons, not source text, query-level gold intervals, private confirmation data or the source's confirmation scores. Earlier experience is advice; it does not replace the new baseline or alter acceptance. A new task begins from its own captured baseline. Experience is not a claim of generalisation.

Before any proposal, an opt-in paired study also rejects development or imported experience overlapping its protected confirmation dataset, source digests, task families or case IDs. This includes inherited source manifests, with a supported maximum ancestry of 32 manifests. Protected identities stay controller-side. Matching declared identities detect known overlap; they do not establish semantic independence or unknown external model-training exposure.

Successful execution of confirmation is separate from improvement on confirmation. A completed source can retain a useful **development-only** lesson when its confirmation comparison finds no gain, provided its actual frozen reconstruction succeeds. That does not turn the source's DEFER finding into a confirmed gain or adoption permission.

## Failure and budget rules

- Slot roles come from the original proposal sequence: general, domain, compose. An invalid/duplicate proposal consumes its slot; later slots are not relabelled and no hidden replacement is requested.
- An explicit Stop ends search. The original baseline can still be reconstructed. A no-gain/DEFER outcome is valid.
- A composed candidate is tested like every other candidate. It cannot pass by looking persuasive or by weakening the evaluator.
- The native engine retains all candidate outcomes and chooses by the existing independently recomputed metric rule, not model preference.
- Imported experience and harness metadata stay out of workload subprocess bundles.
- Corrupt metadata fails closed. It must not bypass publication of a retained failed/cancelled native report. Uncertain effects continue to fence replay.
- `cancel`, `status` and `export` remain native Research operations. Pre-dispatch cancellation does not claim that the baseline executed.

The budget differs from upstream's full task-run convention: this lane has one native baseline plus at most three proposal/probe slots per round, followed by existing final checks. Proposal attempts, workload attempts and reserves remain separately recorded. Rejected/Stop slots need not launch a probe. No token-cost parity or runtime speedup is claimed.

## Offline engineering qualification

The checked-in verifier uses a deterministic loopback HTTP protocol fixture and real native CLI/ranker/evaluator subprocesses. It is **not model inference**:

```text
python -B scripts/verify_research_harness.py --binary <absolute-frozen-ghost-research.exe> --output <new-evidence-root> --rounds 2 --library
python -B scripts/verify_research_harness.py --binary <absolute-frozen-ghost-research.exe> --output <another-new-root> --scenario no-gain
```

Other negative controls: `rejected`, `stop`, `tamper`. Each destination is exclusively created. Raw HTTP and command outputs, source/binary identities and named checks are retained. Do not reuse a previous evidence directory.

## What remains separate

- Qualified self-hosted open-weight proposer and real-model performance trials.
- Independently labelled task-relevant benchmarks and genuinely controlled unseen confirmation; current fixture conformance cannot authorise adoption.
- Measured compute-matched comparison against ordinary repair and non-AI search.
- Text worker-profile candidates and real software-task execution with immutable trusted checks.
- Security isolation before generated helper scripts, hooks or plugins become editable candidates.
- Parallel population exploration and any reviewed Factory adoption bridge.

## Sources and implementation plan

- [Harness2 paper](https://arxiv.org/html/2610.14224v1), sections 2.1–2.3.
- [Pinned upstream implementation](https://github.com/google-research/harness2/tree/1cfe254e8d25b15f37048c3730134686abe60335).
- [Upstream experiment limitations](https://github.com/google-research/harness2/blob/1cfe254e8d25b15f37048c3730134686abe60335/docs/EXPERIMENTS.md).
- Local researched roadmap: `.hermes/plans/ghost-research-harness2.md`.

This is an independently implemented, narrower research integration inspired by the method, not an upstream package installation or claim of eight-component parity.
