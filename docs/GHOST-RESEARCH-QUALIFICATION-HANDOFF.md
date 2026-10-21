# Ghost Research — qualification checkpoint handoff

## Resume here

- Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.
- Branch: `feat/ghost-research-m0`.
- Accepted engineering parent: `2656f60eef42ff906d3c62dcf7aff75490bc6162`.
- This continuation is the local checkpoint containing this document. Resolve its actual commit with `git log -1 --format=fuller -- docs/GHOST-RESEARCH-QUALIFICATION-HANDOFF.md`; do not invent a self-referential hash or treat pre-commit receipt flags as current Git state.
- User authorized a **local commit and handoff**, not push, merge, deployment, automatic adoption, paid inference or changes to Factory/REE.
- Read this document first, then [the pilot result](GHOST-RESEARCH-REAL-MODEL-PILOT.md), and the older [engineering handover](GHOST-RESEARCH-NEXT-SESSION.md) for architecture/build contracts. The original implementation plan remains `.hermes/plans/ghost-research-adaptive-proposals.md`; this session's qualification plan is `.hermes/plans/ghost-research-real-model-qualification.md`.

## What is saved

1. `research/qualification/squad_data.py`: deterministic, outcome-independent public-label conversion, character-to-UTF-8 intervals, concordant/unique gold spans, paragraph-scoped negatives and article/source/query-disjoint split selection.
2. `research/qualification/prepare_squad.py`: pinned-source admission, exclusive output creation, registered script/config capture and frozen preregistration. No model calls or ranking are hidden in preparation.
3. Ten helper tests, including the review-found overlapping-occurrence regression (`banana`/`ana`, `aaaa`/`aaa`). The correction does not change any original frozen manifest/provenance bytes.
4. Pilot result, qualification plan, this handoff and portable receipt summaries. `.gitattributes` preserves the new receipt `.txt` bytes without Git text conversion.

No existing controller, ranker, evaluator, Rust module, dependency or policy was changed. The current checkpoint is a verified preparation/negative-pilot record, **not successful scientific or autonomous-proposer qualification**.

## Actual result in plain English

- Qwen2.5-0.5B ran locally but its plain proposal probes missed the existing deadlines. Its minimal word probe returned the wrong requested word. Retain that failure.
- The smaller SmolLM2-135M returned real protocol-shaped CPU responses within the 30-second limit. Both campaign responses merely copied the incumbent with `...` explanations. Rust rejected both duplicates: **two proposal attempts, zero admitted/evaluated candidates**.
- The non-AI arm evaluated two fixed configurations. The incumbent and both candidates satisfied all four positive obligations; candidates reduced two negative false positives to one, but did not strictly improve the frozen primary recall objective. The incumbent remains winner.
- Both arm baselines and incumbent reconstructions matched. There were no unresolved/unknown native attempts. Both winners are identical, so **no confirmation campaign ran**. Do not force confirmation, grant replacement proposals, change the objective or resample the completed pilot to manufacture a win.
- Native model `run` returned exit **4** and its report says `status: failed` because the proposal attempts were rejected. Lifecycle `status` can say `completed` because the campaign concluded durably; that is not model qualification. Finding remains `DEFER`, adoption-ineligible, and native `real_model_qualified: false` is preserved.

## Evidence and its limits

Portable committed summaries under `docs/validation/ghost-research-real-model/`:

- `pilot-result.txt`: exact JSON bytes copied from the original completed pilot result.
- `preregistration.txt`: exact JSON bytes of the outcome-independent frozen protocol and split identities.
- `verification.txt`: helper source hashes, fresh closeout checks, reused test evidence, result identities and qualification limits.

These are summaries, not shipped raw evidence, weights or binaries. The raw result's `publication.committed: false` records its original pre-commit creation; inspect Git for the subsequent local checkpoint state.

Local/ignored primary evidence:

- `.agent-work/qualification/squad-v2-pilot-v1/pilot-result.json`: reconciled result.
- Same root: `store/`, `commands/`, `exports/nonai/`, `exports/model/`, frozen winner configurations, runtime policy, original preregistration, and failure/correction/cleanup receipts.
- `.agent-work/qualification/squad-public-source/dev-v2.0.json`: pinned public dataset bytes.
- `.agent-work/qualification/local-model-b11718/`: runtime, Qwen weights, structured schema and failed/superseded probes.
- `.agent-work/qualification/local-model-smollm2-135m/`: Smol weights and accepted identity-bound `readiness-v3-*` evidence. Earlier fallback probes are superseded.
- `.agent-work/qualification/closeout-20261018T084924Z-4c4b32/`: closeout test/preparation logs, preserved-file manifest, staged scan, graph analysis and pre/post-commit readback receipts.

Qualification executable: `.agent-work/adaptive/resume-20261017/frozen-v4/ghost-research.exe`, SHA-256 `af1b1efeb094806cf8258d744383d8df05703565047199a64dde572f13a4487d`. The different `target/debug` binary is not covered by this pilot. A new machine must rebuild and rerun; portable summaries cannot substitute for absent raw evidence.

