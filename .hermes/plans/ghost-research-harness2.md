# Harness2-inspired Ghost Research integration

## Scope and source baseline

User authorized research, a plan and execution inside Ghost Research. No commit, push, merge, deployment, model installation or paid/hosted inference is included. Implementation worktree: `C:/Users/pc/Documents/projects/ghost-research-harness2`, branch `feat/ghost-research-harness2`, accepted base `f3b493e`. Preserve the other Research checkout's 27 inventoried untracked files, including its independently owned Factory bridge; do not integrate them.

This is a staged integration, not parity with all eight upstream editable components. The executable first milestone is scoped Propose–Probe–Compose over the currently registered context-selection configuration, a component of the execution harness. It includes measured trials, sequential rounds, a retained baseline/no-gain outcome, explicitly imported prior experience, and native lifecycle/export integration. Full coding-worker prompt/skill/script/plugin optimisation is downstream, not delivered by configuration success.

Authoritative sources:
- https://arxiv.org/html/2610.14224v1 sections 2.1–2.3: frozen model, scoped proposals, executed composition and improvement library.
- https://github.com/google-research/harness2/tree/1cfe254e8d25b15f37048c3730134686abe60335 : current revision re-fetched before implementation.
- Pinned `harness2/core/{recursion,selection,ledger,library}.py`: 4k rollouts/3k stages; finals-only adoption is not an independent quality veto.
- Upstream `docs/EXPERIMENTS.md`: unrestricted network, rubric contamination disclosure and non-hermetic benchmark concerns.
- Current Research `program/{runner,proposer,bundle}.rs`, `campaign/{adaptive,ledger,schedule}.rs`: reuse durable reservations, exact response-bound admission, independent scorer, confirmation schedule and conservative unknown-effect fences.

## Decisions and invariants

1. Add an explicit `init --harness-policy <json>` option that requires `--proposer-config`. Defaults and old policy JSON remain unchanged. Policy: schema_version=1, rounds=1..4, experience_studies=[]..4. Require max_proposals == 3*rounds; no hidden additional authoring calls.
2. Capture validated harness policy and bounded sanitised source-bound experience as one content-addressed `harness.json` bundle member before publication. Revalidate against the frozen adaptive policy during load/request construction. No second scheduler, store, report authority or always-on service.
3. Existing native runner executes baseline, then three proposal/probe slots per round: general, domain, compose. Proposal sequence determines the role, independent of how many candidates were admitted. Rejection consumes a slot; no implicit retry. Stop remains allowed. Successful candidates are evaluated immediately by the existing registered ranker/evaluator. Composition receives actual prior results and changes configuration; it is not output voting.
4. Current round context starts from the best independently improving earlier configuration, otherwise the original baseline. Global final selection retains all measured candidates and the baseline. No change to `compare::selection_improves`, frozen evaluator, requirements, confirmation custody or adoption eligibility.
5. Trusted stage instructions are generated from a fixed role enumeration in the registered Python adapter, not arbitrary feedback strings. Candidate responses still cannot provide authoritative scores or alter scripts, policy, model routing or budgets.
6. Carry experience across tasks only through explicit prior terminal study IDs in the same Research store. Load retained source bundle/report/evidence; require a completed successful reconstructed improvement with matching registered evaluator/workload. Export only typed config and aggregate development comparisons, never raw private data/confirmation identities. Import is advice, not authority. Freeze imported bytes at init; later source changes cannot silently change the new study.
7. Reports identify narrow context-component conformance, stages, baseline retention, library inputs, and source-backed experience if a valid improvement reconstructs. No gain/DEFER is valid. Real-model qualification, scientific generalisation, equal-compute efficacy, automatic Factory adoption and security sandboxing remain false/unqualified.
8. Reuse existing trial/proposal reservations, cancellation, budgets, evidence references and unknown-effect handling. No additional executables, libraries or services. Adapter source changes correctly make previously frozen adapter identities incompatible with a newly built executable; historical binaries/evidence stay preserved.

## Implementation tasks and acceptance

### H1: strict role/policy/context contracts
- [x] Add small pure `program/harness` modules for policy, fixed stage role, evidence-conditioned round context and typed experience.
- [x] Strictly reject extra/duplicate fields, unsupported version/rounds, duplicate experience IDs and proposal-budget mismatch.
- [x] RED then GREEN tests for roles, exact sequence/round budget, baseline fallback and bad evidence.
- Dependencies: none. Files: new harness modules and new test target.

