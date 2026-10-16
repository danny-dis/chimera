# REE execution checkpoint — 2026-10-14

> Historical inspection-only checkpoint. The [current handover](REE-HANDOVER.md) and [2026-10-16 qualification record](REE-QUALIFICATION-2026-10-16.md) supersede its status and remaining-work list. Historical test/build/live receipts below must not be interpreted as fresh verification of the expanded implementation. The later real-provider checks and their precise limits are recorded separately.

## Scope

Branch `feat/reverse-engineering-engine`, isolated worktree `C:/Users/pc/Documents/projects/ghost-reverse-engineering`, base `983342baabb0a876dfee1f8ec3c9f6c816c9099a`. This checkpoint records the researched plan and first working REA-backed operator slice, not the complete reverse-engineering/reconstruction roadmap. No commit, push, PR update, deployment or global agent configuration change was performed.

Plan: `.hermes/plans/2026-10-14-rea-backed-reverse-engineering.md`; task list: `tasks/ree/todo.md`; usage and caveats: `docs/REE.md`.

## Implemented and exercised

- Additive `ghost-ree` Rust library/operator CLI; existing Factory CLI/server/shared process implementation unchanged.
- Explicit trusted-local authorization, canonical root/target containment, bounded file/directory input inventory, entry-type checks, symlink/reparse/special-file rejection, unique evidence output outside target.
- Pinned REA 6.4.0 CLI, explicit Node/dispatcher, supported runtime/version check and operation contract probe; no shell concatenation, silent provider/runtime fallback, setup, target code execution or model use.
- Minimal child environment and operation-local home/cache/temp paths. Deadline/stdout/stderr/heap limits reuse the existing owned-process substrate.
- Exact provider output/diagnostics retained separately from a bounded report. Failed probes and provider outputs remain failures; no success from truncation, malformed selected metadata, integrity contradiction or persistent target-inventory mutation.
- Selected REA evidence/identity/target/digest/coverage validation; complete/partial/unknown/unavailable states preserved. Full semantic Evidence authentication remains future hardening.
- Source-module counts exclude export-projection graph roles and are calculated before summary truncation. Missing semantic evidence stays unknown.
- Terminal investigation manifest, staged atomic file publication, per-file hashes and replayable qualification script `scripts/verify_ree.py`.

## Source-grounded research and installation

Research reference: `morluto/rea` SHA `f75b1a416ba67b8421e7dbd248160afedb79581f`, package 6.4.0. Reviewed public CLI/MCP contracts, inert JS reconstruction, source evidence/coverage schemas, dispatcher and third-party notices; read Ghost Factory PR #7 design and current Rust integration points.

Installed exact `rea-agents@6.4.0` only in ignored `.agent-work/rea-runtime`, scripts disabled, optional dependencies omitted, no global install. Receipt `.agent-work/ree/provisioning.json` retains release integrity and local lock/dispatcher hashes. The published package is not claimed byte-identical to the research source commit. Core MIT does not replace third-party/engine terms.

## Initial S0–S3 execution — historical formatted source

Author-created fixture `examples/ree/search-app` contains two JS files plus a package manifest; no original product code or credentials. `live-003.qualification.json` records live-provider=true and independently checked terminal state, output hashes, module/import observations, unknown counts and unchanged fixture/source/binary during qualification.

- Runtime: explicit PATH-selected Node 26 at `C:/Users/pc/bin/node.exe`.
- Result: passed.
- End-to-end wall time: **74.000 seconds**, including readiness probes; not a general performance benchmark or claimed speedup.
- Source modules: **2** (`main.js`, `search.js`).
- Application graph: **11 nodes**, **13 relationships**.
- The `main.js` import of `./search.js` resolves to `search.js` in static evidence.
- **11 unknown/unavailable semantic evidence contexts** preserved. No backend implementation or runtime-equivalence claim.
- Canonical evidence: **161,717 bytes**; compact report: **1,320 bytes**. The canonical record is retained in full, not replaced by the summary.
- Provider-scoped static coverage: complete, untruncated. This does not establish complete runtime behavior.
- Binary SHA-256: `60175660ef8bd2211e67ce159916a31a2f38e38113c33d4dcc4ee9515f5f549d`.
- Evidence ID: `ev_8acf361c767f366448ad188818d122ada34f411d2fc9e72085170cd7cfb80300`.
- Canonical output SHA-256: `5e02e4ec5de8d05da0dae304a02bf6dbe1ab7a758bfc0cf6a71d3bfabe3db2f4`.
- Final qualification stores 12 source/config file digests; an independent current-source comparison found no mismatches.

