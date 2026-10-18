# Real-model and independent-label diagnostic

This additive qualification lane uses the existing Research controller and registered ranker/evaluator unchanged. It does not implement scientific provenance, adaptive replication, code generation or Factory adoption.

**Executed result:** read [the pilot result](../../docs/GHOST-RESEARCH-REAL-MODEL-PILOT.md). Its machine-readable receipt is `.agent-work/qualification/squad-v2-pilot-v1/pilot-result.json`, relative to the repository root. The real SmolLM2 CPU campaign returned two duplicate incumbent proposals, both rejected; no confirmation campaign ran. The local transport worked, but useful proposal generation and scientific improvement remain unqualified. Test servers are stopped; assets/evidence are retained. Preparation notes below are not a current model-readiness claim.

## Selected sources

- Final diagnostic model: `bartowski/SmolLM2-135M-Instruct-GGUF`, revision `09816acd5d99df7be770d85ea30822623dab342c`, `SmolLM2-135M-Instruct-Q4_K_M.gguf`, SHA-256 `2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d`; upstream `HuggingFaceTB/SmolLM2-135M-Instruct`, Apache 2.0. Its timed responses were real but duplicated the incumbent; it is not qualified as a useful proposer.
- Model: `Qwen/Qwen2.5-0.5B-Instruct-GGUF`, revision `9217f5db79a29953eb74d5343926648285ec7e67`, `qwen2.5-0.5b-instruct-q4_k_m.gguf`, SHA-256 `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`. Official model weights are Apache 2.0: https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF . Portable CPU runtime: official `llama.cpp` release `b11718`; no system installation or cloud routing.
- Data: Stanford SQuAD 2.0 development set, repository revision `240e165ab706d95bd4323653bb92421f446208cf`, SHA-256 `80a5225e94905956a6446d296ca1093975c4d3b3260f1d6c8f68bc2ab77182d8`. Official source: https://rajpurkar.github.io/SQuAD-explorer/ . The dataset is distributed under CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/). Attribute SQuAD authors and Wikipedia contributors; derived benchmark data retains the dataset's attribution/share-alike requirements. Read the upstream dataset and linked papers for collection/annotation methodology.

This route supersedes neither existing runtime guarantees nor the earlier unapproved software-repository benchmark draft. It deliberately chooses a separate **answer-span retrieval diagnostic**, not a code/software benchmark. Its labels are published human annotations, not assistant-authored examples. Public data may have appeared in model training; unseen generalization is not established.

## Preparation

`prepare_squad.py` verifies pinned source bytes, deterministically selects three article/source/query-disjoint paragraphs without scoring configurations, converts exact human answer offsets to UTF-8 bytes, and exclusively creates frozen manifests/provenance and a preregistration. No question or answer text is printed.

Each split has one paragraph as its entire corpus, four positive queries and two human-labelled unanswerable queries. Negatives are therefore used within their original paragraph scope, never inferred from unjudged cross-document pairs. Positives require at least two supplied gold annotations agreeing on the exact same unique occurrence, with a span no larger than 128 UTF-8 bytes. Ambiguous alternatives are excluded by a predetermined rule. No local human re-adjudication or independent annotator identity is claimed.

From the Research worktree:

```bash
python -B -m unittest discover -s research/qualification/tests -v
python -B research/qualification/prepare_squad.py \
  --source .agent-work/qualification/squad-public-source/dev-v2.0.json \
  --output .agent-work/qualification/squad-v2-pilot-NEW-UNIQUE
```

Use a fresh output path; existing evidence is never overwritten. Download the pinned raw dataset from `https://raw.githubusercontent.com/rajpurkar/SQuAD-explorer/240e165ab706d95bd4323653bb92421f446208cf/dataset/dev-v2.0.json` before invoking preparation. No dataset download or model execution is hidden inside these helpers.

## Frozen pilot contract

