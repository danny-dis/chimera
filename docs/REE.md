# Reverse Engineering Engine (REE)

## Direction and status

REE reuses [REA](https://github.com/morluto/rea) as its initial inspection provider. Ghost owns the investigation interface, scope, budgets, receipts and interpretation; REA owns specialist artifact inspection. Selected operations may become internal only after independent acceptance, benchmarks and rollback qualification. This is not a wholesale REA rewrite.

Implementation plan: [saved plan](../.hermes/plans/2026-10-14-rea-backed-reverse-engineering.md). Tasks: [scoped checklist](../tasks/ree/todo.md). The first operator slice and local Factory record/read-back integration (S4-A) are implemented. Their tested acceptance surface, receipts and remaining gates are recorded in `REE-EXECUTION.md`; this does not establish complete reverse engineering or reconstruction.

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

An additive `ghost-ree` Rust library and standalone operator CLI perform one read-only static JavaScript directory investigation through a configured REA CLI. The S4-A integration also exposes the same provider through the existing Factory CLI and `RunLog` convention (below). Server scheduling and shared process supervision remain unchanged. REE does not add a scheduler or evidence database.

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

RunLog appends are single-writer and do not fsync each event. File publication is staged/fsynced, but neither logs nor receipts claim a power-loss guarantee. Evidence can contain target secrets; no automatic model forwarding exists. Provider capture still has the original in-memory quota: this integration does **not** deliver large-evidence streaming/paging, server/API dispatch, or a general artifact store. See `REE-EXECUTION.md` for execution gates.

The adapter uses `ghost-process::output_with_limits` for owned processes, concurrent bounded stdout/stderr and deadlines. It uses explicit Node and dispatcher paths and a pinned expected package version; there is no shell evaluation, floating `npx`, implicit setup/install/update, automatic provider substitution, target execution or model call.

An investigation must have explicit caller authorization, a trusted-local acknowledgement and an allowed filesystem root. The target is canonicalized beneath that root. Initial support is intentionally only a directory; archives, browser interaction and native decompilers are deferred. Internal links/reparse points and special files are rejected during bounded input inventory. This is conservative admission, not kernel-enforced confinement.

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
- Bounded in-memory stdout capture limits this release to small/medium evidence. Very large REA reports fail closed; streaming and paging are later work.
- Narrow Rust validation checks selected envelope, operation, identity, target, digest, application graph and coverage fields. It is not a second complete implementation of upstream semantic Evidence authentication/schema validation.
- CLI version/launcher digests record the selected local installation. They are not an independent supply-chain attestation or proof of equivalence to the researched source SHA.
- Local raw evidence may contain sensitive target content. Do not forward it to external models or public reports without separate privacy/redaction review. No automatic external model use exists in this slice.
- Server job/API dispatch, large-evidence streaming/paging, resumable sessions, browser/native/mobile targets, feature tracing, reconstruction and differential verification remain future slices. S4-A currently integrates only local CLI records and restart read-back through the existing RunLog.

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

## Evolution boundary

Promote an internal operation only after it passes representative fixtures, independent oracle/holdout cases, failure/uncertainty tests and matched-input resource/latency comparison against the REA-backed baseline. Keep provenance, upstream credit, baseline/champion and explicit rollback. Agreement with REA alone is not a correctness oracle; the candidate cannot change its evaluator or approve its own promotion.
