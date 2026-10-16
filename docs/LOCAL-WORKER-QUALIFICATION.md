# Local Ollama worker qualification

This is a **small coding qualification**, not proof that Factory can build arbitrary apps unattended. It uses the existing trusted-local Factory run and independent Python acceptance checks. Generated code and checks run with host access; this is not a sandbox.

## What is supported

- An explicitly supplied, already running Ollama service on numeric loopback HTTP (`127.0.0.1` or `::1`) and an explicit port.
- Exact installed model names, positive local bytes, GGUF metadata, completion capability and a pinned SHA-256 model digest.
- No automatic model downloads, service startup, provider configuration, API keys, proxies, redirects or hosted fallback. Entries advertising remote/cloud backing are refused.
- Worker context and writes are limited to an operator-approved list of relative files. Model output is JSON file content, never model-selected shell commands. Factory owns all verification and candidate commits.
- Explicit candidate preference order. A worker is selected only after its generated `slug.py` passes Factory's visible checks and the separate held-out cases. A failed worker, wrong code, missing receipt or changed identity never earns selection.

## Run qualification

Provisioning/startup of a local inference service and model is a separate step; this command does not install or start them. Replace the paths and model name below with an actual native Factory executable and an installed model. Choose a new output directory every time.

```bash
python scripts/qualify_local_worker.py \
  --cli "C:/path/to/ghost-cli.exe" \
  --endpoint http://127.0.0.1:11434 \
  --model qwen2.5-coder:1.5b \
  --output .agent-work/local-worker/my-new-run \
  --allow-execution
```

Repeat `--model` to supply additional explicit candidates in preference order. A failed candidate's evidence is retained before trying the next; candidates are not discovered or substituted silently. The example model name is not a claim that it is installed or qualified.

`qualification.json` records source/interpreter/CLI hashes, exact model digest, failed attempts and either a selected worker recipe or `selected: null`. Each executed candidate has its own logs, accepted/rejected repository and independent acceptance report. The selected recipe pins the model digest and allows only `slug.py`; it is not broad write permission. Future tasks require their own file scope and independent checks.

`inference_source` defaults to `unverified-local-service`; scripted tests explicitly use `--inference-source scripted-fixture`. This operator-declared provenance is carried in the principal receipt, selected recipe and acceptance report. It is not attestation: `inference_attested` remains false in both modes. A fixture pass must never be promoted to real-model readiness by copying its principal receipt without sibling files.

Every invocation requalifies; the script does not trust old receipts or maintain a persistent ready flag. The returned recipe is evidence of this bounded workload at that snapshot, not a durable admission token. The adapter rechecks installed model identity around every generation. A changed adapter/interpreter/CLI, changed model or different workload requires new qualification.

An interrupted/timeout harness does not qualify the candidate or permit advancing to the next model. The receipt records uncertainty and requires inspection; it does not claim to have cancelled the inference service or contained all effects. Source changes/missing files likewise block selection and further dispatch.

## Boundaries

A cooperative loopback service's metadata is not proof of physical offline execution, open-weight licensing, authenticated weights or blocked child-network access. `offline_attested` stays false. A local server can itself proxy requests or lie; this implementation rejects declared remote backing but does not attest the server. Keep scripted HTTP fixtures separate from actual model runs.

The adapter accepts only full-file UTF-8 replacements to explicitly approved safe paths. All proposed file paths and contents are validated before writes begin, but an I/O failure can leave a partially written candidate; it fails and Factory must not accept it. The transport bounds bytes and socket inactivity; Factory's existing process supervisor supplies the outer execution deadline. No cross-file transactional write, hostile filesystem race protection or external model cancellation guarantee is claimed.

## Reproducible tests

```bash
python -m unittest discover -s tests/python -v
```

The real-Factory scripted-fixture integration is opt-in:

```bash
GHOST_TEST_CLI="C:/path/to/ghost-cli.exe" \
GHOST_QUALIFICATION_OUTPUT="C:/new/retained/fixture-proof" \
python -m unittest discover -s tests/python -p test_local_worker_qualification.py -v
```

This runs actual Factory processes and independent verification against an explicitly scripted local HTTP service. It deliberately returns wrong code, a worker error, then correct code to test ordered admission. It is **not** a real-model inference test. Never promote its success to an installed model's readiness.

Protocol references: [installed models](https://docs.ollama.com/api/tags), [chat](https://docs.ollama.com/api/chat), [model details](https://docs.ollama.com/api-reference/show-model-details).

## Recorded acceptance of this implementation

`.agent-work/local-worker/verification-v3.json`: 132 Python tests passed, no failures/skips, source unchanged. This includes the real-Factory scripted-service test, all existing Python regressions, local transport/path/identity tests, uncertainty/source-change faults and principal-receipt provenance regression. `.agent-work/local-worker/factory-fixture-v3/` retains each wrong-code/error/good candidate, reports and fixture scope label. The good candidate passed all 22 separate held-out cases; rejected candidates never earned selection. Earlier v1/v2 receipts are preserved as historical snapshots before the final provenance/reporting correction.

`.agent-work/local-worker/actual-local-attempt-v3/qualification.json`: actual endpoint unavailable, exit 1, BLOCKED, selected null, unverified-local-service provenance. There is no completed real local-model acceptance. A future real inference/app proof must have its own evidence directory, model identity and workload-specific acceptance; the scripted service cannot substitute for it.
