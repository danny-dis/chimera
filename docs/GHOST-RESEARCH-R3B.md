# Ghost Research R3b — bounded artifact references

## Scope

- Start: `172a28a`, branch `feat/ghost-research-m0`, isolated Research worktree.
- Controller owns Research module registration, state event/reducer integration, file-store integrity checks and new snapshot/artifact recovery tests.
- Artifact implementation owns only new evidence/port/adapter/direct-test files.
- Review-follow-up implementation owns only adapter-rejection/capacity tests, child helper and CAS-test parent deadlines.
- Shared storage/process/runtime/Factory code and manifests are outside this slice. The user subsequently authorized a local checkpoint commit of verified R3b code/tests/documentation only. No push, inference or deployment is authorized.

## Acceptance contract

1. Capture bounded raw bytes, including binary/empty streams, by literal typed SHA-256 digest and exact byte length.
2. Cooperative per-digest stable locks and the existing synced atomic-record primitive publish logically immutable blobs; deduplication verifies existing bytes, never repairs or replaces corrupt evidence.
3. Add a strict artifact-backed receipt event without rewriting legacy inline events. Reuse reducer identity/transition/provenance rules. An artifact reference proves captured-byte integrity, NOT real execution, metric validity or complete evidence.
4. The file adapter verifies every artifact-backed reference before snapshot publication and on reopen. Missing, over-limit, wrong-length, linked or mismatched blobs fail closed without overwriting the snapshot or evidence.
5. Real child-process interruptions at staged artifact, published artifact, staged snapshot and committed-reference-before-ack boundaries preserve old-or-new authoritative state. Unreferenced/orphan bytes are retained, not interpreted as completed trials.
6. Close R3a duplicate-key/oversized/linked-path adapter negatives, combined 4,095-event exact cancellation-capacity/reopen and bounded CAS child waits.
7. Execute focused negatives, consuming workspace tests, formatting, strict Clippy, build and the live pilot smoke journey; reconcile source/binary/check identities. Independent spec and quality review precede acceptance.

## Interface and compatibility

- `ArtifactStore` exposes bounded `put(&[u8]) -> ArtifactRef` and verified `read(&ArtifactRef) -> Vec<u8>`; the reference carries a typed literal digest and exact `byte_len`.
- `FileArtifactStore` reuses the neutral record mechanics. For study references, open it at `<study-store-root>/artifacts`; final filenames are `<64-lowercase-hex>.json`. Despite the inherited extension, blob contents are raw bytes, not necessarily JSON or UTF-8.
- `RecordedWithArtifacts { receipt, artifacts }` binds explicit stdout/stderr references and optional output to the same pending attempt rules as inline `Recorded`. Each blob is bounded by the frozen plan's `max_output_bytes`; this is not a cumulative stream/disk/campaign budget.
- Existing schema-v1 inline snapshots remain readable and are not upgraded into evidence-backed receipts. The additional tagged event is additive for the new reader; an older reader rejects it rather than silently ignoring evidence. The pure reducer validates identity/history, while the file adapter checks referenced bytes.
- Both adapters share linked/reparse-path validation, including ancestors. Store root input is made absolute before canonicalization so relative input does not silently erase the path being checked.
- A corrupt referenced blob prevents ordinary load/update/cancellation; it does not authorize discarding corrupt history or repairing bytes. Explicit corruption reconciliation is a later gate.

## Impact and limitations

Before editing, worktree-index impact for file-store `read` reported CRITICAL, five direct associations and five affected processes. Actual incoming Research callers are `load` and `update`; the graph also associates Factory filesystem reads with this method. `scheduler.rs:327-336` calls `std::fs::read`, and `terminal_snapshot.rs:123-146` uses filesystem reads. Factory API/engine manifests have no Research dependency. These associations do not demonstrate Factory executes the Research store. `publish` is LOW (two direct callers, no affected processes); reducer `apply_running` is LOW (one direct caller, one affected process); the existing CAS parent test is LOW (zero callers). Full workspace checks remain required.

