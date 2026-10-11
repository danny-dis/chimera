# Ghost Factory Marathon Build Implementation Plan

> **For Hermes:** Use subagent-driven-development skill to implement this plan task-by-task.

**Goal:** Turn Ghost Factory's existing scaffold and unfinished vertical-slice work into an evidence-backed, restartable software-production system, then expand it through controlled parallel build waves.

**Architecture:** One Rust authority owns contracts, run state, execution, verification, evidence, and safety. Replaceable coding workers and optional Python capabilities operate behind explicit protocols; TypeScript consumes the Rust control API. Deliver working vertical slices before expanding the horizontal architecture.

**Tech Stack:** Existing six-crate Rust/Tokio/Axum workspace; Git worktrees; versioned JSON/NDJSON protocols; existing coding-agent CLIs; SQLite considered behind the persistence port for concurrent durable execution; Python specialist processes and TypeScript clients/UI later.

**Scope of this document:** Research and execution design only. No implementation, commits, pushes, or changes to existing source files were performed for this planning pass. The referenced subagent-driven-development skill was not present in the advertised skill list; execution can use Hermes `delegate_task` with separate specification-compliance and code-quality reviews, rather than inventing an unavailable command.

**Repository:** `C:/Users/pc/Documents/projects/ghost-factory` / `danny-dis/ghost-factory`.

**Snapshot:** local `main`, `9ffdf147ef24b8fcadd0fc441bbcdd8d0a33527d`, inspected 2026-10-11. Uncommitted work is part of the starting material, not permission to discard it.

---

## 1. What Ghost Factory actually is

Ghost Factory is the production system around coding agents, not a new model and not just another coding chatbot. It should accept intent, establish a protected specification, coordinate bounded work, independently check the resulting software, retain evidence, and control delivery and maintenance.

The desired lifecycle is:

```text
Intent / issue / brownfield repository
  -> discovery and an explicit ambiguity decision
  -> protected BuildContract + acceptance criteria
  -> executable workflow and resource/safety policy
  -> isolated, replaceable implementation workers
  -> independent mechanical and semantic verification
  -> evidence-backed accept / repair / escalate
  -> approved publication / deployment / rollback
  -> observations that create maintenance work
```

The repository's canonical boundary is `docs/LANGUAGE-ARCHITECTURE.md`: **Rust owns truth; Python extends intelligence; TypeScript exposes control.** `docs/UPSTREAMS.md` makes Dark Factory an ATHENA-specific profile of Ghost Factory, not a second engine. `docs/GHOST-RESEARCH.md` separates experimental discovery from production execution. Older Python addon language must not supersede these newer decisions.

The differentiator worth building is not the number of agents or integrations. It is the protected contract, independent acceptance, restartable execution, and accumulated evidence that make replacing a worker safe.

### Two different graphs, and two different kinds of truth

`docs/ARCHITECTURE.md:125-136` distinguishes the **Workflow Graph** (how the factory changes software) from the **Software World Model** (features, symbols, services, APIs, databases and deployments being changed). Workflow nodes reference product entities; they are not one giant graph. The factory also separates protected **intent truth** from observed **execution truth** (`docs/ARCHITECTURE.md:420-424`). Worker prose alone establishes neither.

### Documentation conflicts to resolve, not silently inherit

- `SPECIFICATION.md` v2 is dated August and says “Implementation-Ready”; that label does not certify working code. September architecture/language decisions and current execution evidence take precedence where they conflict.
- The August specification narrows the original universal-builder claim; September `docs/ARCHITECTURE.md` broadens the intended mission to creation, forking, transformation, migration, repair, deployment and maintenance. Keep the broader mission as a capability roadmap, not an MVP readiness claim.
- “Everything is reversible” and “a failed build touches nothing” in the older specification are not true guarantees for credentials, external services or arbitrary commands. Git worktrees cannot roll back exfiltration or every remote effect.
- The old specification contains autonomy levels/approval gates; use versioned, risk-specific autonomy profiles rather than enabling full autonomy because a document names it.

### Capability coverage beyond the first slice

- **Create / contribute / repair:** M1 demonstrates the small repository-change loop; M4 adds mature brownfield context and independent review.
- **Fork / refactor / modernize / migrate / translate:** M4 extends the same protected contract and equivalence/regression checks; preserve observable features rather than optimizing only for a green build.
- **Reverse engineering:** optional authorized specialist capability, not a universal binary-to-source promise or a bootstrap requirement.
- **Deploy / observe / maintain:** M6 adds verified release, rollback and observation-driven repair, then M7 demonstrates bounded unattended profiles.
- **Factory bootstrapping and self-improvement:** introduce only after protected evaluation and research-to-production promotion exist; the optimizer cannot alter its evaluator to score better.
- **ATHENA/ARGUS or other major systems:** eventual consumers/profiles, not acceptance testbeds for the first fragile slice.

### Product boundaries

- Ghost Factory owns software-production lifecycle, task contracts, verification, lineage, budgets and acceptance.
- DMR-X is the intended routing/inference/capability-selection substrate. Ghost Factory requests constraints; it should not reproduce provider routing inside its kernel.
- Coding CLIs, OpenHands and other harnesses are workers. Their successful exit is execution evidence, not proof that the specification was met.
- Ghost Research can propose methods and capabilities. A research result enters production only through a versioned capability and conformance gate.
- ATHENA/Dark Factory applies an integration/governance profile to the same factory.

## 2. Starting state: verified, partial, and unknown

### 2.1 Preserve the existing work

Read-only Git inspection found:

- 24 modified tracked files: 612 added lines and 99 removed lines in the tracked diff.
- Three existing untracked implementation/configuration files: `.github/workflows/ci.yml`, `crates/ghost-cli/src/client.rs`, `crates/ghost-runtime/src/store.rs`.
- Four additional worktrees, alongside the main checkout:
  - `C:/Users/pc/Documents/projects/ghost-wt-cli`, branch `slice/cli`, HEAD `5c413026064d6917c93a0eee25aef66ec30893a7`.
  - `C:/Users/pc/Documents/projects/ghost-wt-engine`, branch `slice/engine`, HEAD `6668462e90cc9331f808617d0ec925b720a13453`.
  - `C:/Users/pc/Documents/projects/ghost-wt-runtime`, branch `slice/runtime`, HEAD `92367c5b411ad11cdf7c9c5befe0d7ad44c79daf`.
  - `C:/Users/pc/Documents/projects/ghost-wt-spec-intake`, branch `feat/spec-intake-base`, HEAD `16e0bed2e49da2b84e061d9ccb79291f2c5aff6e`.

These branches may contain partially overlapping work. Their existence is verified; their safe integration is not. Before writing code, inventory every worktree's dirty state, commits and intent. Do not reset, clean, pop a stash, remove a worktree, or indiscriminately merge all branches. Snapshot dirty/untracked work with verifiable recovery handles before any integration operation.

