# Factory local-worker qualification — bounded first slice

Base: main `30c8024`. Scope: Factory only; preserve tasks/todo.md and the unrelated Research plan. No commits, pushes, installations, global configuration changes or hosted inference are authorized by this build request.

Closeout authorization: the user subsequently requested a local commit of the completed work. This authorizes the scoped implementation/tests/docs checkpoint only, not push, installation, hosted inference or deployment. The commit containing this plan is the local-worker checkpoint; discover its hash with Git history.

## Deliverable

An explicit Ollama custom worker, exercised through the existing Factory coding acceptance harness, plus ordered qualification/selection of operator-supplied model candidates. Selection requires independent code acceptance; listing a model, copying a file, emitting final, or merely serving a completion never qualifies it. The milestone is a small Python coding qualification, not general app/autonomous/local-model acceptance.

## Contracts

- Native Ollama HTTP API, literal numeric loopback endpoint only, no userinfo/query/fragment/path, environment proxies disabled, redirects rejected, no credentials and no hosted fallback/pull endpoint.
- Exact operator model ID and installed digest required; reject remote_model/remote_host/cloud-backed entries, require positive local model size and GGUF metadata. Recheck digest before/after generation and before applying files. This verifies cooperative server metadata, not offline egress or weight-license attestation.
- Worker may read/write only explicit bounded relative file names within its candidate cwd; reject traversal, Windows device/alternate-stream names, links/junctions and duplicate paths. Validate all returned files before writing. No model-controlled shell/tool execution. Partial I/O failure still fails; not a cross-file atomic transaction or hostile-code sandbox.
- Factory owns evaluation and commits candidate output. Preserve the source repository and acceptance inputs. Existing OpenCode harness behavior remains compatible.
- Qualifier runs candidates in operator order and selects the first independently accepted result; records failed attempts too. No automatic model discovery/hosted fallback, no global ready bit, no claim the selected recipe is a durable authorization.
- Retain model digest, adapter/interpreter/CLI/checker hashes and per-candidate acceptance results. Reuse of stale receipts is not implemented. Recipe pins model digest on subsequent worker runs.

## Acceptance

1. Unit/loopback HTTP tests: endpoint/proxy/redirect policy; missing/remote/wrong digest model; malformed/truncated/oversized responses; timeout; unauthorized/duplicate/traversal/link paths; wrong cwd; no final on failure.
2. Existing Python regression suite remains green.
3. Real frozen Factory CLI with a labeled scripted loopback Ollama fixture: correct code accepted, incorrect code rejected, failed worker never selected, next explicitly supplied candidate may be tried. Verify candidate/evidence and source hashes.
4. Actual local endpoint probe retained separately; absence blocks real-model qualification, never substituted with fixture evidence.

## Research and impact

Mechanisms: https://docs.ollama.com/api/tags (digest and remote fields), /api/show (local model details), /api/chat (non-streaming generation). Prefer native API over OpenAI compatibility because a loopback Ollama server may still serve cloud models.
GitNexus upstream impact for scripts/verify_model_run.py::main: LOW, one direct file caller, no indexed processes. acceptance_pass: LOW, one direct caller, two upstream nodes. Index is historical; new files have no callgraph coverage.

## Environment discovery

No ollama, llama-server or lms on PATH, no matching running runtime process, ports 11434/1234/8080 closed, .ollama/models empty. No local inference demonstrated. Frozen tested CLI exists with SHA-256 f9463861393a87806c34840a95e4f583f5b88042eebc1a7b4004ff5b6add091f. Rust source is not part of this slice; reuse the verified binary rather than rebuild unchanged Rust.

## Bounded slice outcome

Implemented worker, native transport, ordered qualifier, shared harness option and negative/fault tests. Initial review reproduced a hardlink overwrite (24/25 unit tests initially passed); production now rejects multiple hardlinks. Also fixed truncated Content-Length acceptance and malformed capabilities. Timeout propagation records uncertain work and blocks later dispatch; source changes/missing inputs fail closed. Follow-up source review PASS within declared trusted-local scope. GitNexus does not index these new files: direct impact attempts returned UNKNOWN/not found, not cleared blast radius; detect_changes saw only the known harness main and unrelated task-note edits.

Consuming verification-v3 passed 132 Python tests with no failures/skips and unchanged source, superseding the historical v2 pass. Principal receipts, selected recipes and reports now preserve explicit scripted-fixture/unverified-local-service provenance with inference_attested false; Ollama program metadata names the Python interpreter. A mismatched/missing provenance regression is included. The frozen CLI executed wrong-code/error/good scripted-service candidates; only the independently accepted candidate was selected, with all 22 held-out checks. Original repositories and evaluator inputs were preserved. Actual-local-attempt-v3 returned BLOCKED/selected null because the real local service is unavailable. No Rust source changed or Rust suites rerun. No commits/pushes/installs.

The implemented path is accepted against the scripted fixture; real local-model qualification and the full local app/resume milestone remain blocked/pending. Next: explicitly provision a local open-weight model/runtime, run a new real qualification, then build a full app and exercise serial checkpoint/resume with it. See docs/FACTORY-HANDOFF.md and docs/LOCAL-WORKER-QUALIFICATION.md.

Commit closeout: v3 acceptance source/interpreter/CLI identities and log hash rechecked against disk, unchanged. Unrelated task-note and Research-plan bytes were frozen separately for post-commit preservation checks. Current live headroom was about 8 GiB RAM total, 1.8 GiB available and 6.8 GiB free disk; select a small quantized local model only after checking resources again. No new inference, installation or source changes were performed during closeout.
