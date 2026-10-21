# REE task list

> Current status: [handover](../../docs/REE-HANDOVER.md) and [2026-10-16 qualification](../../docs/REE-QUALIFICATION-2026-10-16.md). Selected trusted-local JavaScript CLI/large-evidence/API and authored reconstruction checks now have actual pinned-provider execution receipts. Checked gates below are scoped to those fixtures, not full REA parity or general automatic reconstruction. Older 319-test/live-provider receipts describe historical checkpoints.

## Implemented expansion checkpoint

- [x] Inspection-specific cancellation/failure results, without builder verdict confusion.
- [x] Strict server-owned admission, shared side-effect-free record placement and inspection/builder routing boundaries.
- [x] Bounded derived validation and admitted-request matching, including semantic coverage and exact JavaScript numeric round trips.
- [x] CLI workflow and approved handoff/protected comparison wiring, independently reviewed.
- [x] Qualification output/timeout/build-artifact guards; final code verification is recorded in the handover.
- [x] Current-source real-provider CLI/large-evidence and authenticated API cancellation/restart qualification, preserving partial coverage and raw HTTP bodies.
- [x] Actual inspection -> authored approval -> scripted builder -> protected correct/wrong candidate comparison qualification.
- [x] Review repairs: actual-reader unsafe-path sentinel/mutant, strict typed builder/log digest, returned workflow bindings and 13 boundary/rejection cases on both programs.
- [x] Final Python regression: 213 tests and 202 subtests; independent source-bound follow-ups and real canonical receipts.

## Next reconstruction/qualification slices (2026-10-16 continuation)

- [x] AI reconstruction qualification (authored inventory fixture): real REA identity/evidence -> explicitly approved contract -> actual free-model builder -> all 30 protected cases passed; wrong candidate rejected on 29. Final current-source live and independent review receipts are recorded in the [AI lane](../../docs/REE-AI-RECONSTRUCTION.md). This does not infer requirements or establish general reconstruction.
- [ ] Expand approved-contract reconstruction to separately authored features and unseen holdouts; qualify failures, repair attempts and model/version changes before any broader claim.
  - [x] Implement interval-union/query profile with 36 independently authored cases (24 labelled holdouts; one separately public example), exact known-profile admission and explicit one-attempt seeded-repair mode. Offline guards/reference checks passed; live acceptance is tracked separately in [the expansion record](../../docs/REE-AI-EXPANSION.md).
  - [x] Source-frozen real interval repair passed with Space Bunny and Muse Spark (36 cases each, seed rejected on 34); default inventory rerun passed 30/rejected wrong on 29. Each interval original/candidate pair passed 92 additional exact-output/argv checks. Full Python suite: 298 tests and 339 subtests passed; independent final review and exact evidence read-back passed. See `gates-002` and `final-audit.json` in the expansion record.
  - [ ] Broader corpus and recovery from an AI's own unsuccessful first candidate remain unqualified; seeded repair must not be relabelled autonomous retry recovery.
- [ ] Derive proposed behavioral requirements from stronger evidence, explicitly separating observations, inferences and unknowns; no automatic/self-approval.
  - [x] First finite runtime-observation slice: eight input-only public probes produced eight unapproved input-specific proposals. Real qualification passed 20 target executions, changing-output unknowns, exit-code-7 retention and tampered-capture rejection. Current-source gates: 444 Rust tests, 316 Python tests/377 subtests, strict REE Clippy and independent source-bound reviews; see [behavior discovery](../../docs/REE-BEHAVIOR-DISCOVERY.md).
  - [ ] Automatic probe selection and general-rule inference remain separate gates.
  - [x] Additive runtime handoff implementation: separately pinned operator selection/approval, independent disclosure controls, selected-example Factory spec and exact candidate checks through the existing Rust observer. No REA/static schema changes; see [runtime handoff](../../docs/REE-RUNTIME-HANDOFF.md).
  - [x] Current-source runtime handoff qualification passed: eight public examples, 48 target executions; scripted example-derived Factory worker matched all eight, extra-whitespace candidate rejected on all eight. Full Python suite: 350 tests and 393 subtests passed; source-bound follow-up review and final saved-evidence reconciliation passed. See `runtime-handoff-live-002/qualification.json` and `runtime-handoff-dev/final-gates.json` below ignored `.agent-work/ree`. This is not a fresh AI or unseen-holdout qualification; the earlier deadline-failed run stays failed.
  - [ ] Exercise the newly connected runtime-approved contract with an explicitly disclosure-authorized real AI worker; bind the actual prompt, trace and candidate bytes. Existing authored AI qualifications remain separate.
  - [ ] Optional follow-ups: real nonzero/stderr candidate fixtures, bounded handoff-output enumeration, portable fixture seed setup and runtime-lane API/UI orchestration. None is required to use the tested operator CLI slice.