A fresh remote GitHub metadata/CI refresh stalled during this pass, including attempts with explicit timeouts. GitHub CLI `gh --version` succeeded separately. The latest remote branch/CI/PR state is therefore **not certified by this document**. The local commit and working-tree findings above are verified. Recheck the remote during execution preflight; do not treat earlier claims of no Actions runs as today's CI result.

### 2.2 Existing implementation worth retaining

- `ghost-core`: identifiers, jobs, events, specs, workflows, runtime requests/results, budgets, permissions, run logs and dependency-inversion ports.
- `ghost-engine/src/slice`: spec parsing/intake, a real orchestration candidate, Git worktree setup, diff capture, test execution, bounded repairs and PR/evidence code.
- `ghost-runtime`: workspace/process primitives and worker adapters/supervision; local WIP adds a file-backed `JobStore`.
- `ghost-api`: local WIP persists jobs and provides create/get/list/cancel handlers rather than inventing completed work.
- `ghost-cli`: spec checking, dry-run reporting, local run inspection, plus local WIP HTTP client wiring.
- `ghost-server`: assembly of ports and adapters.

This is more than a README-only project. It is not yet a proven factory loop.

### 2.3 Material gaps, with exact source anchors

**P0 — false completion at the actual CLI entry point.**
`crates/ghost-cli/src/commands/run.rs:116-168` creates a temporary directory, always uses `noop_worker`, appends simulated passing test events, and prints `Verdict: pass`. The runtime string is parsed but does not select a real worker there. `--test-cmd` is not executed by that path. Main calls this command directly (`crates/ghost-cli/src/main.rs:108-110`). Thus the presence of `ghost-engine/src/slice/runner.rs` does not mean the public entry point exercises it.

**P0 — the old Python API fabricates success.**
A read-only in-memory execution of the existing `python/main.py` called `GhostFactory().build` with `name=research-readonly-probe` and `language=python`. It returned `success=True`, an artifact `/tmp/ghost_factory_build_research-readonly-probe/main.python`, and completion logs, but neither the output directory nor artifact existed. The source explicitly calls this simulation (`python/main.py:68-83`). Preserve the file, but stop presenting it as a production builder; route it to Rust or fail explicitly until a real implementation exists.

**P0 — verification and publishing are not strict enough.**
`crates/ghost-engine/src/slice/runner.rs` logs worker exit codes but accepts based on test status; stages and commits without requiring successful command status; pushes opportunistically; and tolerates missing PR publication. `slice/diff.rs` ignores staging failures. `slice/evidence.rs` marks every acceptance criterion with the same overall test verdict rather than individual criterion evidence. A test suite passing is not proof that every criterion is met. Local-only execution, verified changes and successful publication need distinct states.

**P0 — isolation is not a security boundary yet.**
Worktrees separate edits but share Git infrastructure and run under the same host identity. The custom adapter adds requested environment values without clearing inherited values. Prompt permission fields do not enforce OS permissions. Worker environments, descendant-process cleanup, credential separation and protected governance must be mechanically enforced before untrusted unattended work.

**P1 — durable records are not durable coordination.**
The WIP `FileJobStore` uses per-job JSON and a fixed sibling temporary filename. It has no transactional event/state update, concurrency fencing or execution lease; atomic rename alone is not a power-loss guarantee. `RunLog`, file job state and the in-memory event bus represent different state surfaces. API cancellation updates a record but is not wired to a running supervisor. API job creation does not dispatch a job into the slice.

**P1 — graph types are not an executor/compiler.**
`ghost-core/src/workflow.rs:37-64` orders dependencies without reporting missing IDs, duplicate IDs or cycles. `ghost-engine/src/engine.rs` plans one task; its no-executor configuration correctly fails explicitly. Keep that honest behavior. The typed workflow compiler, resource-aware scheduler, graph replay and expansion described in the roadmap are still work to do.

**P1 — the language boundaries are not yet consistently enforced.**
The older Python mode orchestrators and TypeScript `packages/ghost-core` contain competing orchestration/domain concepts. Do not remove them blindly or port every one of them. Identify consumers, preserve compatibility, and progressively convert them to clients/capabilities of the Rust authority.

**P1 — local CI is not a quality gate yet.**
The untracked `.github/workflows/ci.yml` permits formatting and clippy failure through `continue-on-error: true`. The GNU target setup also needs a real hosted-runner proof; selecting a Rust target and choosing a Rust host toolchain are not the same operation. Add a Linux job for portable behavior and prove Windows linking instead of assuming a green workflow.

### 2.4 Actual read-only baseline receipts

- `git diff --check`: exit 0, with a Cargo.lock LF/CRLF warning.
- Direct installed Rust compiler: `rustc 1.98.1 (48a229cea 2026-09-01)`.
- Direct `cargo metadata --no-deps --offline --locked --format-version 1`: exit 0; six workspace crates confirmed.
- Direct `cargo fmt --all -- --check`: exit 1; 114 reported formatting diff sections. These are diff sections, not 114 files or test failures.
- Python artifact probe: real return value `success=True`, artifact existence `[False]`.
- No fresh Rust compilation, unit-test suite, live coding-worker run or remote CI success is claimed in this planning pass. Read-only metadata and formatting are not substitutes for them.

The host's `C:/Users/pc/.rustup/settings.toml` names `stable-x86_64-pc-windows-msvc` as its default, while the successful read-only baseline used the installed `stable-x86_64-pc-windows-gnu/bin` tools directly. Bare `cargo` therefore must not be assumed to reproduce that baseline. T1 must choose/pin a per-task or repository toolchain, discover the actual linker, and qualify the commands accordingly; do not change the user's global Rust default merely to make this project build. Example session setup, after confirming the directory exists:

```bash
RUST_BIN='C:/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin'
export PATH="$RUST_BIN:$PATH"
export CARGO_BUILD_JOBS=1
"$RUST_BIN/cargo.exe" metadata --no-deps --offline --locked --format-version 1
```

The later bare `cargo` examples mean the explicitly selected task toolchain, not an unspecified rustup default. CI must also record its selected host/target/linker.

## 3. Research: borrow mechanisms, not entire products

### 3.1 Symphony: deterministic dispatch and reconciliation

Symphony specifies issue-driven isolated runs, eligibility checks, bounded concurrency, retry/backoff, cancellation when source state changes, repository-owned workflow configuration, and operator visibility.[16] It explicitly does not prescribe one hardening posture and warns that repository/tracker content can lead to destructive actions or machine compromise.[16]

**Use:** deterministic admission, explicit run ownership, in-flight reconciliation, retries and traceable source-state decisions.
**Do not assume:** its specification supplies Ghost Factory's protected acceptance model, durable transactional store, holdout isolation or deployment policy. Adapt the mechanics behind our ports instead of importing its whole tracker/product boundary.

