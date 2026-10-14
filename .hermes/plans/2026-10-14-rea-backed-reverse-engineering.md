# REA-backed Reverse Engineering Engine — implementation plan

## Authority, scope and starting state

User authorizes research, a saved plan, and execution on `feat/reverse-engineering-engine`. REE must reuse `morluto/rea` first and evolve into a Factory-owned internal component only as capability and Factory readiness are demonstrated. Do not rewrite REA wholesale. No publication, paid service, global agent configuration, target execution, or proprietary-tool installation is authorized here.

Working root: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`; base `983342baabb0a876dfee1f8ec3c9f6c816c9099a`. Original Factory checkout and other worktrees contain unrelated work and remain untouched. Existing `tasks/plan.md` and `tasks/todo.md` describe other work; preserve them. This scoped plan's tasks live in `tasks/ree/todo.md`.

Reference source: `C:/Users/pc/Documents/projects/rea-reference`, commit `f75b1a416ba67b8421e7dbd248160afedb79581f`, package `rea-agents` 6.4.0. Pin the installed release exactly, retain npm integrity/lock data, record runtime version. A release version is not proof its bytes equal a particular source commit; distinguish source research identity and installed artifact identity.

## Research findings and primary sources

All REA source links below are rooted at https://github.com/morluto/rea/blob/f75b1a416ba67b8421e7dbd248160afedb79581f/ .

- `README.md:164-180`, `package.json:44-47`: supported Node ranges `^22.19.0 || ^24.11.0 || >=26.0.0`. Local Node 26.0.0 is compatible. Native tools are separate dependencies; static JS inspection requires no decompiler.
- `docs/cli.md:1-38,122-168`: CLI and MCP share workflows; CLI invocations are separate processes. `providers`/`capabilities` are not a complete live MCP tool list. Session timeouts do not automatically prove provider cleanup.
- `docs/javascript-artifact-reconstruction.md:13-56,64-113`: dedicated `analyze-javascript-application ABSOLUTE_PATH --integrity-policy fail --json` accepts directories/ASAR without executing target code; stderr carries progress, stdout complete Evidence. Source selection can reduce analysis but leaves partial coverage. Summary-only MCP requires retention; CLI remains complete.
- `docs/mcp-contracts.md:9-82,96-168`: preserve normalized and raw results, analysis profile, scope, unknown/partial coverage and contradictions. Large result delivery is distinct from complete retained Evidence. Target strings/code are untrusted data, not instructions. Static equality does not establish runtime equivalence.
- `scripts/rea.mjs:9-16,39-65`: dispatcher selects CLI/MCP; source checkout lacks compiled runtime until dependencies/build. Do not run `setup` as part of analysis.
- `THIRD_PARTY_NOTICES.md:1-36,51-101`: REA-authored code MIT; dependencies/assets/engines retain their own terms. Windows addon includes runtime exception notices; Frida optional; native commercial-tool rights are not supplied. Prefer separate optional dependency, no redistribution in this slice.
- Ghost Factory PR #7 at `4b2da5b71dca25bab9b4f83a2326b7e5b9aec320`: design-only reference, not runtime implementation. This plan operationalizes REE-0/1 and a narrow REE-2/3 subset without declaring the wider roadmap done.
- `crates/ghost-process/src/lib.rs:83-165`: reuse `output_with_limits` with concurrent bounded stdout/stderr capture, deadline and owned process guard. Do not duplicate this process executor.
- `Cargo.toml`, `docs/ARCHITECTURE.md`: Rust owns deterministic contracts/execution. Architectural subsystem descriptions are not proof that complete scheduler/world-model/holdout services are operational.

## Architecture decisions

1. Add an optional Rust workspace component `ghost-ree`, library plus a thin operator CLI. Existing Factory CLI and run path are unchanged. Later expose the same library through `ghost ree`/API rather than creating another scheduler/store/router.
2. First transport: explicit Node executable plus explicit REA dispatcher path; argument arrays, no shell command strings, no floating npx, no implicit install/update/fallback. REA remains the analysis implementation.
3. First target: trusted, caller-authorized local directory containing static JavaScript. Defer ASAR, browser, native, .NET, device and firmware permissions until tested separately.
4. Validate runtime version and expected REA version, probe actual CLI help/capabilities, and retain readiness diagnostics. Pin configured release; do not derive whole-host readiness from README or tool catalog.
5. Restrict first public operation to static JS analysis with integrity policy `fail`. Canonicalize target beneath a configured allowed root, require explicit trusted-local acknowledgement, reject output paths inside the target and existing output directories. No target code execution or build commands.
6. Minimize child environment; do not inherit model credentials, NODE_OPTIONS/NODE_PATH or arbitrary REA config. Preserve only explicit OS/runtime prerequisites. Work/cache/home location and exact guarantees must be documented and tested.
7. Bound deadline, stdout, stderr and Node heap; output overflow or malformed JSON never yields success. In-memory bounded capture is a small-fixture v0 restriction: large upstream outputs fail closed until file-streaming retention lands. Deadline/output/heap controls are not CPU/RSS/filesystem/network isolation.
8. Retain exact provider stdout/stderr, validated compact report and run manifest in a unique output directory. Preserve failed readiness/provider diagnostics as failed receipts. Atomic file writes and a terminal manifest distinguish complete versus interrupted publication; hashes bind refs to bytes. No second evidence database.
9. Report upstream evidence identity, artifact digest, operation/provider/version, coverage, limitations and unknowns. Never reinterpret a module edge as observed runtime behavior. Preserve full canonical evidence out-of-line; model-facing summaries are bounded and not the canonical record.
10. Read-only here means selected workflow semantics, not a sandbox. Initially admitted targets must be trusted; actual hostile-parser execution remains blocked until separate strong isolation qualification.

## Dependency order and slices

### S0 — researched contract and compatibility baseline
Acceptance: saved source-grounded plan/task list; exact provider source/package identities; documented host/license/transport limitations and existing integration mapping.
Verification: source inspection plus actual Node/npm/provider prerequisite probe. Files: this plan, `tasks/ree/todo.md`, eventual `docs/REE.md`.

### S1 — executable provider discovery and bounded invocation
Depends S0. Add `ghost-ree` component without modifying shared process functions. RED tests: path/authorization rejection before spawn, invalid limits/version, missing runtime, readiness/provider failures, deadline and output overflow. GREEN: typed request/config, bounded runner reuse, explicit provider binding, minimal env.
Verification: `cargo test -p ghost-ree --offline -- --test-threads=1`; shared process regression suite. Files: workspace manifest/lock; new crate manifest/lib/tests.

### S2 — retained canonical evidence and compact report
Depends S1. Validate actual pinned CLI result shape, operation/required identity/profile fields and application result fields. Preserve partial/unavailable/unknown/limitations; reject missing required metadata, wrong operations and malformed/nonzero exit output. Retain exact raw bytes and hashes; receipt on failures; output collision rejected without overwriting.
Verification: focused contract/publication tests including a real pinned provider fixture, malformed fixtures, nonzero exit, missing coverage, secret environment suppression and output-overflow failure.

### S3 — operator CLI and real static investigation
Depends S2. One command takes trusted-local scope/target, configured Node/REA, expected version and evidence output. Successful report has useful counts/identities and no runtime-equivalence claim. Add synthetic authored JS fixture (no proprietary copying).
Verification: run actual REA-backed command; parse retained artifacts programmatically; assert expected module/import relationships, file identities, uncertainty preservation and unchanged target bytes. Record wall time/output sizes, not vendor benchmarks. `cargo test --workspace --locked --offline -- --test-threads=1`, strict new-crate Clippy, focused formatting. Full-workspace inherited gate failures remain separately attributed.

### Checkpoint A — first useful slice (execution target for this run)
S0–S3 implemented, tests and independent spec/quality review, real fixture investigation with retained source-bound receipts. Report exactly what works and what's unfinished; no full REE completion claim.

### S4 — Factory service integration and large evidence
Depends Checkpoint A and verified Factory interfaces. Move operation receipts behind canonical Factory artifacts/events; expose same library via existing CLI/API with required impact analysis. Add file-streaming quotas/paging and REA MCP session adapter only for demonstrated session needs. Acceptance: restart/cancel/cleanup failure injection and bounded real large-artifact tests; no duplicate store/scheduler. Split API, lifecycle and large-evidence work into separate PRs.

Verification: retain separate receipts for each sub-slice. The operational mapping shows no generic ArtifactStore/durable EventStore; the present usable canonical path is RunLog plus adjacent filesystem evidence. Do not claim future architecture services are implemented.

- **S4-A — local Factory records:** existing `ghost` CLI invokes the same library; Factory assigns UUID/output placement under `.ghost/runs`, adds typed investigation events, hash-bound artifacts and bounded report read-back. Separate inspection labels from builder verdicts. Verify ordinary failure, controller cancellation, abruptly dropped/incomplete operation, final-manifest publication failure, Windows record casing and tampered retained files; exercise actual pinned REA and restart read-back. No server dispatcher, additional database or resumed provider session. Implementation can proceed on this isolated branch while Checkpoint A broad regression is unresolved, but neither checkpoint nor S4-A acceptance is granted until the combined regression is reconciled.
- **S4-B — existing server/API admission:** separately add typed REE input/configuration to operational scheduler only after server authority, CAS cancellation and startup recovery are qualified for this distinct static workflow. Never route through a builder that executes target test/build commands. Keep current endpoints/contracts non-breaking and perform upstream impacts before edits.
- **S4-C — large evidence:** streaming provider capture plus quotas/paging, bounded parsing/projection and large real-provider evidence tests. Merely hashing retained files in chunks is not provider output streaming. Shared process supervision is high-risk; do not duplicate it or weaken failure/cleanup guarantees. Add MCP sessions only for demonstrated need.

### S5 — focused feature tracing
Depends S4. Reuse REA feature trace operations. Preserve observed/inferred/unavailable nodes and explicit missing backend behavior. Acceptance: one evidence-linked static feature trace, exact source/build identities, no fabricated cross-layer links. Tests: known paths, unresolved imports, selected-scope partial coverage and contradictory inputs.

### S6 — reconstruction obligations and independent differential testing
Depends S5 plus dependable Factory builder/verification. Produce a proposed behavior contract linking every obligation to evidence; operator approves unknowns/scope before building. Acceptance: one authorized feature reconstructed and independently compared on fixed scenarios; missing evidence yields inconclusive. Holdouts/evaluator/promotion permissions stay outside builder mutation scope.

### S7 — broader provider profiles
Depends separate host/license/safety qualification per family. Browser passive observation and controlled execution have separate permissions; native/managed/mobile/firmware each declare prerequisites and exact tested provider versions. No silent fallback. Acceptance: per-family golden/failure/cleanup tests, not catalog availability alone.

### S8 — measured internalization and evolution
Depends stable baseline, representative/held-out corpus and Factory maintenance readiness. Ghost owns contracts/planning/policy/evidence from the start. Replace individual REA-backed operations only after benchmarking candidate versus baseline and known oracle cases on correctness, coverage, uncertainty, failures, resource use and latency. Preserve champion, upstream attribution, lineage and rollback. REA may remain provider for specialist operations indefinitely. Candidate cannot edit evaluator/holdouts/governance or self-approve promotion. Performance improvements must be measured under matched inputs; agreement with REA is not sole correctness oracle.

## Review and verification discipline

- Before existing-symbol edits: GitNexus upstream impact and user-facing risk warning. Current shared `output_with_limits` impact: CRITICAL, direct caller `output`, 14 impacted symbols/10 affected flows/3 modules. It is not edited by this slice. New additive symbols have no pre-existing callers.
- One Cargo build queue, one job; process tests serial; no killing user services. Dedicated worktree build output avoids claiming another lane's binaries.
- TDD RED receipts before implementation, GREEN focused tests, actual pinned-provider inspection, workspace regression, independent review and fixes.
- Before any later commit: `gitnexus detect_changes` against exact working tree and `git diff --check`; preserve unrelated WIP. No commit/push until explicitly within task scope and verification is complete.
- Save real execution receipts below `.agent-work/ree/`; summarize durable results in `docs/REE-EXECUTION.md`. Do not store secrets or fabricate provider responses; explicitly label synthetic provider tests.

## Risks and unresolved gates

- Exact published package versus research-source equivalence: pin release integrity, do not assert byte equivalence.
- REA full JSON may be hundreds of MB: v0 rejects output beyond quota; future streaming/paging, not truncated success.
- Child environment and helper spawning can affect host behavior: minimal explicit env and trusted-local restriction; strong isolation deferred.
- Shared process guard requests cleanup; it does not independently prove no descendants remain. Cleanup receipt must not overclaim verified cleanup.
- Partial data must not become complete-for-scope or runtime equivalence.
- Complete upstream schema authentication/semantic digest validation remains a distinct hardening gate if v0 only validates selected required fields; document exact scope honestly.
- License review is source audit, not blanket legal approval to redistribute all optional engines.
- Broader Factory architecture is partly future work. Only attach to operational interfaces demonstrated by source/tests.