### H2: native init/run/report integration
- [x] Freeze the policy/imports in the existing bundle; import only eligible native previous studies and recheck on load.
- [x] Send controller-generated role/current config/previous measured results through the registered adapter; run all probes using existing runner.
- [x] Save mode metadata and source-bound experience in native reports; use existing status/export/cancel mechanisms.
- [x] RED then GREEN native CLI tests; rejection/default compatibility checks.
- Dependencies: H1. Files: bundle, proposer, runner, program module registration, CLI lifecycle, registered local_model adapter.

### H3: live deterministic end-to-end qualification
- [x] Run a genuine CLI campaign through an explicitly labelled deterministic loopback protocol fixture, with real ranker/evaluator subprocesses (not inference).
- [x] Prove ordered general/domain/compose calls, measured feedback reaching composer, actual composed config trial, sequential feedback, unchanged evaluator/authority and reconstructible baseline/finalist.
- [x] Exercise no-gain baseline retention, invalid/duplicate proposal, Stop, policy tampering, failed/missing evidence, explicit library import on a later fresh study, no hidden confirmation feedback and failed import rejection.
- [x] Preserve raw requests/responses/logs and independent receipt readback; no fixture performance claim.
- Dependencies: H2. Files: new verification script and unit tests; documentation.

### H4: consuming verification and documentation
- [x] Independent bounded source review; resolve concrete issues with negative tests before broad source freeze.
- [x] Focused/new tests, existing Research and CLI suites, benchmark/proposer/intake Python consumers; formatter, strict Clippy and fresh binary build.
- [x] Freeze the executable; run new and existing adaptive/paired/lifecycle journeys against that exact copy.
- [x] Complete source/log/binary readback, reconcile distinct named tests, compare preserved-primary file hashes and record unfinished wider gates honestly.
- Dependencies: H3. Single serial Cargo queue; worktree-owned target, debug info disabled for capacity, no cache deletion.

## Downstream roadmap, not first-milestone acceptance

- Qualify a capable self-hosted open-weight proposer on adequate hardware; no cloud fallback and no claims from scripted fixtures.
- Add registered text worker-profile candidates and a real coding-task adapter with immutable trusted tests and independent whole-artifact checks. Do not rename ranker parameters into full prompt/skill optimisation.
- Introduce stronger generated-script/plugin isolation before permitting executable harness edits; preserve external authority and uncertainty policy.
- Add independently labelled task-relevant development/selection/one-use confirmation sets and measured compute-matched ordinary-retry/non-AI baselines.
- Qualify parallel population exploration after sequential baseline safety; upstream width is not current Research multi-worker scheduling.
- Separately review any Factory bridge/adoption workflow. No automatic deployment or merging from a research finding.

## Risk and verification boundaries

Existing call-graph impact: `campaign` HIGH (1 direct caller, 4 indexed processes); `proposer::next` CRITICAL (1 direct caller, 5 indexed processes). The graph also reports dubious unrelated diff-capture flow associations; treat those as index limitations, not observed runtime coupling. Complete remaining exact-symbol checks before edits; new-symbol coverage is initially unknown. No acceptance from graph metadata alone.

Historical engineering tests and the negative tiny-model pilot inform design, not fresh acceptance. Current real-model status remains unqualified. Run source-bound checks and preserve each RED/failure/interruption rather than manufacture a positive finding.

## Completed engineering acceptance

The bounded context-component milestone is accepted on unchanged reviewed runtime.
`docs/validation/ghost-research-harness2/acceptance.json` and
`.agent-work/harness2/readback-v6.json` reconcile 215 Rust tests across 55 targets,
105 Python tests and 289 scripted checks: 194 new-component checks and 95 legacy
compatibility checks, not distinct product requirements. All 178 source/input
identities, the 23 accepted stage receipts, frozen executable and exact runtime
review hashes matched. Missing/corrupt source score artifacts were independently
rejected while the healthy import control passed.

The original 90-second legacy observation timeout remains preserved. The unchanged
legacy harnesses passed through a recorded 600-second external observer, without
changing native deadlines or substituting subprocess results. No performance
qualification at the old observer bound is claimed. No real-model efficacy,
scientific gain, full worker-profile parity, fresh full-workspace/remote-CI acceptance
or automatic adoption is claimed. The user subsequently authorized a local checkpoint
of this completed work; it remains isolated from the primary Research checkout.
Two independently owned bridge documents drifted there
during the run; they are outside this implementation and its acceptance.
