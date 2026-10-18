# Ghost Research — real-model pilot result

## Outcome

**The local inference path was exercised with real open-weight weights, and the first public-human-labelled diagnostic was run. Useful model proposal generation and scientific gain are NOT qualified.**

- Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.
- Branch/base: `feat/ghost-research-m0`, `2656f60eef42ff906d3c62dcf7aff75490bc6162`.
- Machine-readable authority: `.agent-work/qualification/squad-v2-pilot-v1/pilot-result.json`.
- Original engineering handover remains `GHOST-RESEARCH-NEXT-SESSION.md`; its model-unavailable statement describes the earlier checkpoint. This continuation does not change its historical Rust-suite receipts into fresh tests.
- No existing tracked runtime source changed. For the local checkpoint state, read Git and `GHOST-RESEARCH-QUALIFICATION-HANDOFF.md`; the raw pilot receipt records its original pre-commit publication state. Nothing was pushed or merged. Other benchmark/intake preparation appearing concurrently was not modified or included in this qualification.

## Decisions executed

### Local model

Downloaded pinned model/runtime artifacts without a system-wide install or hosted fallback:

1. **Qwen2.5-0.5B-Instruct Q4_K_M**, official `Qwen/Qwen2.5-0.5B-Instruct-GGUF` revision `9217f5db79a29953eb74d5343926648285ec7e67`, weight SHA-256 `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`. Plain adapter probes timed out at 60 seconds and the existing 30-second deadline; a minimal word request returned `PING` instead of requested `PONG`. Do not qualify its instruction following from HTTP success. The first download hit its bounded timeout near completion; an HTTP 206 range continuation preserved the prefix and verified the complete original hash.
2. **SmolLM2-135M-Instruct Q4_K_M**, upstream `HuggingFaceTB/SmolLM2-135M-Instruct`, quantization publisher `bartowski/SmolLM2-135M-Instruct-GGUF`, revision `09816acd5d99df7be770d85ea30822623dab342c`, SHA-256 `2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d`. This smaller model returned protocol-shaped output within the existing deadline, but did not generate a useful admissible proposal.

Runtime: portable official `llama.cpp b11718` CPU x64 archive SHA-256 `92cc529b29a43f9a30e21d490cb2e95062acd0b59af6fee8b3b52b28074f838c`; server executable SHA-256 `181674817da4e1e22581584cbb0e9abc8c9a5dbc0b0e6d93b66a161781d3d046`. Both model licenses are Apache 2.0; runtime is MIT. Actual model files, HTTP requests/responses, executable identities and runtime logs remain under `.agent-work/qualification/local-model-*`.

Final serving configuration: CPU-only, loopback `127.0.0.1:49175`, offline mode, two CPU threads, one slot, 4,096-token context, bounded JSON schema. The schema constrains response structure and explanation lengths, not candidate values or the candidate/Stop choice. Built-in ChatML with Jinja disabled was necessary: the default parser fed an assistant prefix into the JSON grammar and returned HTTP 400. No application adapter/controller source was modified to bypass this.

**Important attribution correction:** terminating the launch shells did not terminate their native server children. Multiple listeners on the reused port let early structured/fallback requests reach an old Qwen server. Those probes are retained but superseded, not accepted as Smol evidence. Exact native executable/arguments/live process identity were checked before cleanup. The corrected run used a fresh port and `/props` model-path/alias checks before and after requests and the model campaign. See `native-server-attribution-correction.json`, `model-runtime-policy.json`, Smol `readiness-v3-*`, and `final-native-cleanup.json`.

All owned native test servers were subsequently stopped, and ports 49171, 49173 and 49175 were read back as refusing connections. Model assets are retained; no always-on model service is promised.

### Independent labels

Used the pinned public **SQuAD 2.0 development set**, not invented examples or blanks from the earlier software-only draft. This is a deliberate separate **answer-span coverage and empty-context abstention diagnostic**, not a software/coding benchmark, QA accuracy, sufficient-rationale recall or standard SQuAD EM/F1.

- Source repository revision: `240e165ab706d95bd4323653bb92421f446208cf`.
- Acquired raw-file SHA-256: `80a5225e94905956a6446d296ca1093975c4d3b3260f1d6c8f68bc2ab77182d8`.
- Source: https://rajpurkar.github.io/SQuAD-explorer/ . Cite Rajpurkar, Jia and Liang (2018), https://aclanthology.org/P18-2124/ . Dataset/derived subset attribution and share-alike requirements are CC BY-SA 4.0, separate from implementation-code licensing.
- Deterministic, score-independent eligibility selected three article/source/query-disjoint paragraphs. Each split has one entire original paragraph as its corpus, four positives and two gold unanswerable questions. This preserves the paragraph-relative scope of human negative judgments.
- Positive offsets are converted from original character positions to UTF-8 byte intervals. At least two supplied gold annotations must agree on one exact unique occurrence; alternative spans/occurrences are excluded. No local human adjudication or named independent annotator identities are claimed.
- All 18 selected query/label mappings were independently checked against pinned original bytes without printing their text. Repeated preparation and changed-input controls refuse to overwrite or manufacture data.
- Preregistration SHA-256: `7296d36fabd9f0f44ac7c93ee8e181f4b05402bb8dea82afe57292dbb86c259d`, frozen before any search scoring.