### Verification scope

- Completed consuming Python evidence: **10 helper + 9 proposer + 35 benchmark tests = 54**. Helper tests were rerun at closeout; the two existing consumers were reused only after source/log identity reconciliation. Do not add overlapping repeated runs to the total.
- Fresh closeout preparation reproduced all three original benchmark/provenance files exactly, without ranking or inference.
- Independent helper review's overlap finding was reproduced RED, fixed, tested GREEN and re-reviewed PASS; current exact hashes were reconciled.
- **53 distinct report-bound trial artifacts** were rehashed and their lengths checked. Native status, saved reports and exported `report.json` bytes agree.
- All **273** prior engineering source hashes still match. The historical 522 Rust tests / 231 journey checks were not rerun and must not be presented as fresh.
- Staged changed-symbol analysis on repository alias `ghost-research` reported **MEDIUM**, 29 symbols and four preparation flows for the pre-handoff ten-file stage. Flows were preparation `main` through split/conversion/hash/validation helpers, not edits to shared native execution. Final staged analysis is retained in the closeout directory; graph metadata is not scientific acceptance.

### Data interpretation

The data is public SQuAD 2.0 with original human annotations, pinned at repository revision `240e165ab706d95bd4323653bb92421f446208cf`, raw SHA-256 `80a5225e94905956a6446d296ca1093975c4d3b3260f1d6c8f68bc2ab77182d8`. It is an **answer-span coverage and empty-context abstention diagnostic**, not software evidence retrieval, QA accuracy, standard SQuAD EM/F1 or sufficient-rationale recall. Attribute the dataset/Wikipedia sources and retain CC BY-SA 4.0 for derived data, separately from implementation-code licensing.

Each split has one paragraph as its entire corpus, four positives and two negatives. This preserves human negative-judgment scope, but leaves only one clustered topic per split. Public model-training exposure and semantic independence are unknown. No local human re-adjudication or annotator identities were fabricated. Confirmation was programmatically prepared/validated but never given to the model or used by a campaign; same-user file access is not an OS sandbox. The baseline recall ceiling is an observed valid outcome.

## Operational traps

- Killing a background launch shell did **not** kill native `llama-server.exe` children. Reused loopback listeners caused stale-model responses. Keep the superseded probes; do not count them as Smol evidence. Verify exact executable, live process identity, alias, model path and port before stopping only the owned server, then read back listener absence. Never kill saved/guessed PIDs.
- Use a fresh port and `/props` model-path/alias checks before/after requests. Request `model` strings and `/health` alone do not attest serving weights.
- Smol's final runtime used built-in ChatML with `--no-jinja` and the bounded JSON schema. Default Jinja handling fed an assistant-prefix token into the schema sampler and returned HTTP 400. Runtime setup is recorded in `model-runtime-policy.json`; no adapter code was relaxed.
- All owned native test servers were stopped and ports 49171/49173/49175 refused connections. Assets remain, but no active/always-on endpoint is promised. Recheck resources before provisioning or inference; disk is tight. Do not delete preserved evidence or unrelated caches.

## Safe next-session commands

From the Research worktree, these do not rerun a stochastic proposal campaign:

```bash
git status --short --branch
git log -1 --format=fuller -- docs/GHOST-RESEARCH-QUALIFICATION-HANDOFF.md
python -B -m unittest discover -s research/qualification/tests -v
base='C:/Users/pc/Documents/projects/ghost-research-m0'
bin="$base/.agent-work/adaptive/resume-20261017/frozen-v4/ghost-research.exe"
store="$base/.agent-work/qualification/squad-v2-pilot-v1/store"
"$bin" status --store "$store" --study-id nonai
"$bin" status --store "$store" --study-id model
```

For a separate preparation-only replay, follow `research/qualification/README.md` with a new output root. Preserve the completed study and confirmation-use rules. Native provenance remains fixture conformance; independent public labels do not authorize rewriting report kinds or adoption flags.

## Remaining work, in order

1. Qualify a more capable **self-hosted open-weight** proposer with adequate resources before another autonomous-research claim. Preserve these negative results. Do not silently switch to paid/API-only inference or loosen protocol/deadline/duplicate rules to make a tiny model pass.
2. Preregister a larger, task-relevant independently labelled benchmark before another efficacy run. Do not select only tasks on which this incumbent fails. Equal candidate opportunity caps are not compute-budget parity or statistical evidence.
3. Scientific provenance/intake, reviewed cross-arm orchestration, compute-budget parity, adaptive frozen-finalist replication, generated-code isolation and Factory adoption are separate gates. Current code cannot issue scientific confirmation merely by loading a new dataset.
4. Preserve separately owned untracked `research/benchmarks/`, `scripts/research_benchmark_intake.py`, and the inherited generated tooling (`.claude/`, `AGENTS.md`, `CLAUDE.md`, `agents-checklist.md`). They were not part of this commit or its acceptance. Their existence is not authorization to integrate or certify them.
5. No push, merge or deployment follows from this handoff. Stashes and all raw evidence remain preserved.