### 3.2 Attractor and AttractorBench: executable contracts and conformance

Attractor supplies natural-language specifications for a pipeline system, coding-agent loop and unified LLM client.[17] AttractorBench measures substantial implementation from those specifications rather than merely small bug fixes, and provides a reproducible generation/run/scoring methodology.[18]

**Use:** handler boundaries, graph validation, bounded loops, explicit gates, normalized execution events, deterministic fixtures and language-agnostic conformance interfaces.
**Do not build twice:** DMR-X remains the model-routing authority; a new unified LLM router is not a prerequisite for Ghost Factory.
**Benchmark:** conformance, seeded-defect rejection, recovery and policy enforcement—not agent transcript length or number of commits.

### 3.3 Ouroboros: preserve intent while adapting implementation

Ouroboros is a specification-first agent system and an appropriate source for contract clarification, evaluation, lineage and bounded evolution concepts.[19] Ghost Factory's existing `docs/OUROBOROS-LEARNINGS.md` already translates these into protected BuildContracts and staged evaluation rather than making the Python implementation the kernel.

**Use:** explicit uncertainty, immutable generation intent, evidence-based repair, stagnation detection, changed strategy when repeating a failure.
**Do not copy:** fixed scoring thresholds, a second orchestrator, provider-specific routing or a numerical convergence score masquerading as acceptance. The original acceptance criteria must not be weakened by the repair worker.

### 3.4 Cole Medin's factory: learn from an operating loop

The public experiment describes a working app whose issue triage, implementation, review and merge are coordinated by Archon workflows; humans file issues and promote releases.[25] Its separation of harness, worker and model is useful, but its operating claims are not evidence that every Ghost Factory target can safely run unattended.[25]

**Use:** separate builder and validator jobs, predeclared governance, explicit budgets and regression work re-entering the normal pipeline.
**Strengthen:** publish from a trusted process, hide holdouts with actual isolation, read back remote effects, and gate auto-merge by risk and demonstrated failure rejection.

### 3.5 Long-running harness studies: the marathon needs durable handoffs

Anthropic's long-running harness study identifies both half-finished context-window transitions and premature declarations of completion; it uses an initializer and incremental coding sessions with artifacts for the next session.[3] Its parallel compiler experiment used 16 agents, nearly 2,000 sessions and about $20,000 of API spend—an experiment in harness design, not a budget or throughput prediction for this host.[2]

OpenAI's harness-engineering account treats environment design, intent and feedback loops as the engineering work around agents.[5] Its Codex App Server exposes a bidirectional JSON-RPC interface for embedding a shared coding harness across clients.[6]

**Use here:** small leased tasks, fresh task context, durable progress/evidence, one merge authority, independently executable tests, and structured adapter events. Prefer a versioned app-server adapter when rich steering/approval/resume becomes necessary; keep a CLI worker first if it is enough for the slice.

### 3.6 Fabro/Petri/sandbox-driver: investigate reuse before writing a graph engine

New finding: Fabro's current workspace is MIT licensed and consumes the separate Petri workflow runtime, Pebble coding-agent components and sandbox-driver provider libraries.[7][8]
Petri exposes a Rust token-flow IR, a pure event-to-state/commands engine, replay, cancellation, runtime assembly and testkit boundaries.[13]
sandbox-driver exposes in-process and JSON-RPC provider interfaces, Host/Docker/Daytona providers and provider conformance tests; its Host provider explicitly offers directories with no isolation.[14]

**Recommendation:** retain Ghost Factory's own domain contracts but run a bounded reuse spike before implementing the full graph runtime or container-provider layer. Try an adapter over Petri and/or sandbox-driver, not a wholesale Fabro fork.

**Risks:** fast-moving upstream APIs; git-branch dependencies; extra build weight; different graph semantics; platform coverage. sandbox-driver's documented routine platforms are Linux/macOS, not proof of native Windows support.[14] MIT permits reuse subject to retaining notices, but each actually imported component and dependency still needs its own license/version audit.[8]

**Spike exit evidence:** pinned commit, exact packages, license notices, successful Linux and Windows compatibility result (or a documented unsupported Windows path), cancellation/replay demo, adapter diff size, incremental/cold build cost and a written adopt/reject decision. No production dependency is approved just because a README looks compatible.

### 3.7 OpenHands and Spec Kit: keep optional boundaries

The OpenHands SDK owns agents, tools, conversations, workspaces and its Agent Server; its README separates automation scheduling/dispatch into a different repository.[23] This makes it a worker-runtime candidate, not a reason to replace Ghost Factory's scheduler.[23] Spec Kit provides structured agent processes, templates and documented outcomes.[24]

**Use:** OpenHands behind `WorkerRuntime`, Spec Kit-compatible artifact ingestion/export. Do not require a Python agent-server stack or a specific specification toolkit to run the Rust CLI.

### 3.8 Durability choice

Temporal's workflow model is a useful reference for execution surviving worker/process failure through recorded history and replay.[20] Recommendation: do not introduce a Temporal service deployment for the first local slice. First specify idempotency, replay, leases, artifacts and external-effect reconciliation; implement the smallest dependable local persistence behind the existing ports. Reassess a service workflow engine only when measured deployment requirements justify it.

### 3.9 Upstream snapshot pins

Public GitHub API reads returned these main-branch commits on 2026-10-11. Pin any future experiment explicitly; do not track `main` blindly:

- Fabro: `5f82fb086e767576ccb2437fa2cd75d0a3957473`.
- Petri: `2548c104e1b0b5ac710abc59b25724d6b2c4d66d`.
- sandbox-driver: `90b0d825767105d4b42e59fdbd116c4d66b87d83`.
- Symphony: `be10a1b79df723d6d7612b5651c8522704dafb2e`.
- Attractor: `fb57a55ed97372a27ac90102f436947e29f48426`.
- AttractorBench: `cb5797e3d450e0603b486e3d8a6909f0b9560e3b`.
- Ouroboros: `188020bf1e406e0d276e8cfdd5f95f92e9fed7f5`.

These pins establish research snapshots, not verified production compatibility.

## 4. Architecture decisions for the build