The first prepared pilot is `.agent-work/qualification/squad-v2-pilot-v1/preregistration.json`, SHA-256 `7296d36fabd9f0f44ac7c93ee8e181f4b05402bb8dea82afe57292dbb86c259d`. It was written before any search-arm scoring. Raw dataset and generated benchmark text remain local/ignored, not in this source directory.

The non-AI method evaluates the first two unchanged shipped grid configurations in their original order. The model gets at most two proposal opportunities against identical development data and baseline. General `CandidateConfig` bounds remain unchanged for both methods. Malformed, invalid, duplicate and Stop outputs do not earn replacement calls. Equal opportunity caps are not equal compute, wall time, tokens or actual evaluations; report proposal overhead separately.

Use the handoff-bound frozen CLI, not a differing `target/debug` binary. The example below requires a separately prepared fresh root; do not rerun initialization against the sealed `squad-v2-pilot-v1` study:

```bash
base='C:/Users/pc/Documents/projects/ghost-research-m0'
bin="$base/.agent-work/adaptive/resume-20261017/frozen-v4/ghost-research.exe"
q="$base/.agent-work/qualification/squad-v2-pilot-NEW-UNIQUE"
py="$(python -c 'import sys; print(sys.executable)')"
"$bin" init --store "$q/store" --study-id nonai \
  --benchmark-root "$q/development" --python "$py"
"$bin" run --store "$q/store" --study-id nonai --allow-trusted-local
```

Do not execute the model arm until its actual endpoint/model identity and strict response behavior pass readiness. Model policy must use the qualified loopback completion URL, exact model alias, two proposals and a timeout within the existing 30-second controller trial ceiling. No placeholders constitute a working policy.

Freeze both winners from authoritative reports/config bytes before attaching confirmation. If they are identical or the model winner does not beat the non-AI winner on unchanged development under the current strict objective, record no demonstrated advantage and do not access confirmation. Otherwise construct a separate manual one-candidate comparison with non-AI winner as baseline, model winner as sole candidate, unchanged development and captured exploration/confirmation roots. Use one store and preserve confirmation-use accounting. Never rerun stochastic proposals as manual replication.

## Limits that remain

- One paragraph per split is a small passage-level diagnostic, not multi-document retrieval, a powered efficacy study or a software benchmark.
- Answer spans are narrower than complete supporting reasoning; satisfying them is not proof a model understood the answer.
- Mechanical split disjointness is not proof of semantic independence or absence from pretraining.
- Confirmation is excluded from optimizer feedback, not OS-isolated from same-user programs. Retain exposure/access evidence honestly.
- Current native initialization and confirmation hardcode fixture-conformance provenance; current contracts reject confirmatory-study qualification. Preserve these labels and `adoption_eligible: false` rather than rewriting report strings.
- Invalid/failed/partial evidence must remain failure/uncertainty, never a fabricated score. No gain is an acceptable final outcome.

## Historical preparation status (superseded by the executed result)

Portable provisioning was started with an explicit one-GiB free-disk reserve. Runtime help loaded successfully and the archive includes a Sandy Bridge CPU backend. Model download/inference qualification and the actual comparative campaign are not yet complete in this record.

Nine new helper tests passed, and an independent readback checked all 18 converted query/label mappings against pinned original bytes without printing their contents. Repeated preparation refused to overwrite the frozen root and preserved its bytes. Existing proposer tests passed after the additive helpers. A benchmark invocation hit its 180-second subprocess deadline; a separate retained rerun then passed all 35 benchmark tests (`benchmark-rerun.log`). The interrupted invocation remains historical evidence, not an additional pass.

Data-design review accepted the route as an **answer-span coverage and empty-context abstention diagnostic**, not standard SQuAD EM/F1, QA accuracy, semantic evidence recall or scientific qualification. Its suggested balanced 3-positive/3-negative minimum is a study-design recommendation, not an existing engine requirement; this already-frozen descriptive pilot retains four positives and two negatives per paragraph and makes no inferential claim. The review confirms the public dataset license and the need to preserve paragraph-scoped negatives. Helper implementation review remains pending.
