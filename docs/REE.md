# Reverse Engineering Engine (REE)

## Direction and status

REE reuses [REA](https://github.com/morluto/rea) as its initial inspection provider. Ghost owns the investigation interface, scope, budgets, receipts and interpretation; REA owns specialist artifact inspection. Selected operations may become internal only after independent acceptance, benchmarks and rollback qualification. This is not a wholesale REA rewrite.

Implementation plan: [saved plan](../.hermes/plans/2026-10-14-rea-backed-reverse-engineering.md). Tasks: [scoped checklist](../tasks/ree/todo.md). The Rust integration/build checkpoint is `1fbe0e4`; later qualification tools and the AI lane are documented separately. The [current handover](REE-HANDOVER.md) and [2026-10-16 execution record](REE-QUALIFICATION-2026-10-16.md) supersede the older inspection-only execution notes.

The original expanded CLI, file-backed large evidence, opt-in server/API inspection, actual cancellation/restart read-back, feature/semantic traces, views/comparisons and approved handoff/builder/protected comparison were exercised on this host with pinned real REA and authored fixtures. That original builder was a deterministic custom worker. A separate opt-in [AI reconstruction lane](REE-AI-RECONSTRUCTION.md) now adds a real free-model builder and independent protected inventory-program checks; its exact verification state and limits are recorded there. Neither lane establishes automatically inferred requirements, full REA parity, hostile-input isolation or a release approval.

A separate [public behavioral discovery lane](REE-BEHAVIOR-DISCOVERY.md) adds original-only runtime observations and **unapproved, exact-input proposals**. It does not infer general rules or approve a contract. The additive [runtime handoff](REE-RUNTIME-HANDOFF.md) separately requires pinned operator selection/approval, exports selected examples to the existing Factory spec interface and checks exact candidate output with the existing observer. Static REA evidence and runtime observations retain separate authority; local scripted-builder qualification is not fresh AI or unseen-holdout evidence. Qualification state is recorded in those documents and the handover.

An additional [Android skill extension](REE-ANDROID.md) supplies pinned `apk-reverse` procedures/helpers and a passive integrity/status command. It is **not** an execution-qualified Android provider or an APK HTTP endpoint. Its entry is [`skills/ree-apk-reverse/SKILL.md`](../skills/ree-apk-reverse/SKILL.md).

## Non-JavaScript artifact inspection

The additive [platform expansion](REE-PLATFORM-EXPANSION.md) introduces an operator-only `ghost-ree-artifact` binary for artifact/package inventory, managed PE/CLI metadata and members, and Windows PE resources. These are static inspection profiles, not arbitrary-program reconstruction. JavaScript inspection/runtime approval paths remain unchanged; the platform document records current qualification and unsupported systems.

## First slice

Local operator invocation (output parent must already exist; use a fresh output name):

```bash
cargo run -p ghost-ree --locked --offline -- \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --allowed-root C:/Users/pc/Documents/projects/ghost-reverse-engineering/examples/ree \
  --target C:/Users/pc/Documents/projects/ghost-reverse-engineering/examples/ree/search-app \
  --output C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/manual-001 \
  --trusted-local
```

Use a supported explicitly configured Node executable, not an assumed installation path. The host's PATH-selected Node 26 is `C:/Users/pc/bin/node.exe`; a separate `C:/Program Files/nodejs/node.exe` reports Node 24.15.0 and exceeded the first live adapter's version-probe deadline. This is a retained failed investigation, not a successful inspection or evidence of a process-guard defect. Per-process deadlines are configurable up to 300000 ms; no automatic fallback chooses another runtime.

An additive `ghost-ree` Rust library and standalone operator CLI perform read-only static JavaScript directory investigations through a configured REA CLI. Factory CLI and opt-in server/API integration reuse that library and the existing scheduler, process supervisor and `RunLog` convention. REE does not add a second scheduler or evidence database.

## Factory integration (S4-A)

The Factory CLI accepts `ree inspect` and `ree verify`. With this repository's build, the executable is `target/debug/ghost-cli.exe` on Windows (`ghost-cli` on Unix); its command interface is named `ghost`.

```bash
cargo run -p ghost-cli --locked --offline -- ree inspect \
  --repo C:/Users/pc/Documents/projects/ghost-reverse-engineering \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --allowed-root C:/Users/pc/Documents/projects/ghost-reverse-engineering/examples/ree \
  --target C:/Users/pc/Documents/projects/ghost-reverse-engineering/examples/ree/search-app \
  --trusted-local

cargo run -p ghost-cli --locked --offline -- ree verify FULL_INVESTIGATION_UUID \
  --repo C:/Users/pc/Documents/projects/ghost-reverse-engineering
```

`--repo` is an existing Factory record-root directory; no Git worktree or target build is created. Factory assigns a new UUID, writes `.ghost/runs/<UUID>.jsonl` using the existing `RunLog`, and keeps canonical provider files in `.ghost/runs/<UUID>.ree/`. No caller-controlled `--output` is accepted. Record ancestry is checked before creation, including Windows case aliases; links/reparse points are rejected.

Three typed events are written: `run_created`, `investigation_started`, `investigation_finished`. The terminal event binds retained files by name/size/SHA-256. It is not a builder `run_finished` verdict. `ghost status` shows `inspected`, `inspection-failed`, `cancelled`, or `publication-failed`; `ghost show` displays artifact references and `runtime_verified=false`. Existing builder verdicts remain unchanged.

`ree verify` requires the full UUID and reopens the same record root after restart. It hashes referenced retained files with bounded chunks, checks envelope/state/evidence consistency, and returns the bounded report only for complete inspection. Provider/runtime availability is not needed and the target is not rerun. Verification of a failed/cancelled/publication-failed receipt is a successful **read-back**, not successful analysis. Hash binding is not signed-record authentication, full upstream semantic schema authentication, independent runtime verification, or permission to reconstruct.

Controller cancellation (Ctrl-C registered before invocation) drops the guarded provider future and publishes a cancelled receipt when publication succeeds. An abruptly dropped/killed controller leaves a started/unresolved operation; read-back rejects it rather than resuming or promoting it. This is restart-readable evidence, not resumable sessions or independently verified descendant cleanup. An ordinary provider failure retains failed evidence. A final provider manifest publication failure retains the stale `started` bytes and an explicit `publication_failed` terminal event with the underlying error; it cannot claim completed evidence. Further inability to publish/hash/read back fails loudly and may leave unresolved records.

RunLog appends are single-writer and do not fsync each event. File publication is staged/fsynced, but neither logs nor receipts claim a power-loss guarantee. Evidence can contain target secrets; no automatic model forwarding exists. Current provider capture is file-streamed with explicit quotas and bounded summary/module projection; see [REE-STREAMING.md](REE-STREAMING.md) for exact resource/integrity limits and the current execution record for the real large-evidence run. There is no general artifact store.

The adapter uses `ghost-process::output_to_files` for analysis capture and `output_with_limits` for small probes, reusing owned-process guards, bounded stdout/stderr and deadlines. It uses explicit Node and dispatcher paths and a pinned expected package version; static inspection has no shell evaluation, floating `npx`, implicit setup/install/update, automatic provider substitution, target execution or model call. Reconstruction comparison is a separate explicitly authorized execution path.

An investigation must have explicit caller authorization, a trusted-local acknowledgement and an allowed filesystem root. The target is canonicalized beneath that root. This original JavaScript path intentionally accepts only a directory. The separate artifact operator adds selected file/container inspection; browser interaction and native decompilers remain deferred. Internal links/reparse points and special files are rejected during bounded input inventory. This is conservative admission, not kernel-enforced confinement.

Evidence output must be a new directory outside the target. The process environment excludes arbitrary inherited secrets and Node injection variables and uses operation-local home/cache/temp paths. Output files retain exact provider bytes. Successful reports are compact views, not replacements for canonical evidence.

## Retention and truthfulness

- `manifest.json`: terminal operation state, exact configuration/paths, REA dispatcher hash, Node path/version/size, timing, target inventory, hashes and retained file refs. Full Node/binary hashing is part of qualification, not repeated on every investigation. `started` without a terminal state means interrupted/unresolved, never success.
- `node-version.stdout`/`.stderr`: runtime probe.
- `rea-version.stdout`/`.stderr`: exact version response.
- `readiness.stdout`/`.stderr`: actual dedicated operation help/capability probe, not proof every REA tool is ready.
- `analysis.stdout`: exact original canonical REA JSON.
- `analysis.stderr`: progress and diagnostics.
- `report.json`: compact view with evidence identity, artifact digest, module/graph counts, coverage, limitations and explicit lack of runtime verification.
- `runtime/`: operation-local process working/home/temp directories; retained until explicit operator cleanup.

A nonzero provider exit, deadline, output overflow, malformed result, incompatible version, integrity contradiction or changed target fails the operation. A provider's successful inspection with partial/unknown coverage stays partial/unknown and is not behavioral equivalence. Failed probes retain diagnostics where bounded process capture made them available. Overflow/deadline paths may have no retained partial stream because the shared runner returns an error, not partial bytes; the failed receipt says so.

## Explicit limitations

- Trusted-local only. No filesystem/network sandbox, total RSS/CPU quota, hostile-artifact guarantee, or protection from a privileged concurrent filesystem writer.
- Shared process guards request owned descendant cleanup, but v0 does not independently verify every descendant exited. Receipts state `guarded-not-independently-verified`.
- Input inventory and before/after hashes compare directory/file paths, entry types and file contents, including empty directories. `target_unchanged` is scoped to that inventory; it does not claim unchanged permissions, timestamps, alternate streams or every filesystem attribute. It does not freeze the target or close every TOCTOU race.
- File-streamed stdout and bounded projections support larger retained evidence within explicit quotas. Over-budget results fail closed. Provider-internal result budgets can produce legitimate partial coverage even when Ghost captures all output; streaming is not complete-analysis or constant-memory proof.
- Narrow Rust validation checks selected envelope, operation, identity, target, digest, application graph and coverage fields. It is not a second complete implementation of upstream semantic Evidence authentication/schema validation.
- CLI version/launcher digests record the selected local installation. They are not an independent supply-chain attestation or proof of equivalence to the researched source SHA.
- Local raw evidence may contain sensitive target content. Do not forward it to external models or public reports without separate privacy/redaction review. No automatic external model use exists in this slice.
- Server static-job/API dispatch, large-evidence capture, selected feature/semantic workflows and approved handoff/protected comparison are implemented and narrowly exercised. Resumable provider sessions, broader browser/native/mobile profiles, full REA parity and general automatic reconstruction remain unqualified. The Android knowledge pack does not change that boundary.

## Provisioning

REA is optional; ordinary Rust Factory workflows do not need Node or REA installed. For the qualified local fixture, REA 6.4.0 is installed beneath the ignored `.agent-work/rea-runtime` directory using an exact npm version and lockfile, with install scripts disabled and optional Frida omitted. No global installation or `rea setup` is performed. Production provisioning and upgrades are separate reviewed operations.

Core REA code is MIT, but `THIRD_PARTY_NOTICES.md` and the exact installed dependency/engine licenses govern bundled materials. This slice does not redistribute REA or acquire commercial engine rights.

## Source-bound real qualification

Run one controlled Cargo build and retain its receipt before invoking the real-provider verifier. Both commands require fresh output names; the ignored `.agent-work/ree` parent must exist. The qualifier rejects optimized Python (`-O`, `-OO`, or `PYTHONOPTIMIZE`), record roots overlapping the authored fixture, stale/missing source or executable provenance, and inconsistent retained evidence. The build receipt binds current whole-workspace Rust/Cargo inputs to an actual Cargo compiler artifact; it is local proof, not signed supply-chain attestation.

```bash
python scripts/build_ree_factory.py \
  --receipt C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/qualification-build.json

python scripts/verify_ree_factory.py \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --factory-root C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/qualification-factory \
  --build-receipt C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/qualification-build.json \
  --deadline-ms 180000
```

This host's observed REA version startup exceeded the 60000 ms default during a retained failed run. The example explicitly chooses 180000 ms for each probe/analysis stage; it does not change the adapter default or select another runtime/provider. Qualification records end-to-end time, complete evidence and bounded report sizes, exact source/runtime/binary identity, expected static module/import observations, preserved uncertainty, unchanged fixture and restarted read-back. It is not a general performance benchmark or reconstruction-equivalence test.

## Repeatable expanded qualification

The expanded checks are separate entry points:

- `scripts/verify_ree_cli.py`: source-bound local CLI, all five selected workflows, positive semantic traversal and a deliberately large authored fixture; partial provider coverage is retained, not upgraded to complete.
- `scripts/verify_ree_http.py`: authenticated completion, observed active-analysis cancellation, actual server restart and exact retained HTTP response bodies. It requires `psutil` for owned-process observation.
- `scripts/verify_ree_reconstruction.py`: actual REA inspection, an explicitly authored approved contract, scripted Factory worker, typed terminal verdict/log hash, protected correct/wrong comparisons and additional valid/rejection cases against the built candidate. This is not an LLM or automatically inferred contract.

All take explicit `--build-receipt`, `--node`, `--rea` and fresh `--output` paths. For example, after creating the source-bound build receipt above:

```bash
python scripts/verify_ree_cli.py \
  --build-receipt C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/qualification-build.json \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --output C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/qualification-cli
```

Use the HTTP/reconstruction entry point with a different fresh output name for each. The output parent must already exist below the local ignored REE evidence directory. The authored verifiers explicitly select 300000 ms per provider stage; the adapter default remains unchanged. Use a verified Python interpreter with the required dependencies; no automatic package/runtime/tool installation occurs. Preserve failed/interrupted output rather than reusing its directory. Final records must bind the exact current source/helper and binary identities; exit code 0 or a started background runner is not acceptance. See the [execution record](REE-QUALIFICATION-2026-10-16.md) for real results and limitations.

## Evolution boundary

Promote an internal operation only after it passes representative fixtures, independent oracle/holdout cases, failure/uncertainty tests and matched-input resource/latency comparison against the REA-backed baseline. Keep provenance, upstream credit, baseline/champion and explicit rollback. Agreement with REA alone is not a correctness oracle; the candidate cannot change its evaluator or approve its own promotion.