1. **One authority:** Rust is the only owner of authoritative run state. Python/TypeScript must not independently schedule or mark work accepted.
2. **Vertical delivery:** use `docs/PHASE0-VERTICAL-SLICE.md` to order delivery. The 16-phase `docs/ROADMAP.md` is an architectural capability map, not a requirement to finish nine layers before a demo.
3. **Keep the six crates initially:** do not scaffold every future subsystem as another crate. Add a crate only when a real boundary and consumer warrant it.
4. **Truthful status vocabulary:** distinguish `simulated`, `execution_failed`, `verification_failed`, `verified_local`, `awaiting_approval`, `publication_failed`, `published`, `cancelled` and `escalated` as necessary. Final public schema belongs to the contract owner; never overload `Pass` to imply deployment/PR completion.
5. **Protected contract:** hash and version the original spec, acceptance mapping, policy and base commit. Workers cannot edit factory acceptance/governance to manufacture success.
6. **Independent verification:** builders may propose tests and evidence; acceptance is computed separately against protected requirements and evaluator-owned checks.
7. **Trusted-local is a limited operating mode:** worktree execution is for deliberately trusted code only, with explicit disclosure. Untrusted repos/workers and true holdouts require stronger isolation and credential separation.
8. **Publication is a trusted capability:** workers do not inherit GitHub/deployment credentials. A publisher accepts an immutable, verified commit reference and approved intent. Record intent before the remote action and reconcile by stable IDs afterward.
9. **Durability progresses before parallel autonomy:** preserve JSONL inspection compatibility, but converge state and events under a transaction/lease-capable store before concurrent scheduling. Evaluate SQLite behind `JobStore`/run-store ports; avoid multiple independent truth stores.
10. **No self-hosting leap:** bootstrap the build using verified existing agents. Ghost Factory becomes its own orchestrator only after its admission, recovery and verification gates pass.
11. **DMR-X is optional for the first slice:** route one existing worker directly first. Integrate DMR-X later with explicit capability, budget and fallback semantics, so gateway availability is not a bootstrap dependency.
12. **No premature full world model:** first detect manifests, package managers, test commands, changed paths and protected files. Incremental symbol/impact graphs come after reliable execution.

## 5. Parallel construction model

### 5.1 Six ownership lanes

**A — Contracts and lineage**
Owns `crates/ghost-core/src/{job,event,runlog,worker,ports,spec,workflow}.rs`, schema fixtures and migration rules. Sole writer of shared domain contracts. Runtime/API authors submit contract proposals rather than editing these files concurrently.

**B — Runtime and isolation**
Owns `crates/ghost-runtime/src/{workspace,process,store,event_bus}.rs` and `src/worker/`. Implements adapters, events, timeouts, process-tree cancellation, workspace policy and persistence adapters.

**C — Execution, verification and evidence**
Owns `crates/ghost-engine/src/engine.rs` and `src/slice/`. Implements actual worker orchestration, diff capture, verification, criterion mapping, repairs, publication decisions and later workflow runtime integration.

**D — Operator/API/CLI surfaces**
Owns `crates/ghost-api/`, `crates/ghost-cli/`, `crates/ghost-server/` and later TypeScript API/UI clients. Consumes domain and runtime contracts, never invents completion or orchestration state.

**E — Conformance, security and CI**
Owns independent integration tests, fixture repos, failure injection, benchmark records and `.github/workflows/`. It reviews A-D outputs and controls evaluator/holdout material. This lane must not merely repeat a builder's test selection.

**F — Repository/capability intelligence**
Owns future bounded repository-intake/context modules, Python capability protocols and upstream reuse spikes. Initially research/test-spike work only; no competing orchestrator or full UI build while the slice is broken.

### 5.2 Shared hotspots and integration rules

- The integrator alone owns root `Cargo.toml`, `Cargo.lock`, shared `lib.rs`/`mod.rs` registrations, package-manager lockfiles and broad documentation alignment.
- Contract changes land first with fixtures and version notes; dependent lanes rebase on a named accepted commit before implementing against them.
- Every coding task gets one clean worktree and one branch from an explicit integration SHA, with a writable-file allowlist. Existing worktrees are reused only after inventory and ownership are clear.
- A task receipt includes source SHA, task/contract version, changed files, RED/GREEN test commands and outputs, evidence artifact references, risk notes and a clean/dirty-state report.
- Merge serially. Re-run impacted tests after each integration. A worker's exit 0 is not a merge decision.
- Two-stage review: specification compliance first, then code quality/security. Failed review returns a bounded repair task.
- Agent-authored merge conflicts go to a neutral reconciler with both intents and diffs. Do not let one conflicting worker silently overwrite the other. Repeated conflict on the same file means redesign ownership, not endless conflict solving.
- Obtain repository-correct impact analysis before editing symbols where GitNexus requirements apply; warn on HIGH/CRITICAL risk. The DMR-X index is not a Ghost Factory index. If the mandatory index/tool is unavailable, resolve that prerequisite before symbol edits. Run change-scope analysis before commits where required.

### 5.3 Host-aware concurrency

Live host reads found an i5-2540M, four logical CPUs, approximately 7.87 GiB RAM, approximately 1.57 GiB available RAM at one sample, and approximately 25.96 GiB free C: space. These are a snapshot, not persistent capacity guarantees.

Initial operating cap:

- Up to four read-only/model-backed reasoning lanes when they do not launch local builds.
- Start with two simultaneous coding workers; expand only after measuring their process memory and editor/tool overhead.
- **One Cargo build/link/test-build at a time**, initially `CARGO_BUILD_JOBS=1`; avoid several worktrees compiling dependency trees simultaneously.
- One trusted integration/publisher lane, one independent reviewer. These roles can run sequentially rather than each requiring a permanent agent process.
- Use remote Linux/container test capacity for heavier conformance and true isolated workers only after its availability/permissions/cost are verified. Do not assume Docker/WSL works on this Windows host.
- Do not infer local inference capacity from agent benchmark papers. Prefer already available hosted/free/subscription workers according to current availability, with quotas and explicit fallbacks checked during preflight.

Parallelism accelerates independent tasks; it does not remove contract sequencing or the CPU/memory bottleneck.

## 6. Milestones and hard exit gates

No calendar deadline is asserted. Each milestone exits on evidence. After M1, use actual task/build/repair timings to estimate subsequent waves.

### M0 — Recoverable baseline

**Deliver:** all existing WIP and worktrees inventoried and recoverably preserved; an explicit integration base; working toolchain/linker; reliable CI/quality commands; architectural boundary tests.

**Gate:** no unexplained lost files or commits; compile/test baseline recorded by target/toolchain/SHA; known failures separated from regressions; formatting/clippy enforcement working on CI; existing local changes preserved. A clean branch alone is not success.

### M1 — Honest single-worker vertical slice

**Deliver:** CLI -> real spec intake -> actual repository worktree -> selected real worker -> factory-captured changes -> evaluator tests -> bounded repair -> evidence -> verified local result, with optional explicitly approved PR publication.

**Gate:** Rust, Python and TypeScript fixture repositories demonstrate the lifecycle; a no-op or false-success worker cannot earn acceptance; failed tests cause repair then escalation; a second runtime passes the same adapter conformance; PR success requires remote readback. Human approval remains the publishing/merge surface.