This slice is not full R3/R4. No cumulative spend reservations, child dispatch/cancellation wiring, process birth/nonce reconciliation, pre-sync shared-storage fault injection, confirmation registry, full R6 evidence contract or durable lifecycle CLI is claimed. Existing inline receipts remain explicitly non-evidence-backed; the pilot still does not use the durable store. Trusted cooperative filesystem only: no malicious same-user/TOCTOU, power-loss, network-filesystem or hostile-code isolation guarantees.

## Verification

Accepted bounded R3b artifact/reference library slice, included in the checkpoint containing this document. Resolve its identity with `git log -1 --oneline -- docs/GHOST-RESEARCH-R3B.md`; its parent is `172a28a`. Final isolated-target commands, source/binary readback and count reconciliation passed. Receipt: `.agent-work/research-r3b/verification.json`. Historical R3a receipts remain unchanged. Full R3/R4 and GR-M0 remain unfinished.

The fresh pre-change Research/storage baseline passed 53 tests. The feature tests first reproduced missing adapter/port/event compile failures. The first focused feature invocation passed 81 tests, but source changed during that invocation; it is not final source-bound acceptance.

A full-workspace shared-target invocation failed two unchanged Factory CLI truth tests. Another primary Factory Cargo build used the same target; the shared `ghost-cli.exe` contained the newer required-check-plan error string from primary `crates/ghost-engine/src/slice/acceptance.rs:65-69`, absent from this Research worktree. No Factory source/assertion fix was made. The contaminated run remains preserved as `workspace-tests.{log,json}`.

Current verification uses the worktree-owned existing `target`, MSYS2 MinGW and `CARGO_BUILD_JOBS=1`, with the cached default development/test profiles. A debug-zero/nonincremental attempt was intentionally stopped because it did not match the existing warm-cache fingerprints and started rebuilding dependencies; its incomplete log/receipt is retained as `workspace-isolated.{log,json}`. It is not a pass. Resume with the owned target and matching default profiles when another checkout is building concurrently. Freeze every executable used for live journeys after its source-bound build; do not treat a shared CLI pathname as stable identity.

Independent bounded spec review passed after requiring full expected-snapshot equality at staged/committed reference boundaries. Quality/security review approved the scoped code. Nonblocking test-harness follow-ups: deadline-proof fixtures for the helper, its kill-then-wait cleanup, and a timeout for the direct artifact test's Windows junction creation. No hostile-writer or hardware-failure guarantee is inferred from these process fixtures.

Final consuming evidence:

- Complete unchanged isolated retry: 388 enumerated Rust tests passed, zero failures/ignored; 47 result groups including empty groups. The five new targets contribute 28 cases including the child-probe test. Earlier focused totals are not added.
- Formatting, strict workspace/all-target Clippy with `-D warnings`, and the Research CLI build passed with unchanged source identities.
- Python benchmark invocation: 33 named tests passed and log totals reconciled.
- Frozen binary help and all 50 uniquely named live pilot smoke checks passed. No candidate selected; baseline reconstruction matched; finding remains DEFER/no adoption.
- All 145 Rust/manifest identities and 75 smoke identities were recomputed and matched. Two smoke entries are preserved ignored temporary benchmark inputs, not product source.
- Frozen binary: `.agent-work/research-r3b/executable/ghost-research.exe`; SHA-256 `34735ce9ccc859de71e9d3c0506322fe9ee24fc93e6c5b1fd32573d12071eb6d`.
- Preserve `workspace-owned-default.{log,json}` as the failed first isolated attempt with scheduler-timing failures. The complete `workspace-retry` passed without changing those assertions; the passing invocation does not prove a permanent absence of timing flakiness.

Supplementary `.agent-work/research-r3b/closeout-checks.json` passed and was read back: independent 33-test Python rerun with before/after benchmark-source/input identities; frozen executable version/capabilities exited zero with PATH restricted to the OS-discovered Windows system directory. These unit invocations overlap and are not added together. No commit, push, inference, deployment or unrelated Factory edit was performed during closeout.
