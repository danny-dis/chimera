# Ghost Research R3a — authoritative study-state foundation

## Scope and ownership

- Base: `98d0a2d`, branch `feat/ghost-research-m0`.
- Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.
- New files: Research `state` reducer, Research file-store adapter, their tests and this task card.
- Existing edit: additive module registration in `crates/ghost-research/src/lib.rs` only. No existing function/class/method is being modified; no existing-call-graph blast radius is claimed. Shared process/storage/Factory implementations remain unchanged.
- The user authorized a local commit of this verified slice during closeout. No push, merge, deployment, model inference, dependency installation or primary-Factory changes are authorized.

## Bounded acceptance

1. Freeze a validated plan in a versioned snapshot with private fields.
2. Derive revision and status from a single replayable event history; reject malformed/illegal histories on decoding.
3. Fence prepared/launched/recorded attempts by identity and provenance, disallow terminal rewrites, and keep unknown-effect attempts distinct from successful receipts.
4. Admit only the baseline digest and canonical-JSON digests of configured selection candidates. Count every preparation against the plan's trial-count ceiling; this is NOT cumulative wall-time/resource accounting.
5. Use short stable record locks, bounded strict JSON, existing atomic-record publication and expected-revision compare-and-swap.
6. Hold a separate store-wide execution lock through a private ownership guard. A second process cannot own any other campaign in this root, but may inspect or cancel a study through short record operations.
7. Reopen snapshots in another process; reject stale concurrent writes, corrupt records and cross-store ownership tokens; preserve abandoned staged bytes as non-authoritative evidence.
8. Terminal completion in this slice is DEFER only. No finding/adoption decision engine is introduced.

## Wire identity and trust limits

Selection digest means SHA-256 of `serde_json::to_vec(CandidateConfig)` in schema-version-1 field order, not arbitrary equivalent JSON bytes. Candidate labels are validated names, not evidence authority. Baseline identity remains frozen in the study plan. Receipts are inline in event history; the reducer validates their shape/identity but does not prove that a process executed. Controller/evidence integration remains a later gate.

This is cooperative trusted-local storage, not protection against a malicious same-user filesystem writer. Linked/reparse store roots and bounded-record paths are rejected, but no hostile-writer TOCTOU containment or hardware power-loss guarantee is claimed. Lifetime ownership gates adapter writes, not operating-system process execution.

## Remaining after R3a

- Full R3: reservations and complete trial/artifact state; referenced-artifact integrity; systematic failpoints around sync/rename/reference publication; crash/launch unknown-effect reconciliation.
- R4: persistent cumulative time/resource reservations and reconciliation, verification-capacity reservation, deadlines, unknown spend, failed/retried attempt accounting, and cancellation wired into process dispatch.
- Pilot integration, complete evidence/adoption/confirmation/reproduction protocols and full CLI journey remain open. The current pilot is unchanged.

## Verification

Useful focused command from this worktree:

```bash
export PATH="/c/msys64/mingw64/bin:$PATH"
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR="C:/Users/pc/Documents/projects/ghost-factory/target"
cargo test -p ghost-research --test state_transitions --test state_wire --test store_recovery --test store_ownership --test store_cas_process --test store_boundaries --locked --offline -- --test-threads=1
```

The history limit reserves its last event for termination. File-store byte admission also reserves the serialized cancellation snapshot, and rejects active records reopened under a limit that cannot retain cancellation. Exact-boundary tests cover both limits.

At task start the existing Research/storage package suites were executed separately before new modules were registered. The authored store tests then reproduced missing-module compile failures before registration/implementation. This establishes missing functionality, not a pre-existing product bug.

Independent read-only spec/security/logic review completed with PASS and no blocking concerns. Suggested follow-up tests cover adapter-level duplicate keys, oversized existing records, linked paths, and more exact boundary cases. This review is not runtime evidence. Review transcript: `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/delegation/live/deleg_432a371b/task-0.log`.

The refreshed worktree index reports the file-store apply entry LOW (zero production callers) and the snapshot apply entry CRITICAL (one production caller, nine impacted symbols, five affected processes, excluding tests). That warning was reported rather than ignored. Its enumerated direct production caller is the new Research `encode_fittable`; Factory manifests have no Research dependency (`ghost-api/Cargo.toml:8-20`, `ghost-engine/Cargo.toml:8-17`, `ghost-runtime/Cargo.toml:9-20`). The cross-Factory flow labels are therefore not evidence that Factory imports or executes this reducer. Shared methods can be over-associated by static code intelligence; full workspace consumers remain a verification gate.

Final verification completed on the final Rust source:

- `cargo fmt --all -- --check`: passed before the consuming run; Rust source was not edited afterwards.
- `cargo test --workspace --locked --offline -- --test-threads=1`: 360 passed, zero failures/ignored. All 360 named cases were independently reconciled against 42 result groups. The six new state/store integration targets contain 27 tests; their names were checked against the executed case inventory.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: passed.
- `cargo build -p ghost-research-cli --locked --offline`: passed.
- Existing pilot smoke journey on the frozen rebuilt executable: 50/50 unique named checks passed; all check entries and declared totals were independently reconciled. Baseline reconstruction succeeded; no candidate was selected; `full_m0_accepted=false` remains explicit.
- 151 product source/lock identities and 65 smoke-manifest identities were independently read back and reconciled. The latter includes retained local test inputs as well as product files, not exclusively committed source. No product source drift was found.
- The frozen executable's `--help` was executed successfully. Its command surface still has `pilot/check/check-candidate/capabilities`; it does not yet expose durable lifecycle CLI commands.
- The 33 Python unit tests from the initial checkpoint were not re-run in this slice; benchmark Python source is unchanged, and the live subprocess smoke journey was re-run.
- Independent source review: PASS. Static added-code secret/injection scan: no findings. `git diff --check`: passed.

Local evidence:

- `.agent-work/research-r3a/verification.json`: command receipts, all executed Rust cases, product source identities and frozen executable digest.
- `.agent-work/research-r3a/{workspace-tests,clippy,build,pilot}.log`: actual command output.
- `.agent-work/research-r3a/pilot/receipt.json`: complete smoke inventory and experimental result.
- `.agent-work/research-r3a/executable/ghost-research.exe`: frozen rebuilt executable, SHA-256 `eff754ae102fbd90dc9f991c3d12cde7a60122e9580d852138e9f66c05e4e2dd`.

The initial cold-cache full-workspace attempt reached its compilation deadline; a second isolated-cache retry was intentionally stopped before switching to the handoff's existing shared cache. Neither incomplete attempt is counted as a pass. The successful consuming run used MSYS2 MinGW, `CARGO_BUILD_JOBS=1` and `CARGO_TARGET_DIR=C:/Users/pc/Documents/projects/ghost-factory/target`. The Research executable was copied exclusively into the evidence directory after rebuilding; its digest was reconciled before/after copying and again after smoke execution. No toolchain or test assertion was relaxed to obtain the pass.

This accepts the bounded R3a library foundation only. Pilot/runner integration, full R3/R4 and full GR-M0 remain open. This verified slice is checkpointed on `feat/ghost-research-m0`; resolve its commit with `git log -1 --oneline -- docs/GHOST-RESEARCH-R3A.md`. No push or Factory-source changes were made. Closeout changes only documentation; product-source and frozen-executable hashes were rechecked against the passing receipt before staging.

Nonblocking review follow-ups: adapter-level duplicate-key/oversized-record/linked-path rejection tests; one combined persisted 4,095-event, exact-byte-limit cancellation/reopen test; and parent-side child readiness/completion deadlines with cleanup in `store_cas_process.rs`. These are not claimed complete.