For M1, bind each fixture's criterion to evaluator-owned assertions declared before implementation. General semantic criteria without a proven evaluator remain `unverified`/`awaiting_approval`, not automatically accepted. This proves traceability without waiting for a full semantic specification engine.

**Outside M1:** graph scheduler, auto-merge, full dashboard, broad reviewer marketplace, self-learning, automated deployment. Trusted local fixtures are allowed; untrusted execution is not claimed safe.

### M2 — Durable and isolated execution

**Deliver:** authoritative transaction-capable run state/events, explicit attempt IDs, leases/fencing, durable artifact storage, reconciliation and cancellation; verified process-tree cleanup; secret allowlists/redaction; an isolated evaluator and untrusted-execution mode on a supported platform.

**Gate:** kill the factory/worker at each meaningful stage and reconstruct truthful state; truncated log handling is explicit; old workers cannot commit after losing ownership; no duplicated publication on replay; a fixture secret cannot be read/emitted by an unauthorized worker; holdout content is inaccessible to the builder.

### M3 — Bounded parallel graph execution

**Deliver:** validated typed workflow definition, handler registry, dependency/conditional/parallel execution, resource-aware admission, retry/backoff, checkpoint/replay, human/policy gates and a serial verified merge queue.

**Gate:** the dependency DAG rejects cycles; the full workflow IR rejects unbounded/ill-formed cycles while permitting explicitly bounded loops with termination semantics. Reject missing/duplicate nodes, missing verification and invalid budgets before spawning; independent tasks overlap within quota; dependent tasks wait; a duplicate dispatch and late result cannot double-accept; cancellation/restart/reconciliation preserve consistency. Complete the Petri reuse decision before owning a new graph engine.

### M4 — Brownfield intelligence and review/repair convergence

**Deliver:** manifest/test discovery, incremental repository/symbol context, criterion-to-code/test/evidence mapping, normalized findings, mechanical analyzers plus one independent semantic reviewer, protected holdouts, bounded repair and stagnation detection.

**Gate:** seed functional/security/performance/spec defects and measure their rejection; accept correct changes without counting comment volume as quality; reject test tampering; preserve acceptance criteria across repairs; escalate repeated unchanged failures. Benchmark brownfield bugfix/refactor/migration tasks without losing features.

### M5 — Routing and usable control surface

**Deliver:** DMR-X capability routing with pinned worker/provider configuration and quota/fallback semantics; process/RPC Python capabilities; generated or schema-verified TypeScript client; operator run/evidence/approval UI. Optional MCP/A2A adapters expose the same authority rather than creating new job truth.

**Gate:** swap two eligible workers without rewriting domain code; a gateway outage produces a truthful retry/block/fail state; UI can inspect state after restart, issue authorized cancellation and approve a specific immutable revision; unsupported capabilities are explicit. Profile Dark Factory/ATHENA integration separately.

### M6 — Controlled release and maintenance

**Deliver:** risk-aware publishing/deployment, artifact promotion, rollback recipes, production observation ingestion, dependency/security/performance regression work and scoped maintenance scheduling.

**Gate:** a test deployment is verified at its target; a deliberately broken deployment rolls back; approvals are bound to a commit/artifact/policy version; observation-created work is deduplicated/rate-limited; a denied or exhausted budget cannot publish.

### M7 — Demonstrated unattended operation

**Deliver:** versioned factory benchmark corpus, reproducible runs, audit/export, retention policy, incident runbooks and constrained autonomy profiles.

**Gate:** repeated extended runs through provider outage, process crash, stale lease, failing verification and resource exhaustion; recorded success, false-acceptance and escalation rates; no unaccounted external side effects; operator kill switch; only demonstrated low-risk profiles qualify for unattended merge. Do not announce universal Level-5 autonomy from a few successful demos.

## 7. First execution batch: concrete task cards

This batch is detailed because it is ready to execute; later milestones must be decomposed into equally small cards after their prerequisites and schemas land. Never generate months of speculative implementation code in advance.

### T0 — Preserve and reconcile starting material

**Owner:** integrator. **Dependencies:** none. **Likely files:** all existing dirty paths; no automatic source edits.

1. Read `git status --porcelain=v1 --untracked-files=all` and `git log` in all five worktrees.
2. Record per-branch intent and compare each branch to its merge base with `main`.
3. Make a recoverable snapshot of tracked AND untracked work with explicit file/commit handles; verify the snapshot before any moving operation.
4. Choose an integration branch/base without altering the user's dirty main checkout.
5. Reconcile overlapping work with both authors' intents, not blanket cherry-picks.

**Gate:** a receipt identifies every existing change and its recovery location. No `reset --hard`, `clean -fd`, worktree removal or deletion of old language layers.

### T1 — Establish the real baseline and enforce CI

**Owner:** E + integrator. **Dependencies:** T0.
**Modify:** `.github/workflows/ci.yml`, root manifest/lockfile only if justified, future checked-in platform config if needed.
**Test:** all six Rust crates; Windows/GNU and Linux CI.

1. Run/record existing tests before changing them; identify compiler/linker issues separately from test failures.
2. Add a regression/CI assertion that fmt/clippy failures fail the workflow.
3. Remove non-fatal quality checks, configure the correct Windows host/target/linker, and add Linux portability coverage.
4. Run `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked`; `cargo build --workspace --locked` serially.
5. Make an explicit changed-files commit only after scope/impact review, then observe real hosted CI if a push is authorized.

**Expected gate:** all required commands exit 0; any pre-existing failure has an explicit repair or blocked status. No invented passed-test count.

### T2 — Freeze the minimum run/attempt/evidence contract

**Owner:** A. **Dependencies:** T0; contract changes precede B/C/D consumers.
**Modify:** `crates/ghost-core/src/worker.rs`, `runlog.rs`, `job.rs`, `ports.rs` and schema fixtures.
**Create/test:** `crates/ghost-core/tests/run_contract.rs`.

1. Write failing serialization/transition tests for attempt identity, simulated versus verified outcomes, required terminal evidence and cancellation.
2. Run `cargo test -p ghost-core --test run_contract --locked` and record actual RED failure.
3. Add only the fields/transitions needed for the slice; include contract/spec/base-commit identity and per-criterion evidence references. Keep readers of older logs explicitly supported or explicitly version-rejected.
4. Re-run the target tests and `cargo test -p ghost-core --locked` for GREEN.
5. Review migration/compatibility, commit the contract, and hand consumers the exact SHA/schema fixtures.

Before landing, run `cargo check --workspace --all-targets --locked`. Keep the change source-compatible through additive/versioned interfaces, or stage required consumer compatibility edits in a coordinated integration commit before opening downstream worktrees. Passing only ghost-core tests does not authorize a workspace-breaking contract. The integrator owns cross-lane compatibility edits and shared registrations.

**Gate:** callers cannot equate process exit with requirement acceptance; simulated outcomes cannot be promoted/published. No speculative full-world-model schema.

