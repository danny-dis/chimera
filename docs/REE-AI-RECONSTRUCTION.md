# AI reconstruction qualification (trusted authored inventory fixture)

> This records the `8723af1` inventory checkpoint. The subsequent [authored expansion](REE-AI-EXPANSION.md)
> adds interval/query reconstruction, explicit bounded seeded repair and the review follow-up fixes.
> Its separate source-bound receipts determine acceptance for the newer scripts; historical results below are not fresh reruns.

## Scope

`scripts/verify_ree_ai_reconstruction.py` adds an opt-in qualification lane to the existing Ghost CLI. It does not replace REA, change the Rust scheduler or enable a native OpenCode runtime automatically. `ghost run` uses its existing custom-worker protocol through `scripts/ree_ai_worker.py`.

The authored example is a small inventory ledger, not just arithmetic: receive stock, reserve available stock, release reservations and ship reserved stock; preserve zero rows; sort SKUs; report totals; reject invalid shapes and stock operations with explicit error precedence. Thirty independently authored expectations cover successful sequences, bounds and failures. The original is checked against those expectations before they are used to judge an AI candidate. The protected comparison API supplies parsed JSON, so malformed-JSON and wrong-argv-count clauses are not covered by these 30 comparisons and remain unqualified unless separately probed.

The model receives the operator-authored approved contract and opaque evidence/source identifiers, **not** the original implementation, full REA evidence, evaluator or expected outputs. The source-module observation proves identity/location only; it does not authenticate the contract's behavior. This lane does not derive or approve requirements automatically.

## Execution contract

- Explicit source-bound build receipt, Node executable, pinned REA dispatcher, native OpenCode executable and `opencode/...-free` model are required. No package installation, paid-provider fallback or global configuration write occurs.
- `--allow-authored-external-model` permits transmitting the authored test contract. `--trusted-local-execution` permits running the authored original and generated candidate. Neither flag authorizes transmitting arbitrary private projects or running hostile programs.
- A fresh output under an existing ignored `.agent-work/ree` parent is required. Previous failures and candidates are retained, not overwritten.
- Real REA inspection and restart read-back precede an approved handoff. The blank candidate repository contains a public README only; no equivalent implementation is copied into the builder.
- The custom worker has fresh per-run HOME/XDG, APPDATA/LOCALAPPDATA, temporary and PowerShell module-cache paths, plus an explicit OpenCode primary agent. Sharing, snapshots, auto-updates, external directories, shell execution, web tools and subagents are disabled by the supplied configuration. File-editing tools remain available inside the candidate workspace. These are agent-level policy controls, **not OS sandbox isolation**.
- Model stdout/stderr are retained with byte quotas and deadlines. Strict JSONL validation rejects malformed/duplicate/nonfinite fields, errors, unmatched sessions/messages, forbidden tools, incomplete steps and absent edits/text/cost records. A completed model is still `completed_not_accepted`.
- The Factory's typed job/test/terminal log is checked separately. Its syntax/empty-request smoke test is not behavioral acceptance. Protected original/candidate comparisons against all authored expectations and an intentionally wrong candidate determine this qualification's acceptance.
- Receipts bind exact scripts, fixture, build inputs, binaries, approved handoff, logs, model events and comparison artifacts. Local hashes are not signatures or authenticated remote-model attestations.

## Invocation

Run from the feature worktree with a verified Python interpreter. The build receipt must still match all Rust/Cargo inputs and the CLI binary.

```bash
python scripts/verify_ree_ai_reconstruction.py \
  --build-receipt .agent-work/ree/resume-20261015-221424/commit-build.json \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --opencode C:/Users/pc/AppData/Roaming/npm/node_modules/opencode-ai/bin/opencode.exe \
  --model opencode/muse-spark-1.3-contributor-free \
  --output C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/ai-continuation/NEW-RUN \
  --allow-authored-external-model --trusted-local-execution
```

Installed paths/model catalog are host-specific and must be rediscovered on another host. Do not reuse `NEW-RUN` after any attempt.

## Performance interpretation

The worker records wall time and sampled summed RSS for the OpenCode process tree at 100 ms intervals. Summed RSS may double-count shared pages and miss between-sample peaks; it is not exact peak working set, total system memory, a memory quota or a matched-input speedup benchmark. Provider and comparison stages retain separate wall times. No measured speedup is claimed.

## Qualification status

The final source-bound run **passed**: `.agent-work/ree/ai-continuation/commit-final/live-004/qualification.json`. Actual pinned REA inspected the authored original; a fresh Muse Spark (`opencode/muse-spark-1.3-contributor-free`) invocation wrote a candidate from the approved contract, without copying a prepared implementation. All **30 protected scenarios passed** for both original and candidate. The deliberately wrong candidate was rejected on **29 scenarios**. Original/protected inventories and the exact model-request/stream/report/candidate bindings were independently rechecked unchanged.

The final model invocation recorded **124.203 seconds**, **$0.00 reported cost** and **690,176,000 bytes (658.2 MiB) sampled summed process-tree RSS**. The enclosing Factory builder stage took 132.078 seconds; inspection took 59.016 seconds, and positive/negative comparison stages took 59.422/58.937 seconds. These are observations from one run, not speedup or representative-capacity benchmarks.

Focused final checks passed **17 tests and 103 subtests**. Independent source-bound follow-up review passed, including the Windows environment repair. Final full-suite and commit/index receipts are retained under `.agent-work/ree/ai-continuation/commit-final/`; the handover records the reconciled totals.

Retained attempts are not interchangeable: `live-001` failed because scenarios referenced an unapproved obligation ID; `live-002` passed before the last guard edits; `live-003` failed the unchanged allowed-file guard after PowerShell created its module-analysis cache relative to cwd when LOCALAPPDATA was absent. The cache was not a recorded model write. The repair assigns operation-local Windows app-data/temp/module-cache paths, keeps the strict file inventory, and was separately exercised with actual native PowerShell, which exited 0 and left an empty candidate directory. That native probe is `windows-cache-check/receipt.json`. The final fresh `commit-final/live-004` is the accepted current-source run.

A low-priority review suggestion remains: use type-sensitive equality for persisted-receipt metadata as well as scenario content. No scoped acceptance bypass was demonstrated; independently checked CLI verdicts and exact retained-byte hashes remain in place. Extra environment-failure regression tests suggested by the narrow follow-up are also maintenance work, not claimed implemented.

## Remaining scope

This is an authored JavaScript CLI lane. Broad program reconstruction, automatic behavior discovery/approval, adversarial isolation, cryptographic semantic authentication, power-loss recovery, browser/native/managed/mobile/firmware support, actual APK/device qualification and upstream replacement/upgrade automation remain separate gates.