The overlap-occurrence bug found in helper review was reproduced, corrected and regression-tested. Recomputing all three selected manifests/provenance with the correction produced exactly the same frozen artifacts. Broader helper review plus bounded correction re-review passed. Exact source review hashes were independently reconciled.

## Actual experiment

Both arms used the identical development data, incumbent, registered ranker/evaluator and two-opportunity cap. The non-AI arm used the first two unchanged shipped grid configurations. The model received two proposal opportunities, with rejection feedback before its second response. Readiness probes were separate retained overhead, not hidden replacement search calls. Equal opportunity caps are **not equal compute or actual candidate evaluations**.

### Non-AI arm

- Native command exit 0; execution status `completed`.
- Incumbent: recall 1.0, all four obligations satisfied, two negative-query false positives.
- Both fixed candidates: recall 1.0, all four obligations satisfied, one negative-query false positive each.
- Neither satisfies the frozen strict primary-improvement rule. Winner remains the incumbent; finding `DEFER`, adoption-ineligible.
- Independent reconstruction exactly matched.

### Model arm

- Correctly identified Smol CPU inference produced two complete HTTP responses within the configured limits.
- Both copied the incumbent configuration and emitted `...` for explanation fields.
- Native controller rejected both duplicate configurations: **two proposal attempts, zero admitted candidates, zero candidate evaluations**. No replacement calls were given.
- Native command exit 4; execution status `failed` because proposal attempts were unsuccessful, not because baseline or reconstruction failed. Scientific finding remains `DEFER` / `no_admitted_candidate`.
- Baseline and reconstruction succeeded and matched. No unknown/unresolved native attempts remained.
- Native `real_model_qualified: false` and operator-unverified model flags are preserved. Sidecar model-path observation does not silently upgrade the application's qualification contract.

### Final comparison

Both arms retain the same incumbent. There is no admitted model candidate or development superiority. Under the preregistered gate, **no confirmation campaign was started** and no confirmation registry/session was created. Confirmation was excluded from model feedback; it was programmatically selected/validated during preparation, not an OS-inaccessible or demonstrably pretraining-unseen dataset.

No scientific gain, useful autonomous proposer, coding improvement, statistical significance, generalization, speedup or adoption eligibility was established. The baseline ceiling is retained; do not resample this pilot after seeing its scores or relax the objective to manufacture a win.

## Verified and retained

- Current Python consumers: **10 qualification-helper + 9 proposer + 35 benchmark tests = 54**, with logs and enumerated counts reconciled.
- One earlier benchmark invocation timed out; the separately retained 35-test rerun passed. Do not add overlapping runs together.
- All **273** original reviewed source hashes still match the engineering checkpoint. The historical 522 Rust / 231 journey counts were not rerun or claimed fresh.
- **53 distinct report-bound trial artifacts** had their exact raw byte lengths and SHA-256 digests independently recomputed.
- Saved native reports match status readback and exported `report.json` files exactly. Export initially refused a missing parent directory; those failures are retained, and creation of the parent allowed supported exports without source changes.
- Exports: `.agent-work/qualification/squad-v2-pilot-v1/exports/{nonai,model}/`.
- Durable store, raw process/HTTP evidence, frozen winner configurations, command receipts and correction/failure logs remain in the same local pilot root. None were erased to make the outcome look successful.

## Next justified gates

1. Do not promote this tiny model to unattended research: it passed timed transport but failed useful candidate generation. A more capable self-hosted proposer and adequate compute need a new bounded readiness qualification, preserving these negative results rather than silently re-running this pilot.
2. Design a larger task-relevant, independently labelled benchmark before another efficacy run. This single-paragraph public-data diagnostic cannot establish software evidence selection, unseen inputs or efficacy. Choose sampling/labels before scores; do not select only tasks where this incumbent fails.
3. Scientific provenance/intake, a reviewed cross-arm driver, compute-budget parity, adaptive frozen-finalist replication, generated-code isolation and Factory adoption remain separate implementation work. Current native fixture provenance must not be relabelled into scientific qualification.
4. Keep the existing unknown/replay/confirmation fences. Verify live native process and endpoint model identity whenever switching servers; a shell termination acknowledgment and a model string in a request are insufficient proof.