Keep source compatibility where possible through additive validation/versioned types. Do not silently change `Workflow::execution_order` from a `Vec`-returning API to a new incompatible signature; inventory consumers and migrate explicitly when the validated workflow API lands.

### T3 — Remove false success from the public CLI

**Owner:** D, implementation bridge with C. **Dependencies:** T3a depends on T2; T3b depends on accepted T4/T5 contracts and the T5 default-publication-denial gate.
**Modify:** `crates/ghost-cli/src/commands/run.rs`, `src/bridge.rs`, possibly `src/main.rs`.
**Create/test:** `crates/ghost-cli/tests/run_truth.rs`.

1. Add an integration test proving a valid spec plus a deliberately failing test command cannot print/record a passing result through `noop`.
2. Run `cargo test -p ghost-cli --test run_truth --locked` and observe RED against the existing simulated-pass path.
3. **T3a (early):** reject unsupported execution, make simulation opt-in/non-publishable, and reject absent verification commands unless policy explicitly defines another independent verification path. **T3b (after T4/T5):** route actual execution into the engine slice and selected supervised adapter. Implement the engine's actual `SliceWorker` trait; the existing CLI-local trait is distinct and must not be mistaken for a ready bridge. Retain cancellation/supervision ownership rather than directly awaiting an unsupervised spawn and discarding its handle.
4. Re-run for GREEN; test dry-run has zero worker/state side effects and invalid runtime names fail before spawning.
5. Commit only this CLI integration and its tests, after both review stages.

**Gate:** a valid spec plus a failing verification command cannot record or print acceptance; a selected runtime actually executes or is explicitly rejected; dry-run creates no worker/run state; simulation cannot publish.

A starting regression test, for the CURRENT package binary name, is below. It is proposed code, not a test already executed. Keep the fixture intake check so the test cannot accidentally pass just because its spec was rejected:

```rust
use std::{fs, process::Command};

#[test]
fn noop_cannot_claim_a_failing_verification_passed() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("README.md"), "# fixture\n").unwrap();
    for args in [
        vec!["init"],
        vec!["add", "README.md"],
        vec!["-c", "commit.gpgsign=false", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
             "commit", "-m", "fixture"],
    ] {
        let output = Command::new("git").args(args).current_dir(&repo).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
    let spec = dir.path().join("spec.md");
    fs::write(&spec,
        "# Spec: Add hello function\n## Goal\nAdd a hello function.\n\
         ## Acceptance Criteria\n- [ ] Function hello() returns \"Hello, World!\"\n"
    ).unwrap();
    let binary = env!("CARGO_BIN_EXE_ghost-cli");
    let check = Command::new(binary).arg("check").arg("--spec").arg(&spec).output().unwrap();
    assert!(check.status.success(), "fixture must pass intake: {}", String::from_utf8_lossy(&check.stderr));
    let run = Command::new(binary)
        .arg("run").arg("--spec").arg(&spec).arg("--repo").arg(&repo)
        .arg("--runtime").arg("noop").arg("--test-cmd").arg("exit 7")
        .output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
    assert!(!run.status.success(), "an unverified no-op must not succeed: {text}");
    assert!(!text.contains("Verdict: pass"), "{text}");
}
```

The manifest currently generates `ghost-cli`, although clap displays `ghost`; adding a canonical `ghost` binary later requires an explicit manifest change and updating test binary names, not guessing a command name.

### T4 — Verify one real worker adapter and supervision

**Owner:** B. **Dependencies:** T2.
**Modify:** `crates/ghost-runtime/src/worker/{adapter,custom,supervisor}.rs` and the selected existing coding-runtime adapter.
**Create/test:** `crates/ghost-runtime/tests/worker_conformance.rs`, isolated fixture executables/scripts.

1. Write failing fixture cases for nonzero exit, stdout closed while process stays alive, stderr flood, stall, hard timeout, cancellation with descendants, missing final event, malformed/oversized NDJSON and duplicate/late events.
2. Run `cargo test -p ghost-runtime --test worker_conformance --locked` for RED.
3. Implement environment allowlists, explicit attempt-scoped log paths, actual event delivery, bounded outputs and process-tree termination. Document per-platform limitations rather than silently claiming enforcement.
4. Re-run fixture conformance for GREEN; smoke-test exactly one available real coding CLI in a disposable trusted target, recording its version and selected model without exposing secrets.
5. Review policy enforcement and commit the narrow runtime work.

**Gate:** cancellation reaches running work; descendants stop; unknown capabilities are not silently declared supported. Streaming text is not automatically a useful-work heartbeat, and idle thresholds must account for legitimate long commands.

### T5 — Make engine verification and evidence strict

**Owner:** C. **Dependencies:** T2; deterministic worker doubles allow progress before T4's live demo.
**Modify:** `crates/ghost-engine/src/slice/{runner,diff,testrunner,evidence}.rs`.
**Create/test:** `crates/ghost-engine/tests/slice_truth.rs` and `evidence_contract.rs`.

1. Add failing tests for a lying worker; ignored stage/commit failure; test timeout; changed protected/test-harness files; failed criterion with green unrelated tests; local success versus missing PR; interrupted failure preserving inspectable artifacts.
2. Run `cargo test -p ghost-engine --test slice_truth --locked` and `cargo test -p ghost-engine --test evidence_contract --locked` for RED.
3. Default execution is local-only: remove automatic push/PR creation from the worker execution path. Publication requires a separate trusted publisher, explicit authorization bound to the verified immutable commit, and remote readback. Add tests proving default and denied runs invoke neither push nor gh, and failed/unverified/simulated outcomes cannot publish. This gate must pass before T3b runs against any repository with a remote. Then check Git statuses explicitly, capture base/target revisions and all relevant changes, verify each criterion or mark it unverified, retain full raw outputs/artifacts, and separate verified-local from published status.
4. Re-run GREEN and all engine tests. Test repair exhaustion with no weakened criteria; preserve failures for inspection before cleanup.
5. Complete both reviews and commit.

**Gate:** a PR body cannot paint every criterion green from a single global test result. Bounded output tails are display aids, not the only repair/evidence artifact.

### T6 — Wire operator state without fake dispatch

**Owner:** D after T3; B/A own persistence/worker contracts. **Dependencies:** T2, then T3/T4/T5 for live run control.
**Modify:** `crates/ghost-cli/src/{client,main}.rs`, command `status`/`show`, `crates/ghost-api/src/{state,router,handlers/jobs}.rs`, `crates/ghost-server/src/main.rs`.
**Create/test:** `crates/ghost-api/tests/run_control.rs`, `crates/ghost-cli/tests/operator_truth.rs`.

