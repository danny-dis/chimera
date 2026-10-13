# Local 0.0.1 acceptance — development milestone

## Outcome and scope

The core operator-trusted local MVP acceptance is met in `ghost-charlie-build-integration`, branch `charlie/build-integration`. A real hosted OpenCode/LongCat worker implements a specification in a retained candidate; Ghost captures the diff, runs verification and creates a local candidate commit. Separate held-out checks evaluate the actual implementation. This is a development milestone, not a published version, full remote-CI approval, offline-model deployment or production/unattended factory. Existing package version metadata was not changed.

## Observed verification

- Locked complete Rust workspace: 246 passed, zero failed/ignored, 21 completed suite result rows.
- Strict Clippy with `-D warnings`: passed.
- Workspace debug binary build: passed.
- Complete Python suite: 90 passed, including native executable forwarding and acceptance receipt regressions.
- Frozen pnpm 9.0.0 installation and TypeScript compiler build: passed without changing package manifests or locks.
- Built server/client lifecycle harness: all 28 enumerated checks passed (auth, admission, real execution, cancellation, authority and restart).
- Three fresh native LongCat coding runs: each produced only `slug.py`, passed the public verifier and all 22 separate held-out checks, and preserved the primary fixture. The first predates strengthened receipt fields; its candidate/verifier/evidence were separately inspected. Runs 2 and 3 satisfy the final complete receipt predicate; run 3 is bound to unchanged final harness/adapter/test and binary hashes.
- Negative missing-worker probe: factory exit 1, acceptance false, no passing candidate, terminal escalation and retained failure evidence; primary unchanged.
- Original checkout/lane preservation: 48 recorded file hashes unchanged. Source/dependency manifests and locks unchanged except intended implementation files; no commits, pushes, tags or deployment performed.
- Python compile checks and `git diff --check`: passed. Credential-pattern scan on integration changes found no matches; this is not an exhaustive security audit.

## Evidence

Integration-local receipts are retained under `.agent-work/`:

- `001-RUST-FINAL.log`, `001-CLIPPY-FINAL.log`, `001-BUILD-FINAL.log`, `001-PYTHON-FINAL.log`
- `001-PNPM-NORMAL-INSTALL.log`, `001-PNPM-NORMAL-BUILD.log`, `001-API-FINAL.log`
- `001-HARNESS-RED.log`, `001-HARNESS-GREEN.log`, `001-COMPLETENESS-RED.log`, `001-COMPLETENESS-GREEN.log`
- `001-FINAL-PROBE-HASHES.json`, `001-PRESERVATION-FORMAT.json`, `001-DIFF-SECURITY.json`
- `001-ACCEPTANCE-REVIEW.md`: initial review found incomplete receipt acceptance; four reproducing regressions failed before the fix and pass afterward. The revised gate validates every expected identity/value, exact suite completeness and integer counts. Trust wording and command-forwarding coverage were also corrected.
- `001-ACCEPTANCE-FINAL-REVIEW.md`: focused static PASS for those acceptance fixes and trust wording. It is not broad runtime approval; the controller separately verified the completed source-bound third run and full gates.
- `001-ACCEPTANCE-RECEIPT.json`: aggregated counts, source/binary provenance and explicit remaining boundaries.
- `N1-FINAL-REVIEW.md`: focused shutdown/persistence source approval; recorded implementation hashes were rechecked.

External runtime artifacts are in `C:/Users/pc/AppData/Local/Temp/ghost-001-api-final`, `ghost-001-model-native-{1,2,3}`, and `ghost-001-worker-negative`. Each has a report and retained fixture/candidate/run evidence. These are disposable test artifacts, not source code integrated from a model report.

## Run it

For build, API acceptance and real model acceptance commands, use [Local control-plane verification](LOCAL-CONTROL-PLANE-VERIFICATION.md). For an arbitrary trusted target repository, use [Trusted local runs](TRUSTED-LOCAL-RUN.md) with the OpenCode adapter's absolute path and explicit native executable/model arguments. Choose your own meaningful verification command. Ghost reads committed target HEAD, not uncommitted target changes; generated candidate commits are local-only.

## Remaining boundaries

- Full `cargo fmt --all -- --check` is still red on committed baseline formatting. Introduced scheduler/import-order formatting was fixed; all 42 non-baseline owned Rust files pass. Two touched CLI files have baseline formatting reproduced directly from committed HEAD and were not wholesale reformatted. No CI gate was weakened to hide this; a formatting-clean release still needs separately scoped baseline cleanup.
- Hosted worker availability is a runtime dependency. LongCat readiness and coding passed in these runs; Mimo readiness timed out. There is no claim that all providers/models work or that inference is offline.
- Worktrees and process supervision are not a hard filesystem, credential or network sandbox. Candidate code executes in the checker interpreter; receipts assume cooperative host-trusted code, not resistance to hostile imports or deliberate forgery. Final verifier-file equality is not an authenticated execution history.
- These debug binaries and small slug fixtures do not establish portability, arbitrary-project correctness, power-loss durability, distributed execution, reliable 24/7 operation, automatic maintenance/deployment, or broader factory-mode completion.
- Remote CI, production deployment, tags/releases and merging into the original checkout were not performed or authorized. Original work remains separate and preserved.