- [ ] Qualify browser/native/managed/mobile/firmware individually; authorized real APK/tool/device runs remain separate from the pinned helper pack.
  - [x] First additive non-JavaScript static operator qualified: artifact/package inventory, managed identity/members and PE resources. Six real authored-fixture records passed, 464 Rust/371 Python tests passed, strict scoped lint/format and independent follow-up passed; see [platform expansion](../../docs/REE-PLATFORM-EXPANSION.md). Recognition/resource/member facts are not reconstruction, arbitrary third-party-app qualification or full system support.
- [ ] Hostile-program isolation, semantic evidence authentication and crash/power-loss guarantees need separate designs and failure-injection evidence.
- [x] Low-priority review follow-up implemented: persisted-receipt metadata equality is type-sensitive; bool/int/float substitutions reproduced before the fix and are now rejected. Added credential/config exclusion, parent-state preservation, pre-write overlap and runtime-directory failure/collision regressions. Current-source live/regression qualification is recorded separately in the expansion record.
- [x] Record per-stage wall times and sampled AI process-tree RSS on the accepted authored fixture; no exact peak-RSS or speedup claim.
- [ ] Representative matched-input performance baseline/optimization, safe upstream upgrades and per-operation internalization remain open.

## Original roadmap / acceptance gates

Plan: `.hermes/plans/2026-10-14-rea-backed-reverse-engineering.md`. Independent scoped list; preserve the existing Factory plan/todo.

- [x] S0: Source research, compatibility baseline and saved phased plan.
- [x] S1: Tests-first explicit provider discovery and bounded static invocation.
- [x] S2: Exact evidence retention, honest compact report and failure receipts.
- [x] S3: Operator CLI, real pinned REA synthetic-fixture inspection and measurements.
- [x] Focused gates: 19 REE + 15 process tests, strict new-crate Clippy, scoped formatting and independent rereview.
- [x] Historical full-workspace regression: 319 passed, zero failed/ignored at that checkpoint; `.agent-work/ree/s4-close-workspace.log`. Later unchanged-Rust checkpoint: 434 passed (handover).
- [x] Checkpoint A: Workspace regressions, independent review, documented results/limits.
- [x] S4 (selected trusted-local JS fixture): Operational Factory integration, cancellation/restart read-back and large evidence streaming; not resumed analysis or full provider coverage.
  - [x] S4-A implementation: local Factory CLI, RunLog/artifact binding, restart read-back, cancellation and failure tests.
  - [x] S4-A historical code gates: then-current 319 Rust + 96 Python tests, strict REE/CLI Clippy, scoped formatting and independent reviews.
  - [x] S4-A final acceptance: authentic source-bound Cargo receipt (105 source/config files) and hardened real-provider qualification passed; final read-back/hash/source checks reconciled in `.agent-work/ree/s4-final-gates.json`.
  - [x] S4-B: Existing server/API scheduler admission, observed active-analysis cancellation and completed/cancelled restart qualification, with exact HTTP-body retention.
  - [x] S4-C (scoped): Real 10,052,908-byte capture/read-back, bounded summary/selected page and faithful partial coverage; complete analysis and full pagination remain unqualified.
- [x] S5 (selected JS fixture): Evidence-linked feature/semantic tracing with unknowns preserved, including positive semantic traversal with partial coverage.
- [x] S6 (authored-fixture slice): Approved obligations, actual scripted builder, typed terminal verdict/log binding and independent correct/wrong differential verification plus boundary/rejection cases; not general AI reconstruction or authenticated human identity.
- [ ] S7: Separately qualified browser/native/managed/mobile/firmware profiles.
- [ ] S8: Measured per-operation internalization and governed evolution with rollback.