1. Add failing tests for accepted-but-not-dispatched jobs, cancellation of running work, API/CLI disagreements, unknown run IDs and unreachable servers.
2. Run the named integration tests for RED.
3. Present one authoritative state projection; label pending/unsupported execution honestly; carry authenticated/authorized cancellation to the supervisor when dispatch exists.
4. Re-run GREEN; verify restarting the server preserves inspectable state rather than merely rebuilding an in-memory list.
5. Commit scoped operator wiring after review.

**Gate:** HTTP 201 means a persisted created job, not completed work. Local `run` and API jobs are linked explicitly rather than pretending their existing stores are already unified.

### T7 — Independent fixture and adversarial suite

**Owner:** E. **Dependencies:** T0; fixture authors can work before production adapters are complete.
**Create/own exclusively:** `tests/fixtures/rust-target/`, `tests/fixtures/python-target/`, `tests/fixtures/typescript-target/`, `tests/fixtures/workers/`, `crates/ghost-engine/tests/factory_acceptance.rs`, `crates/ghost-runtime/tests/isolation_adversarial.rs`, `crates/ghost-cli/tests/factory_e2e.rs`. Reserve these paths before dispatch; E does not edit the task-specific T3-T6 tests owned by B/C/D, but reviews them independently.

1. Author a tiny passing target and a known failing target for each language; pin dependencies and expected behavior.
2. Add a worker that says done without changes, one that changes unrelated code, one that tampers with tests, and one that spawns a persistent descendant.
3. Author evaluator-owned acceptance checks independently of implementation prompts; keep secret/holdout material out of worker mounts and logs where isolation is being tested.

   Version/freeze evaluator criteria and checks before implementation workers receive the corresponding product tasks. Changes require evaluator approval and invalidate incompatible prior evidence. Trusted-local M1 does not claim inaccessible holdouts; actual confidentiality remains an M2 gate.
4. Run individual cases against the first integrated CLI; observe real failing conditions before fixing production code.
5. Record command/output artifacts, source SHA and dataset version; merge fixture/test additions separately from code repairs.

**Gate:** success and rejection paths both execute. Fake workers are deliberately labeled fixtures, never evidence of a live agent demo.

### T8 — Bound the reuse spike

**Owner:** F. **Dependencies:** T0; can run beside T2-T7 as read-only research first.
**Create later:** `spikes/petri-adapter/`, `spikes/sandbox-driver-adapter/` only in a dedicated approved spike worktree; an adopt/reject ADR under `docs/` during execution.

1. Pin the commits in section 3.9 and inventory directly needed packages/licenses.
2. Create the smallest worker-step adapter with no Ghost Factory domain migration.
3. Run start/cancel/replay and error cases; attempt native Windows only if supported by the actual packages; otherwise explicitly validate the Linux remote path.
4. Measure artifact/build footprint and compare against implementing our narrow local runtime.
5. Submit a bounded decision with evidence; do not merge the spike or add a root dependency without integrator approval.

**Gate:** either one proven reusable seam or a recorded rejection. The spike must not delay M1 or become a second factory.

### T9 — Quarantine legacy false-success boundaries without deleting features

**Owner:** F + A/D review. **Dependencies:** T2, consumer inventory from T0.
**Modify later:** `python/main.py`, `python/modes/build_engine.py`, `packages/ghost-core/src/index.ts`, and affected README examples only where consumers justify it.
**Create/test:** `python/tests/test_truth_boundary.py`, boundary tests for any retained TypeScript public API.

1. Add a regression test that reported build artifacts must exist, or the result is explicitly unsupported/simulated; observe RED on the Python probe behavior.
2. Inventory consumers and remote preservation before considering deletion. No deletion is part of this task.
3. Convert wrappers to Rust/process/API clients or fail clearly until supported; preserve advertised features as explicit capabilities/backlog, not fake results.
4. Run the Python test and the existing TypeScript build/typecheck discovered from its manifest; do not invent package scripts.
5. Document canonical boundaries and commit compatible changes only.

**Gate:** no public legacy entry point fabricates working software; compatibility risks are disclosed.

### T10 — Integrated demonstration and acceptance

**Owner:** integrator + E independent reviewer. **Dependencies:** T1-T7; T9 prevents competing public truth claims. T8 is not on the M1 critical path.

1. Integrate in dependency order: T2 contracts -> T4 runtime/T5 engine -> T3 CLI -> T6 operator -> T7 fixtures, with tests after every merge. T1 CI gates integration throughout.
2. Run workspace build/clippy/fmt/tests and the Rust/Python/TypeScript lifecycle fixtures serially.
3. Exercise failure -> repair -> escalation and cancel/crash paths, preserving evidence.
4. Run a real selected worker in a disposable authorized repository; a second runtime must exercise the same contract before claiming runtime independence.
5. If publication is separately authorized, create a test PR from the trusted publisher and read back exact repository, branch/SHA, PR body and CI checks. Do not auto-merge.
6. Independent reviewer checks requirements/evidence/security, not just worker summary.

**Gate:** demonstrate actual changed software and actual verification with recoverable artifacts. If any path is blocked, report exactly what ran and what did not.

## 8. Dependency and scheduling map

```text
T0: inventory / preservation / integration base
 |-- T1: baseline + enforced CI ------------------------------|
 |-- T2: contracts ----+-- T4: runtime -----------------------|
 |                    +-- T5: engine/evidence ---------------+--> T10: integrated M1 gate
 |                    +-- T3a: reject/simulate safely --------|
 |        T4 + T5 publication-denial gate --> T3b --> T6 -----|
 |-- T7: independent fixtures -------------------------------|
 |-- T9: legacy truth boundaries (after T2) ------------------|
 |-- T8: isolated reuse spike --> decision before M3/M2 provider work
```

First parallel wave after T0/T2: B=T4, C=T5, E=T7, with D limited to T3a/tests initially. D starts T3b only after the supervised runtime/engine contracts and default-publication-denial gate are accepted. Because local RAM is constrained, permit at most two code-editing toolchains at once; the other lane can write tests/review/read sources. T6 shares D's files with T3 and is sequential, not a simultaneous worker. Root manifest/lockfile edits stay in the integrator queue.

## 9. Persistent marathon operating loop

The campaign must survive a chat/context restart without relying on the agent remembering progress:

- Maintain task cards with ID, milestone, status, dependencies, file ownership, contract version, branch/worktree, lease owner, source SHA, acceptance checks and evidence handles.
- Maintain an integration ledger of accepted SHAs, rejected/blocked cards, known baseline failures, contract changes and pending review decisions.
- At each task start: refresh Git state; inspect the last verified receipt; verify prerequisites; load only task-specific context; select an eligible available worker.
- At each task finish: write the receipt, run tests, submit independent review, integrate or create a repair card, and release ownership.
- On timeout/provider failure: inspect the worktree for partial writes, preserve them, and hand the actual state to a replacement worker. Never infer no work happened from a timeout.
- On disagreement/conflict: use a neutral review/reconciler with both intents. On stagnation: classify the failure and change strategy or escalate; do not launch the same prompt indefinitely.
- On context/session restart: reconstruct from ledger, branch SHAs and evidence, not a prose claim of completion.
- Preserve checkpointed work and stop cleanly at budget/resource/safety limits. Long duration is not permission for unlimited spend or uncontrolled commands.