Retained receipts: `.agent-work/ree/live-003/manifest.json`, `analysis.stdout`, `analysis.stderr`, `report.json`, and `.agent-work/ree/live-003.qualification.json`. Source build log: `build-final.log`; invocation result: `live-final.log`. These are local ignored artifacts, not published evidence.

## Tests and independent review

- **19 REE tests passed**, zero failed/ignored: 2 CLI, 8 evidence contract and 9 provider/scope tests.
- **15 existing shared process regression tests passed**, zero failed/ignored, including deadline/drop/overflow/owned descendant fixtures.
- `cargo clippy -p ghost-ree --all-targets --locked --offline -- -D warnings`: passed.
- Final `cargo fmt -p ghost-ree -- --check`: passed. No whole-workspace formatting/Clippy claim.
- TDD logs retain missing-API RED runs and actual behavioral RED reproductions for the review defects. Source-only independent review initially requested changes for malformed coverage and empty-directory mutation. Both were reproduced, fixed and passed their regression tests.
- Focused independent rereview concluded **no remaining scoped blocking defect**. It checked the installed pinned coverage schema, directory inventory and module counting; it did not claim full sandbox/semantic authentication or pending runtime/workspace gates.
- GitNexus `detect_changes` after adding only explicit owned new files with intent-to-add reported 20 files/97 symbols/4 execution flows, medium aggregate risk; affected flows belong to the new REE CLI. Shared process runner was not modified. Initial shared-runner upstream impact was CRITICAL, hence reuse rather than edits.

Logs: `.agent-work/ree/green-reviewed.log`, `clippy.log`, `format-final.log`, `red-evidence.log`, `red-provider.log`, `red-review-evidence.log`, `red-review-mutation.log`. Some early test commands timed out/interrupted; they are not passing evidence. The two parallel research workers timed out; source research was completed directly by the controller, not represented as successful worker research.

## Retained failures and performance findings

`live-001` failed the version-probe deadline using a separately installed Node 24.15.0 at `C:/Program Files/nodejs/node.exe`. A matching minimal-environment probe without the process guard took 82.38 seconds, so this was not proof of a guard failure. The explicitly selected Node 26 probe completed in 19.41 seconds; runs were not a controlled matched-input performance benchmark. No silent runtime fallback was added.

Repeated whole-Node executable hashing in unoptimized Rust imposed avoidable CPU/memory cost and was removed from the per-operation path. Per-operation runtime path/version/size remains; full binary identity is retained in qualification. No unmeasured speedup claim.

## Remaining acceptance gates and next work

The initial full-workspace pipeline was stopped before S4-A edits; its partial compile output was never accepted as a pass. The combined current-source regression has now passed **319 tests, zero failed/ignored** (`s4-close-workspace.log`). Strict Clippy for both `ghost-ree` and `ghost-cli`, all targets, passed after the Windows-only test-cleanup correction (`s4-close-clippy.log`). The changed nine-test Factory suite passed separately. The Python regression suite passed **96 tests**, including qualification guard regressions (`s4-close-python.log`). Scoped formatting passed.

## S4-A — Factory CLI records and restart read-back

Implemented `ghost ree inspect` and `ghost ree verify` using the same provider library and existing `RunLog` rather than another scheduler/database. Factory assigns UUID and output placement under `.ghost/runs/<UUID>.ree/`, records typed start/terminal investigation events, and binds retained artifacts by name/size/SHA-256. CLI status/show separate static inspection from builder verdicts. Read-back returns a bounded, hash-checked report only for complete inspection; failed/cancelled/publication-failed receipts remain non-successful analysis.

