# REE task list

> Current checkpoint: [handover](../../docs/REE-HANDOVER.md). The new integration checkpoint saves implemented API/server/CLI wiring, cancellation evidence, bounded request-bound workflows and qualification guards. Full real-provider expansion qualification is still pending; the unchecked roadmap gates below are not satisfied by unit tests or source review alone. Older 319-test/live-provider receipts describe the earlier accepted inspection-only checkpoint.

## Implemented expansion checkpoint

- [x] Inspection-specific cancellation/failure results, without builder verdict confusion.
- [x] Strict server-owned admission, shared side-effect-free record placement and inspection/builder routing boundaries.
- [x] Bounded derived validation and admitted-request matching, including semantic coverage and exact JavaScript numeric round trips.
- [x] CLI workflow and approved handoff/protected comparison wiring, independently reviewed.
- [x] Qualification output/timeout/build-artifact guards; final code verification is recorded in the handover.
- [ ] Current-source real-provider CLI/large-evidence and authenticated API cancellation/restart qualification.
- [ ] Actual inspection -> approval -> builder -> protected correct/wrong candidate comparison qualification.

## Original roadmap / acceptance gates

Plan: `.hermes/plans/2026-10-14-rea-backed-reverse-engineering.md`. Independent scoped list; preserve the existing Factory plan/todo.

- [x] S0: Source research, compatibility baseline and saved phased plan.
- [x] S1: Tests-first explicit provider discovery and bounded static invocation.
- [x] S2: Exact evidence retention, honest compact report and failure receipts.
- [x] S3: Operator CLI, real pinned REA synthetic-fixture inspection and measurements.
- [x] Focused gates: 19 REE + 15 process tests, strict new-crate Clippy, scoped formatting and independent rereview.
- [x] Full-workspace regression: 319 passed, zero failed/ignored on current source; `.agent-work/ree/s4-close-workspace.log`.
- [x] Checkpoint A: Workspace regressions, independent review, documented results/limits.
- [ ] S4: Operational Factory integration, cancellation/recovery and large evidence streaming.
  - [x] S4-A implementation: local Factory CLI, RunLog/artifact binding, restart read-back, cancellation and failure tests.
  - [x] S4-A code gates: current-source 319 Rust + 96 Python tests, strict REE/CLI Clippy, scoped formatting and independent reviews.
  - [x] S4-A final acceptance: authentic source-bound Cargo receipt (105 source/config files) and hardened real-provider qualification passed; final read-back/hash/source checks reconciled in `.agent-work/ree/s4-final-gates.json`.
  - [ ] S4-B: Existing server/API scheduler admission, CAS cancellation and restart qualification for static operations.
  - [ ] S4-C: Large provider output streaming, quotas, bounded parsing/paging and real large-evidence tests.
- [ ] S5: Evidence-linked feature tracing with unknowns preserved.
- [ ] S6: Approved reconstruction obligations and independent differential verification.
- [ ] S7: Separately qualified browser/native/managed/mobile/firmware profiles.
- [ ] S8: Measured per-operation internalization and governed evolution with rollback.