Future campaign files can be introduced during execution under `.hermes/campaign/` (task board, integration ledger and receipts), with raw logs under an artifact directory ignored by Git. This planning pass only creates this plan, not a stub campaign system.

## 10. Verification, security and performance programme

### Verification layers

1. Domain: serialization/versioning, legal transitions, immutable acceptance, duplicate IDs, cycles, missing dependencies, budget validation.
2. Runtime: real process behavior, malformed/flooded output, descendant cleanup, idle/hard timeouts, secret/environment policy, stale sessions and provider errors.
3. Factory: changed artifacts, evaluator tests, per-criterion evidence, test/governance tampering rejection, bounded repairs and truthful publication states.
4. Recovery: kill at each transition; replay truncated/complete histories; reconcile external effects; fence late results; preserve failed evidence.
5. Surfaces: CLI/API/client consistency, authorization, pagination/backpressure, unsupported capabilities, restart inspection and approvals bound to a revision.
6. End-to-end: repeat the versioned Rust/Python/TypeScript corpus, then add brownfield bugfix/refactor/migration/maintenance cases.

### Threat boundaries to prove

- Repository, issue text, worker output and fetched content are data, not trusted factory policy.
- Workers cannot read publisher/deployment credentials or the evaluator's protected material.
- Protect governance/spec/holdout paths against edits, renames, symlinks and changes through shared Git metadata.
- Publish only approved immutable commit/artifact identities. Any mutation invalidates prior acceptance.
- Bound subprocess output and command duration; terminate/reap descendants, not just the first PID.
- API remains local-only until authentication, authorization and safe binding are proven; loopback itself is not an authorization model.
- Retain original raw evidence under access control, redact sensitive presentation/log views, and avoid exporting secrets in PR bodies.
- Replay/retry needs idempotency and readback for commits, pushes, PRs and deployments; do not promise impossible exactly-once remote execution.

### Performance measures, not promises

Record CPU/RAM/disk, toolchain, dataset and source SHA alongside:

- Cold and incremental build/link time and target-directory growth.
- Worker startup, request/event latency, throughput and supervisor overhead.
- State append/transaction latency, replay latency and artifact size.
- Queue wait, verification time, repair count, accepted-change throughput and conflict/rework rate.
- Model/token/cost, provider rate-limit stalls and fallback frequency where data is available; unknown usage stays unknown, not zero.
- Correct acceptance, seeded-defect rejection, false acceptance and escalation rates across repeated runs.

Start with a fixed fixture corpus and repeated measurements; report distributions only when sample count supports them. Expected optimizations such as incremental context, bounded streaming buffers, batching durable writes, shared read-only build caches and reduced duplicate orchestration are **hypotheses** until measured. Never trade fsync/durability or holdout separation for an unmeasured speed claim.

## 11. Decisions still requiring evidence

### Research execution limitation

Four parallel research/audit subagents hit their 600-second execution limit while making slow tool calls and returned no completed findings. Their read-only transcripts were retained; the parent completed the source inspection, current upstream retrieval and baseline probes directly. Their timeout is not an independent-review approval. This experience reinforces bounded task scopes and direct takeover of partial work in the campaign model above.

### Independent plan review and corrections

A separate completed read-only review returned **CHANGES REQUIRED**: one P0 publication-denial prerequisite and three P1 issues (CLI integration dependency/trait mismatch, overlapping evaluator test ownership, and source-compatible contract landing). It independently confirmed the central source findings, current binary name and conservative WIP instructions. All four requested plan corrections are incorporated above, including disabling automatic push/PR before real CLI wiring. The parent verified the supporting bridge/toolchain sources and the revised ownership/dependencies. This is an initial review with documented corrections, not a claim of a second independent approval or a passing build.

- Which installed/authorized coding runtime and currently available model should be the first live worker? Discover and smoke-test; do not hardcode a model name from an old preference.
- Can the four existing worktree branches be cleanly integrated, and which local WIP belongs to their previous integration?
- What is today's remote GitHub default branch/CI/PR state? Refresh successfully before publishing or claiming CI status.
- Which persistent backend is sufficient for local transactional lineage without unnecessary async/build overhead? Decide behind ports with concurrency/crash tests.
- Is Petri or sandbox-driver reuse materially cheaper and compatible with our semantics/platforms? Bounded spike decides.
- Which Linux/container/remote runner is actually available, authorized and budgeted for untrusted work and hidden evaluations?
- What autonomy/risk profile is acceptable? Initial default is trusted local fixtures and human-approved publication; high-risk auto-deploy/merge is not enabled by implication.

None of these blocks writing deterministic tests, preserving WIP or repairing false completion. They do block unsupported claims of live runtime readiness, safe unattended operation, and production autonomy.

## 12. Recommended first execution instruction

Execute T0-T7 and T9 as a controlled first campaign, with T8 as a bounded parallel reuse investigation. Deliver **M1: a truthful, independently verified spec-to-change loop**. Do not begin broad dashboards, self-improvement, deployment automation or every roadmap phase at once. Expand only when the preceding milestone's receipts and independent review show it actually works.

## Sources

[2] https://www.anthropic.com/engineering/building-c-compiler — Parallel Claude compiler experiment
[3] https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents — Long-running harnesses
[5] https://openai.com/index/harness-engineering — OpenAI harness engineering
[6] https://openai.com/index/unlocking-the-codex-harness — Codex App Server
[7] https://raw.githubusercontent.com/fabro-sh/fabro/main/Cargo.toml
[8] https://raw.githubusercontent.com/fabro-sh/fabro/main/LICENSE.md
[13] https://github.com/lithoscomputer/petri
[14] https://github.com/lithoscomputer/sandbox-driver
[16] https://raw.githubusercontent.com/openai/symphony/main/SPEC.md — Symphony specification
[17] https://github.com/strongdm/attractor — Attractor specification
[18] https://raw.githubusercontent.com/strongdm/attractorbench/main/README.md — AttractorBench README
[19] https://raw.githubusercontent.com/Q00/ouroboros/main/README.md — Ouroboros README
[20] https://docs.temporal.io/workflow-execution — Temporal workflow execution
[23] https://github.com/OpenHands/software-agent-sdk — OpenHands SDK
[24] https://github.com/github/spec-kit — GitHub Spec Kit
[25] https://github.com/coleam00/dark-factory-experiment — Cole Medin Dark Factory experiment
