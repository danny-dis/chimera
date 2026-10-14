# Ghost Research first implementation slice

Base: `983342baabb0a876dfee1f8ec3c9f6c816c9099a`.
Branch: `feat/ghost-research-m0`.
Worktree: `C:/Users/pc/Documents/projects/ghost-research-m0`.

At build start, the dirty primary `ghost-factory` checkout was preserved and no commit/publication was authorized. The user subsequently authorized a local Research checkpoint commit; no push, merge or deployment is authorized. This slice implements foundations and an executable offline context-selection pilot; it does not claim complete GR-M0 acceptance.

Ownership:
- Contract lane: `crates/ghost-research/src/contracts/`, `src/error.rs`, `src/strict_json.rs`, `tests/contract_validation.rs`.
- Capture lane: `crates/ghost-process/src/{lib,capture,receipt}.rs`, new capture tests.
- Integrator: manifests/lockfile, neutral storage and Factory store extraction, subsequent executable pilot integration.
- Benchmark lane after contracts: new `research/context-selection/` only.

Existing-symbol impact was checked against the current Ghost Factory index, not Chimera:
- `output_with_limits`: CRITICAL; one direct caller, fourteen impacted symbols, ten affected processes.
- `output`: CRITICAL; three direct callers, twenty-two impacted symbols, twelve affected processes.
- Store `acquire_lock`, `stage_temp`, `commit_staged`: LOW; four/three/three direct callers; nine/seven/seven impacted symbols, two affected processes.
- `JobLock`: LOW; one direct caller, ten impacted symbols.

Capture wrappers retain their public signatures and output/error semantics. Factory domain state/CAS/cancellation policy stays in Factory. Shared storage contains only stable kernel locks and atomic bounded byte records. Process ownership is not a security sandbox. Confirmation support must fail closed until registry/provenance/recovery contracts are implemented.

One serialized Cargo build queue; agents do not run competing builds. Controller verifies authored tests and existing consumers, followed by spec-compliance and quality reviews. Local checkpoint commits were subsequently authorized by the user. Pushes, package publishing, global toolchain changes and model/cloud spending remain outside scope.

The historical primary-checkout prerequisite baseline passed 129 tests; nine were unrelated WIP tests absent from this accepted-base worktree. Current checkpoint results and remaining gates are recorded in `docs/GHOST-RESEARCH-HANDOFF.md`. A running build is not a pass.