Tested ordinary provider failure, authorization/placement rejection before writes, Windows `.GHOST` casing with present and absent runs, controller cancellation, abruptly dropped controller, altered reports/canonical evidence, and final manifest replacement failure. Independent integration review found the casing and publication defects; both were reproduced, fixed by a separate actor, passed their regressions, and cleared on rereview (`s4-review-final.json`). Cleanup is still guarded, not independently verified for every descendant. Interrupted operations are not resumed or promoted.

The first real Factory run (`s4-live-001`) failed the 60000 ms REA version-probe deadline. Failed receipt `f70a2f7d-e2f4-4f96-bd7b-875b83f4ed2c` was read back successfully as failed, without report/equivalence claims. A matching environment/runtime/package version probe outside the process guard returned 6.4.0 after **92.016 seconds** (`s4-version-diagnostic.json`); this does not establish a guard defect or precise cause of slow startup.

A subsequent actual Factory investigation and restart read-back passed (`s4-live-002/qualification.json`): **254.484 seconds**, 2 modules, 11 nodes, 13 relationships, 11 unknown/unavailable contexts, 161717 canonical bytes and 1320 report bytes. It explicitly selected a 180000 ms per-stage deadline; the 60000 ms adapter default is unchanged and no fallback was added. This is an observed end-to-end time, not a representative benchmark or claimed speedup.

A separate final review found weaknesses in the qualification script (optimized Python disabling asserts, record-root overlap before creation, and no build-to-source provenance). All were reproduced and corrected. Optimized Python is rejected before writes; overlapping record/fixture roots and missing provenance fail before directory creation. `build_ree_factory.py` runs real locked/offline Cargo, captures its compiler-artifact/build-finished events, checks before/after whole-workspace Rust/Cargo input inventories and binary identity, and exclusively publishes a local build receipt. Qualification independently validates that receipt. This is a local controlled-build binding, not signed supply-chain attestation. Four focused Python guard tests and the full 96-test Python suite passed; independent verification-layer rereview cleared the changes (`s4-qualification-final-review.json`).

**Checkpoint A and S4-A accepted for the tested trusted-local static surface.** Final controlled Cargo build returned zero and bound **105 workspace source/configuration files** to CLI SHA-256 `252e4ab6cd0e8382211f8792fb4185eb9129379d560123266a36de200997ddd0` (`s4-current-build.json`; Cargo message/diagnostic logs retained). The hardened qualifier validated that receipt and completed a fresh actual REA investigation plus restarted read-back in **246.844 seconds**, with the explicit 180000 ms per-stage budget and no runtime/provider substitution. Final investigation: `b00b4ecb-e4e4-4d29-93ae-ff832aa223fd`, under `s4-live-003/.ghost/runs/`. Its data remains 2 source modules (`main.js`, `search.js`), 11 nodes, 13 relationships including the resolved import, 11 unknown/unavailable contexts, 161717 full-evidence bytes and 1320 report bytes; runtime_verified=false. Source/binary/build-receipt binding, all referenced artifact hashes, unchanged authored fixture and a separate final CLI read-back were independently reconciled by the controller. Final receipt: `.agent-work/ree/s4-final-gates.json`; qualifier receipt: `.agent-work/ree/s4-live-003/qualification.json`; final read-back: `.agent-work/ree/s4-final-readback.json`.

Final GitNexus index/scope check reports **34 changed files, 219 symbols, 16 affected flows, CRITICAL aggregate risk** across the accumulated branch diff. This is a local slice acceptance, not merge/release approval; main CLI routing is affected. Shared process, scheduler, API and build-runner source implementations are not edited. Full current-source Rust/Python tests and independent source/verification-layer reviews passed; `git diff --check` passed. Nothing committed or pushed. Other worktrees remain outside the task's writes. Large provider streaming, server dispatch, reconstruction, hostile-code isolation and independently verified cleanup remain open gates.

Then progress through the saved plan: operational Factory event/artifact/API integration; streaming large evidence; focused feature traces; approved reconstruction obligations and independent differential scenarios; individually qualified browser/native/mobile/managed profiles; finally measured per-operation internalization/evolution with protected evaluators, champion lineage and rollback.

Trusted-local is not a hostile-code sandbox. Filesystem/network/total RSS/CPU isolation, independently verified descendant cleanup, persistent session recovery, privacy redaction for external model use, complete upstream semantic authentication, production readiness and full reconstruction are not delivered by this slice.
