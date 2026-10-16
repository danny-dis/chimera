# Ghost Factory — verified status and maximum-throughput delivery plan

## Factory workflow closeout — 2026-10-16

The user authorized committing completed Factory work and preparing a handoff.
See [`../docs/FACTORY-HANDOFF.md`](../docs/FACTORY-HANDOFF.md) for current
verification, exact remaining gates and resume commands, and
[`factory-workflow-execution.md`](factory-workflow-execution.md) for the bounded
implementation contract. The stale-snapshot fencing patch is verified; serial
workflow execution and both deterministic and live-Hermes task-tracker journeys
passed their scoped checks. This is not general arbitrary-app autonomy, an
offline-model demonstration or deployment. Research/REE remain out of scope.
No push is authorized. Older authorization and running-status statements below
are historical; the handoff and completed source-bound receipts take precedence.

## Active Factory-only recovery slice

User authorized research, planning and execution after handing Research/REE to
other agents. The bounded implementation plan is
[`factory-recovery-execution.md`](factory-recovery-execution.md): stale-snapshot
execution/finalization fences, shutdown ownership preservation and persistent-flag
cancellation at worker dispatch. It is a T8 prerequisite, not completed T8/T9 or
spec-to-app acceptance. No commit, push, deployment or other-worktree changes are
authorized by this continuation. Exact tests/results will be recorded there.

The T10d1 qualification mentioned as running below subsequently completed:
`t10d2-qualification.json` records 332 Rust tests, 92 Python tests, formatting,
strict workspace Clippy, build and process proof passing. Those are inherited
checkpoint results, not acceptance of this new continuation.

## Current local checkpoint — T10d1 explicit custom-worker conformance

The user authorized continuing from `664a34634419bcee8524724f3e310a88351753a1` with subagents, then committing the completed work locally. T10d1 implements `workers probe` with explicit execution consent, an approved absolute native executable/interpreter and arguments, a retained disposable workspace, bounded process output/deadline, challenge-file verification and strict custom-protocol evidence. See `docs/WORKER-PROBE.md`. Discovery is unchanged and still non-executing; conformance always leaves readiness `unqualified`.

Verified against the current source: 10 focused CLI integration tests passed with no failures/ignored tests; 14 immutable-CLI admission checks passed (12 invalid requests did not launch the marker worker, and both exact argument-budget boundaries passed); Windows handles acquired while fixture processes were alive proved worker/descendant exit after success, timeout, overflow and owner termination. Formatting, strict workspace/all-target Clippy, separate independent spec and quality source reviews passed. Current-source hashes were rechecked before staging. Raw evidence is retained in Clara cache `ghost-t7/t10d-*`.

Qualification is not overstated: the complete workspace/build/Python pipeline was still running when this commit checkpoint was prepared; `t10d2-qualification.json` is its authoritative evolving receipt. An earlier unchanged 92-test Python run had one timing failure under contention; that failure is retained, not counted as a passing suite. No final all-workspace acceptance or full T10d readiness is claimed here. Native Windows file-symlink creation was denied by OS privilege policy; the Windows junction/reparse-point rejection test passed, while the separate Unix symlink test was not executed here.

No executable/version/config binding, receipt expiry, new authenticated product adapter, live OpenCode/Hermes readiness, automatic selection/dispatch, OS/network sandbox or adversarial execution-history attestation is delivered by this card. T10b/T10d/T10e and the other unfinished milestones remain open. No installation, paid route, provider/profile change, push or deployment is part of this local checkpoint. Unrelated research and other worktrees remain preserved.

## Previous completed implementation — T10c common coding CLI inventory

The user authorized committing the verified OpenCode/Hermes feature, then finishing inventory for Claude Code, Codex, Pi, OpenClaw, Cursor, Grok Build and other common coding agents. The first checkpoint is committed locally at `1412c3cf9f2ee08423fc628ffd4df3cb53976313` (318 Rust tests, 92 Python tests, fmt, strict Clippy, source review and immutable CLI proof). Its published base remains `b47f1cb4ce6257c5602dc2ce99a817f404d7629a`.

The extension has 16 ordered catalog entries with specific executable aliases, common home/npm/PATH fallback roots and Windows native/command/batch/PowerShell/shell-wrapper classification. New products have null adapter hints, null versions, unprobed readiness and not-qualified adapter status: discovery does not create a usable adapter. Generic `agent` is shared by Cursor, Grok and other programs and is explicitly ambiguous, never proof Cursor is installed; the Cursor editor launcher is excluded. Full catalog/official sources: `docs/WORKER-DISCOVERY.md`.

GitNexus upstream impact before edits: inventory has one direct CLI caller across seven indexed flow paths, LOW risk; candidate/worker structures and help enum are also LOW. The original checkpoint's staged aggregate was HIGH because it touched shared CLI `main`; all seven intended files and full consuming gates were inspected before the authorized commit. The extension changes no scheduler, dispatch, provider config, dependencies, installation or remote state. T8–T12 and separate research work remain preserved.

Final extension qualification passed: 322 Rust tests, zero failed/ignored, all 17 Cargo integration targets executed; 17 discovery/catalog tests; 92 Python tests across 13 modules; formatting, strict workspace/all-target Clippy, final workspace binary build and independent Terra source review (no required findings). An isolated source-copy mutation of the ambiguity guard was rejected and restored, without editing canonical source. The immutable CLI proof found 12 catalog entries with specific-name candidates, one generic ambiguous entry, and three not found in searched locations. Receipt: Clara cache `ghost-t7/catalog-final-receipt.json`; binary SHA-256 `4ca11fda200ea67b52e37e96fec2f252752121cfb95540c070115149e2013b24`. The full run is Windows GNU only; Unix execution and hosted CI are not claimed.

The fresh local inventory accounts for all 16 entries: OpenCode, Hermes, Claude Code, Codex, Pi, OpenClaw, Grok Build, Gemini CLI, Aider, Qwen Code, Copilot and Cline have candidate filenames. Cursor has only ambiguous `agent.exe` in `.grok/bin`; this is not verified Cursor. Goose, Continue and Amp were not found in the searched locations. Filename presence is not product authenticity, a working provider, adapter readiness or permission to execute.

Receipts: Clara cache `ghost-t7/catalog-*`; task card `catalog-task-card.md`. One serialized Cargo pipeline and source hashes are retained. Inventory launched no discovered CLI. Source-only review used the previously established Hermes/Terra subscription route. No new authentication/readiness probe, installation, push, deployment or paid fallback was performed.

## Current T7/T4b checkpoint — fully verified locally

Implementation base: `983342baabb0a876dfee1f8ec3c9f6c816c9099a`. T7 criterion acceptance and preserved T4b quotas are integrated and qualified after the final cleanup. The user authorized committing and pushing the completed work; deployment, paid resources, deletion and new features remain outside this batch. Unrelated Worker B repository-context and research WIP stays excluded and preserved.

- Complete Rust workspace: 305 passed, zero failed/ignored, seven workspace members and all 15 integration-test files executed. Complete Python suite: 92 passed across 13 executed test files.
- Formatting and strict workspace/all-target Clippy passed. Fresh independent T7/T4b source review passed all five axes with no required findings; future SHA-256-format Git support remains optional.
- Six criterion-acceptance regressions and all 73 runtime tests passed, including nine output/log quota tests. The commit-hook regression proves inputs are rechecked after finalization.
- Final CLI snapshot SHA-256: `633d1a5e5e317fac90f49066aec2970ee11673b0e62faec88f58dc5c414d3f4f`. Both fresh end-to-end proofs ran on this immutable binary, not the earlier build.
- Three-requirement proof: one unmet requirement is rejected with exit 1 despite optimistic worker prose and a passing global command; bounded repair passes all three on attempt 2 under the unchanged contract and exact accepted Git-tree binding.
- Real Beyond batching-bug repair: eight criterion checks, five independent behavioral checks and five Node regression tests passed. The real coding worker was Hermes Agent, `gpt-5.6-terra` through the `openai-codex` subscription route. Original Beyond stayed unchanged; clean candidate commit `2eaeec9fea5052b1b9047793a62bf2dfd4d0dc31`, tree `b9d91e53317bae92ade88f19314a88c29a806515`. The retained patch passes `git apply --check` against the original.

Aggregate receipt: `C:/Users/pc/AppData/Local/hermes/profiles/clara/cache/ghost-t7/final-qualification-20261014-144245/final-receipt.json`. Operator contract and reproducible criterion harness: `docs/CRITERION-ACCEPTANCE.md`. This is trusted-local acceptance, not hostile-code isolation, hosted CI, a packaged release or unattended production. Earlier zero-test Python discovery is excluded; the qualified full suite uses `tests/python`.

## Next delivery overlay — discovery, spec-to-app, and PR operations

This extends the existing plan; it does not replace unfinished T8–T12 work or the separate Ghost Research draft at `.hermes/plans/2026-10-14_122214-ghost-research-autoresearch-build-plan.md`. The published implementation checkpoint is `b47f1cb4ce6257c5602dc2ce99a817f404d7629a`. This overlay is planning only: no new runtime, app builder, PR integration or load benchmark is delivered by writing it. No commit/push/deployment/spending/remote PR mutation is authorized by this planning request. Existing worker lanes and one serialized build queue remain the default; refresh live capacity before implementation.

### Decision: discovery complements adapters

Keep the existing worker protocol and Rust `WorkerRuntime` authority. Discovery locates known executables; version-aware adapters translate tasks, events, failure, cancellation and workspace behavior. Discovery is not authentication, provider readiness, enforced isolation or permission to execute arbitrary programs. Start with OpenCode and Hermes; reuse their existing custom-worker connections rather than introducing a competing orchestration layer. Retained live receipts prove earlier runs, not current readiness or full adapter conformance.

**T10c — inventory known coding CLIs (small card).** Depends on the stable runtime contract; can run independently of T8 on disjoint files. Likely scope: a Rust runtime discovery module, its focused tests and controller-owned CLI registration, at most five files.
- Acceptance: deterministic bounded search of PATH and explicit approved installation locations; record exact resolved path, source, filename kind and an unqualified adapter hint only for an existing connection. Versions and supported ranges require T10d probes. No whole-disk crawl, installs, arbitrary executable launch or secrets/config dump. Discovery does not execute a program just because its filename matches; probing requires an approved resolved path. Handle Windows executable/shim differences, paths with spaces, duplicates and multiple installations.
- Verification: offline fixture tests for missing/duplicate/shadowed paths, ambiguous aliases and Windows path/shim handling. Listing alone makes no model call and changes no configuration. The implemented interface is `workers list`; its inventory receipts do not establish version compatibility or readiness.

**T10d — explicit readiness and conformance (small card).** Depends T10c and T10b's adapter qualification; preserve T10b as unfinished until its full acceptance gate passes. Likely scope: readiness receipts, adapter probe harness and focused tests, at most five files.
- Acceptance: distinguish discovered / supported / unprobed / ready / blocked. Explicit opt-in probes use the approved exact CLI/provider/model/profile in a disposable trusted workspace, with deadline and output limits. Prove a real file/tool operation and expected artifact, not a greeting or exit 0. Bind receipts to executable identity, version, adapter and configuration identity without storing secrets; expire readiness and invalidate changed identities. Report auth, quota, streaming, permission and protocol failures honestly.
- Verification: fake-CLI conformance covers success, empty-success output, nonzero exit, malformed events, flood, hang, cancellation and workspace mismatch. Separately run OpenCode and Hermes through the same bounded real-tool fixture only on authorized free/subscription routes; no silent paid fallback or global permission change. Full conformance, focused consuming tests and final integrated gates precede acceptance.

**T10e — policy-bound worker selection (small card).** Depends T10d. Likely scope: selection policy/fixtures, runtime dispatch integration and CLI tests, at most five files; one authoritative selector.
- Acceptance: explicit project/user pin wins; otherwise select deterministically from approved, capability-compatible, currently ready workers within cost and concurrency limits. Log the selection and rejection reasons. Fail closed if none qualify; no blind fallback, simultaneous duplicate repairs or replay of unknown effects. Recheck identity/readiness before dispatch.
- Verification: deterministic selection fixtures, pinned-unavailable failure, stale-readiness invalidation, incompatible capability and disallowed-cost rejection. End-to-end switching must preserve the same immutable intent and factory verification gates.

Checkpoint D: find installed agents, qualify eligible ones, and run the same small task with either OpenCode or Hermes. This improves worker convenience; it does not itself implement app planning or GitHub operations.

### Spec → working app: prove a narrow vertical journey first

Current evidence is a checkable spec → configured worker → candidate worktree → real checks → bounded repair → exact-tree local candidate. Spec parsing and valid graph schemas are not automatic architecture/decomposition/execution of an entire application. The demonstrated Beyond repair is a brownfield task, not a greenfield spec-to-app proof. Operator-supplied criterion checks are useful but not automatic trustworthy test derivation. Do not revive the legacy unimplemented Python BUILD backend as a second factory.

**A1 — executable app contract.** Depends T6/T7; repository context consumes T10a when relevant. Split shared contract/schema and planning consumers into successive small cards, each at most five files.
- Acceptance: one deliberately narrow app profile with explicit stack/runtime/data requirements and non-goals; spec becomes an inspectable criterion-to-check map and dependency-validated tasks with file ownership. Ambiguities block/escalate instead of inventing requirements; intent/checker authority stays outside builder mutation. A trusted operator approves the initial app contract; automatic test derivation is a separately evaluated capability.
- Verification: missing/contradictory requirement and incomplete-check fixtures; a saved app contract compiles into valid tasks with all criteria mapped. Proposed interfaces and new test paths are fixed in implementation task cards before coding.

**A2 — integrated multi-slice execution.** Depends A1, T8/T9 and applicable T10a/runtime readiness. Split dispatch, integration and recovery changes into separately owned small cards.
- Acceptance: Ghost schedules dependency-ready slices, collects candidates, integrates them serially and verifies the resulting whole-app snapshot. Stale results cannot finalize; crashes resume only at proven safe checkpoints. No operator manually stitches together the accepted product or acts as an invisible second scheduler.
- Verification: fixture app with dependent slices, integration-conflict/failed-build injection, worker replacement and interruption/restart at defined checkpoints. Run full consuming build/tests after the last integration change; pin source and artifacts.

**A3 — working-app acceptance.** Depends A2 and T7; hostile/untrusted workloads also require T11. Split evaluator/service/browser support into small cards.
- Acceptance: independently build and boot the actual app, exercise its main user journey and persistent data against real disposable infrastructure, verify negative cases and migrations, and retain source-bound logs/traces. A non-running app or passing unit tests with a broken cross-layer seam cannot be accepted. App processes are supervised and owned cleanup is proven.
- Verification: first benchmark is a small persistence-backed task-tracking web app, not ARGUS/ATHENA: create/list/update records through the real UI/API and verify persistence after app restart. Seed a known behavioral defect and prove rejection followed by bounded repair. Run a second clean build/start from the accepted artifact, not only the worker's environment.

**A4 — repeatability and delivery.** Depends A3 and applicable T11/T12; packaging, hosted deployment and maintenance remain separate small cards.
- Acceptance: repeated bounded app builds with retained failed attempts, measured acceptance/rework/cost/latency, clean-environment install/start instructions and an exact artifact. Deploy only to a separately approved target with rollback and post-delivery checks. Local working software is a milestone even before hosted deployment; neither is evidence of arbitrary-app autonomy.
- Verification: reproduce the same scoped spec from clean input, inject provider/service failures, and retain exact source/artifact receipts. Report measured outcomes before expanding app profiles or removing routine human gates.

Checkpoint A: one scoped spec produces a reproducibly runnable app with its full main journey checked and all orchestration owned by Ghost. A general unattended SaaS/large-app factory still needs broader app coverage, safe isolation, operational delivery and maintenance evidence. CLI discovery is not the critical path; app-contract compilation, multi-slice integration, recovery and whole-product acceptance are.

### Hundreds of PRs: backlog handling, not hundreds of simultaneous workers

“Closing” must distinguish merging correct changes from rejecting/superseding unsuitable PRs. A raw closed count is not accepted throughput. Current local candidate commits and controller-assisted pushes are not a demonstrated factory-managed PR lifecycle. Review research/roadmap headings are not proof of an implemented GitHub operator.

**P1 — durable PR intake/reconciliation.** Depends T8 and the canonical store. Split provider client, normalized work contract and reconciliation tests into small cards.
- Acceptance: scoped credentials and repository allowlist; paginated snapshot intake plus idempotent event/reconciliation handling keyed by repo/PR/head SHA. Duplicate/out-of-order events and restarted controllers do not lose or double-dispatch work. Provider limits cause bounded backoff/admission, not hot retries. Untrusted PR code receives no host secrets and requires T11-qualified execution before it runs.
- Verification: offline provider fixtures for pagination, duplicates, head updates, rate limits and lost-event recovery; read-only authorized repository probe before any external mutation.

**P2 — review/repair/CI/merge-or-close lifecycle.** Depends P1, T7/T9, T11 and applicable T12 approvals. Split independent review, repair/CI and finalization into separate small cards.
- Acceptance: normalize actionable findings, repair within bounds, independently recheck current head/base and required CI, and finalize under branch protection and explicit repository policy. A head/base change invalidates stale acceptance. Unknown write outcomes are reconciled rather than replayed. Default is report/approval; automatic merge or close needs separate explicit authorization. Do not close an unaddressed PR merely to increase totals.
- Verification: injected failing CI, review rejection, merge conflict, changed head/base, expired approval and ambiguous provider-write outcome. Authorized disposable-repository journey must read back exact merge/closure state and commit; no production bulk mutations during qualification.

**P3 — sustained throughput qualification.** Depends P2 and measured local/remote capacity. Run successive benchmark cards, not a fleet expansion by assumption.
- Acceptance: proposed staged backlog benchmarks of 10, then 25, then 100 PR-shaped work items with duplicate events, mixed difficulty, conflicts and injected outages; distinguish simulated lifecycle coverage from real coding/remote-PR acceptance. Report queued/processed/merged/rejected/escalated separately, accepted changes per elapsed time, regressions/false acceptance, retries, cost and resource pressure. Hundreds in a queue does not mean hundreds of concurrent agents.
- Verification: begin with deterministic offline backlog/restart tests; then a separately authorized real low-risk pilot and extended soak with exact outcomes. Keep two hosted coding workers and one build queue until measured evidence permits more; additional remote execution must be discovered, isolated and cost-approved. Neither test counts nor installed CLI counts establish a PRs-per-day rate.

Checkpoint P: reliable small-batch PR lifecycle first, sustained measured backlog operation second. No defensible calendar deadline or overall completion percentage exists before a full app journey and a real PR pilot expose their failure/rework rates.

### Delivery order and explicit exclusions

1. T10c's common-CLI inventory is complete and qualified locally. T10b/T10d qualify actual adapters before T10e selection. Work on disjoint runtime files may overlap T8/T10a; no additional Cargo queue.
2. T8/T9 plus T10a and A1 → A2 → A3: prioritize one working app journey over more adapters or dashboards.
3. T11/T12 plus A4 establish trustworthy repeatable delivery. P1 read-only intake can overlap once its store/ownership contract is stable; untrusted execution and PR writes wait for their safety/authorization gates.
4. P2 proves one complete PR lifecycle; P3 measures backlog scale. No promise of arbitrary app generation, automatic production deployment, hundreds of simultaneous agents, or bulk PR closure follows from this plan.

## Previous accepted checkpoint (historical)

T5 workflow validation and T4a bounded subprocess capture are integrated in local main at `aeb4b91f31f22e7e66a08f1d3b9d67e102d580c1`. T4a final source-bound qualification passed 273 workspace tests, strict Clippy, formatting and separate spec/quality reviews. Main passed all 15 capture tests again; all three retained worktrees were synchronized at that implementation commit. T4b streaming/log quotas remain permission-blocked with no implementation. The existing scheduler timeout remains an unresolved reliability issue; no root cause or fix is claimed. On user request, the controller is committing these planning updates and pushing main; deployment and paid resources remain outside authorization. Earlier counts, resource samples and blocked-worker descriptions below are historical observations, not current acceptance state.

## Active restart strategy — 2026-10-13

User authorized re-strategizing and restarting implementation. Preserve the accepted implementation; do not restart from a scaffold. Local accepted base is `02beae0d57ae2d6414f39628d8a8bb8b2a51cc12`. Consolidation is complete: three clean synchronized worktrees (`ghost-factory`, `ghost-worker-a`, `ghost-worker-b`), with 19 redundant folders removed and recovery archives retained. Source-bound qualification recorded Rust 246, Python 90, API 28, model 22 and listener 3 passing; the final independent packet review passed. The two older fan-out auditors failed and are excluded from review evidence. No push/deployment occurred.

### Throughput reset

- Reuse exactly the two existing worker lanes. Main is the integration authority; workers cannot commit, merge, push, broaden file ownership or create worktrees.
- Current host sample: two physical/four logical cores, 100% CPU, 1.51 GiB available RAM, 31.84 GiB free disk. No user services/apps will be stopped. This supports source/reasoning overlap, not multiple compile pipelines.
- One serialized Cargo queue, one build job, serial process/integration tests. Every queue request specifies its workspace, arguments and receipt. Never allow one worktree's binaries to masquerade as another's accepted artifacts.
- Do prerequisite discovery/impact once in the controller and supply narrow task cards. Use durable worker processes on an actually probed existing subscription route; no paid fallback. Provider timeouts/capacity errors are failures, not PASS.
- RED -> GREEN for each behavior. Two-stage spec then quality review; controller reruns focused tests and the final integrated union. No partial feature is called complete.

### First executable batch

**T4a — bounded subprocess capture; owner worker/a.** Writable: `crates/ghost-process/src/lib.rs`, `crates/ghost-process/tests/bounded_output.rs`. Keep existing `output(command, deadline) -> io::Result<Output>` compatible; default hard limits for both streams. Add configurable explicit limits for small deterministic fixtures. Collect both streams concurrently in bounded chunks; exceeding either quota returns an error, never success with truncated evidence. Deadline, future-drop and owned-child/descendant cleanup must remain intact. No unbounded `wait_with_output` buffering remains in this path. RED/GREEN tests: stdout/stderr overflow, exact boundary, normal binary output/nonzero exit, deadline, dropped capture and owned descendant cleanup. Verification: queued `cargo test -p ghost-process --locked --offline -- --test-threads=1`; consuming runtime/engine regressions after integration.

**T5 — validated dependency order; owner worker/b.** Writable: `crates/ghost-core/src/workflow.rs`, `crates/ghost-core/tests/workflow_validation.rs`. Add typed validation and checked execution order. Duplicate/blank node identifiers, missing dependency targets, self-cycles and multi-node cycles reject before an order is returned; deterministic valid order preserves existing API behavior. Existing `execution_order() -> Vec<usize>` remains source-compatible and returns no executable tasks for an invalid graph; consumers can obtain diagnostics via the checked API. Use an iterative traversal so deep user-controlled graphs cannot overflow the stack. Do not implement a new scheduler or general workflow compiler. RED/GREEN tests: malformed graphs, deterministic valid branching/disconnected graphs, empty workflow, forward references and a deep chain. Verification: queued `cargo test -p ghost-core --locked --offline -- --test-threads=1`; final consumer build.

**T4b — streaming-worker quotas; active worker/b card alongside resumed T4a, after T5 acceptance.** Own `crates/ghost-runtime/src/worker/custom.rs` and dedicated streaming tests only. Bound NDJSON line/stream sizes, stderr drain and event-log bytes. Preserve the existing >128 KiB early-output/1 MiB stdin conformance fixture; do not weaken it to fit new defaults. Enforce limits before allocation/append, terminate on overflow, and reject apparent final success from incomplete evidence. T4 remains incomplete until T4a and T4b pass their joint cleanup/deadline/flood tests.

### Subsequent dependency waves

1. Once this batch is accepted: T6 immutable criterion/evidence contract, then T7 engine consumer; run T4b alongside contract work when file ownership is disjoint.
2. T8 fencing/unknown-effect policy plus T10a reproducible context; T9 scheduling waits on T5 and T8.
3. Second adapter conformance and brownfield corpus; expand concurrency only after two measured accepted batches demonstrate a gain without memory pressure, conflicts or quota retries.
4. Isolation discovery -> isolated execution/evaluator implementation -> adversarial conformance. CI/package/approval/rollback/unattended fault benchmark remain separate gates. External publication, paid resources and further deletion require specific approval.

Checkpoint per batch: exact changed paths, expected test manifest, RED/GREEN logs, spec-review PASS, quality-review PASS, controller verification, source-bound union qualification and then local integration. Record blockers and receipts under Clara's `services/ghost-build/20261013-162032/`; keep prior recovery records unchanged.

## Historical audit and original roadmap (preserved, not current status)

## Scope and decision

This is a status audit and implementation plan, not authorization to publish, spend money, delete worktrees, change global profiles, or deploy. No implementation source was edited for this audit. Preserve the existing `.hermes/plans/2026-10-11_122042-ghost-factory-research-and-marathon-build.md`; this document is a current execution overlay, not a replacement for that architecture plan or `docs/ROADMAP.md`. Tasks are tracked in `tasks/todo.md`.

**Decision: consolidate the already-built local MVP before adding a larger fleet.** Ghost Factory is past a scaffold: its trusted-local execution/control-plane development milestone exists. The much wider factory—isolated, independently verified, dependency-aware, deployable and continuously maintained—is unfinished. No defensible overall completion percentage or delivery-date promise follows from a test count.

## Evidence-backed starting state

### Published checkpoint

- Primary checkout: `C:/Users/pc/Documents/projects/ghost-factory`.
- Local `main` and authenticated live GitHub `main` both resolve to `98a8867c47b085848d8262a9153fd8769da71e85`.
- GitHub repository is private. The live Actions API reports **zero workflow runs**, not passing hosted CI.
- The published checkpoint implements spec intake; explicit trusted-local custom worker execution; separate candidate worktrees from committed HEAD; real verification; bounded repair; exact candidate-tree checks; local commits and retained evidence; no automatic publication. Python's unsupported BUILD path fails honestly rather than inventing artifacts.
- Historical checkpoint evidence records 129 Rust tests. A fresh audit run against **primary current files including WIP**, not just the published commit, completed **162 Rust tests, zero failures**, with `cargo test --workspace --locked --offline -- --test-threads=1`, one Cargo build job, exit 0.

### More advanced integration draft

- Most advanced collected work: `C:/Users/pc/Documents/projects/ghost-charlie-build-integration`, branch `charlie/build-integration`, HEAD `c1900b041f23587f64006ee7d2a8d2bb0fe7947a` plus substantial uncommitted/untracked implementation.
- `c1900b0` is a WIP-preservation commit one commit ahead of main; it is not the final implemented snapshot. Main does **not** contain the integration draft simply because their histories are close.
- Retained final execution logs were read and parsed: **246 Rust tests, zero failures; 90 Python tests; 28/28 built server/client checks**. Retained strict Clippy and binary-build logs complete successfully; TypeScript install/build evidence exists. These are prior execution results, not new full Rust/control-plane reruns in this audit.
- Fresh audit execution of the advanced Python suite independently completed **90 tests, exit 0**.
- Two final real hosted OpenCode/LongCat coding receipts each contain all **22 canonical acceptance cases**. This audit reconciled identities/values/counts against the current harness AST, checked retained evidence exists, and confirmed both candidate worktrees are clean with local candidate commits. Candidates: `e7473fd5d8abbaeef2361af092cbc2b46c61da57` and `9884ec4918e1d0c57d73627865725c28c2e1ca27`.
- Advanced source contains canonical interprocess store locking/CAS, authenticated job lifecycle, deterministic bounded job scheduling, actual slice execution, durable cancellation, single-store server authority, restart interruption handling, persistence-only recovery without worker replay, tracked graceful shutdown, shared process guards, binary terminal-error capture, bounded/validated HTTP clients, opt-in Python Rust client and an OpenCode custom-protocol adapter.
- Earlier HIGH/MED lifecycle review findings were followed by resolution and focused N1 PASS. Do not present the old review as the final current defect list. Acceptance-review PASS is also narrowly scoped, not a security-sandbox certification.
- Full repository formatting remains red on inherited baseline files. Debug binaries, cooperative held-out fixtures and a small slug task do not certify a release, hostile-code isolation, arbitrary-project correctness, power-loss durability or 24/7 operation.
- Source-binding caveat: 65 of 70 earlier delivery-receipt source hashes matched; five differ in later scheduler/CLI/harness/docs work. The final harness/adapter/acceptance-test hashes match the newer 001 receipt. This audit's primary build replaced the shared target's CLI binary, so its hash no longer equals the earlier advanced binary receipt. This is a shared-build-output provenance issue, not evidence of a source regression. Rebuild the selected snapshot and capture its source/binary identity before running any advanced acceptance harness.

### Work preservation and coordination

Programmatically inventoried **20 registered worktrees: 16 dirty, four clean**; all status reads succeeded. Primary has **13 modified tracked paths and five untracked paths** at the inventory snapshot. Numerous lane drafts duplicate newer integration files; changed-line totals must not be added as if every copy were unique delivered functionality.

Full exact per-worktree status, branch, HEAD and ancestry is retained in `C:/Users/pc/AppData/Local/hermes/profiles/clara/cache/ghost-audit/worktrees.json` and append-only `worktrees.jsonl`. The 20 paths are:

- `ghost-factory` — primary published checkpoint plus original WIP.
- `ghost-charlie-build-client` — client draft and copied shared prerequisites.
- `ghost-charlie-build-integration` — most advanced integration source and acceptance receipts; preferred reconciliation input, not yet a committed final base.
- `ghost-charlie-build-luna` — process/store draft.
- `ghost-charlie-build-python` — Python bridge/tests/worker adapter draft.
- `ghost-charlie-build-quality` — quality/CI draft.
- `ghost-charlie-build-review` — review snapshot/drafts.
- `ghost-charlie-build-sol` — scheduler/CAS/server-authority draft.
- `ghost-charlie-review-fixes` — older review-fix snapshot.
- `ghost-marathon-20261011-211736-client` — clean preservation base.
- `ghost-marathon-20261011-211736-integration` — preservation base with execution note.
- `ghost-marathon-20261011-211736-process` — failure-evidence test draft.
- `ghost-marathon-20261011-211736-python` — Python bridge/tests draft.
- `ghost-marathon-20261011-211736-quality` — quality/CI draft.
- `ghost-marathon-20261011-211736-scheduler` — scheduler draft.
- `ghost-marathon-20261011-211736-store` — store CAS/concurrency draft.
- `ghost-wt-cli` — clean older branch, committed tip ancestral to main.
- `ghost-wt-engine` — clean older branch, committed tip ancestral to main.
- `ghost-wt-runtime` — older ancestral branch with untracked worker brief/log.
- `ghost-wt-spec-intake` — clean older branch, committed tip ancestral to main.

This is an inventory, not a complete semantic disposition or a new backup. No worktree was removed, reset or merged. Compare unique content before consolidation; preserve dirty files, staged diffs, untracked files and branch tips with verifiable recovery handles.

## What is still missing

1. One reviewed, committed, formatting-clean integration artifact and real hosted CI/release portability.
2. Hard filesystem/network/credential isolation; hostile-candidate-resistant evaluators and protected holdouts. Worktrees, permission JSON, bearer auth and process guards are not sandboxes.
3. Protected versioned contract/acceptance-to-evidence mapping, stronger workflow validation and dependency-aware execution beyond the current simple bounded job scheduler.
4. Crash checkpoints/fencing and explicit effect reconciliation beyond restart interruption-to-failure. Current recovery does not prove resumable, distributed or power-loss-safe workflows.
5. Enforced output/memory/disk/token/cost quotas and resource-aware admission. A small `max_concurrent` field is not adaptive capacity management.
6. Broader repository intelligence, reproducible brownfield task context, native runtime conformance, actual DMR-X routing integration, operator event/approval surfaces.
7. Approved publication/deployment/rollback, maintenance observations, research/evolution promotion and a demonstrated unattended reliability benchmark.

## Maximum-throughput operating model

### Host budget

Measured laptop: two physical/four logical CPUs, 7.87 GiB RAM, about 35.11 GiB free disk at initial inspection. Available RAM fell from 1.94 GiB to about 1.0 GiB and CPU sampled at 100%. Existing Node/Python services, search indexing and antimalware also consume resources. Do not kill user apps or unrelated services to create capacity.

**Initial ceiling, not a claimed load-tested optimum:**

- Two simultaneous hosted-model coding workers, each with a disjoint writable-file allowlist.
- At most two additional lightweight/read-only reasoning/review roles, only if RAM and tool latency permit. Roles are not all permanent processes.
- Exactly one local Cargo build/link/test pipeline; `CARGO_BUILD_JOBS=1` and serial integration tests initially.
- One integration authority; one independent verifier. Workers cannot self-merge or broaden scope.
- While available RAM is below 1.5 GiB or local verification is overloaded, stop admitting additional local build work; keep queued source/review tasks bounded. Do not stop unrelated existing work.
- Expand coding workers from two to three only after two completed measured batches show acceptable memory, tool latency, quota failures and merge rework. These are proposed rollout thresholds, not proven benchmark results.
- More significant scaling requires verified remote Linux/container build and isolated-worker capacity. Discover availability, credential scope, permissions and cost before using it. No paid fallback or service spend is authorized by this plan.

Maximum capacity means **maximum accepted changes per unit time**, not maximum simultaneously open agent processes. Measure task queue wait, model time, compile time, verifier time, retry count, conflicts, RSS and accepted slices. A full Rust rerun on this loaded laptop took many minutes despite a warm target.

### Six ownership lanes

- **Integrator/contracts (controller):** shared `ghost-core` schemas/ports, root manifests/locks, registration files, integration branch, source/binary receipts and serial merges. Contracts freeze before consumers begin.
- **Runtime/process worker:** `ghost-process`, runtime custom adapter and owned supervision tests. No store/scheduler edits.
- **Store/recovery worker:** canonical store implementation and storage tests; scheduler contract changes requested through the integrator. No duplicate persistence authority.
- **Engine/evaluator worker:** slice verification/evidence and evaluator-owned conformance. Shared contracts read-only; no control-plane or runtime rewrites.
- **Operator/control worker:** API/server or client/UI in separately assigned sublanes; do not put two writers on `scheduler.rs`, `main.rs`, or the same client file.
- **Independent quality/release reviewer:** read-only review, protected negative tests, CI/release portability. Reject defects and incomplete suite manifests, not merely praise the builder's summary.

Only two coding lanes run concurrently on the present host; rotate these six roles through dependency-ready tasks. Additional reviewers can overlap selectively. Fresh worktrees must start from a named accepted integration SHA, not divergent old drafts. Existing implementation is reused after comparison, not blindly copied.

### Global rules

- Rust owns authoritative state; Python extends it and TypeScript consumes it. No second scheduler or router.
- One owner per shared type/store/contract; explicit versioned signatures and JSON fixtures before consumers.
- Each task carries goal, exact base SHA, writable paths, protected paths, acceptance criteria, test manifest, deadlines and receipt path.
- Run required repository-correct impact analysis before symbol edits; report callers/processes/risk and warn on HIGH/CRITICAL. The DMR-X graph is not Ghost Factory's graph. Resolve missing tooling rather than pretend impact ran. Detect changed scope before authorized commits.
- Real readiness probe for the exact CLI/provider/model before a coding launch; tool use and streaming must work. A catalog entry or health response is insufficient. Existing model receipts establish earlier execution, not unlimited present quota.
- Every worker returns actual source changes and machine-readable evidence. Controller reruns the exact requested tests and consuming build after the final edit.
- One build queue prevents cross-worktree Cargo contention. Never use an unqualified shared `target/debug/ghost-cli.exe` as provenance. Pin source snapshot/toolchain, rebuild the selected tree, copy binaries to snapshot-named acceptance artifacts and record hashes. Do not launch another worktree build during acceptance probes.
- Small task cards, normally up to five implementation/test files. Shared registration and compatibility changes belong to the controller. No blanket formatting in a mixed-feature lane.
- Durable task receipts/ownership leases permit resumption after chat resets. An autonomous supervisor is a separate approved execution task and must recheck ownership before takeover. No supervisor was installed by this planning pass.
- Publication, deletion and spending remain explicit human gates.

## Dependency-aware delivery waves

### Wave 0 — consolidate, do not rebuild

**Task 0: Preserve and disposition all collected work.** Owner integrator; dependency none; source edits none.
- Acceptance: snapshot tracked/staged/untracked source with hashes; preserve branch tips; classify each of the 20 trees as integrated/superseded/unique/deferred; confirm no active writer owns target files.
- Verification: compare manifests before/after and compare unique diffs against the most advanced integration tree; backup is not proof of integration.

**Task 1: Requalify the exact advanced integration snapshot.** Owner integrator plus independent reviewer; depends 0; scope receipts and existing harnesses, no new subsystem.
- Acceptance: freeze complete source/test inventory; rebuild exact seven-crate draft; run full Rust/Python, strict Clippy, TypeScript and 28-check server/client journey; retain cancellation/restart/fault-injection coverage and rerun source-bound live worker only on an approved/free/subscription route.
- Verification: documented `cargo test --workspace --locked -- --test-threads=1`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --workspace --bins --locked`; `python -m unittest discover -s tests/python -v`; `pnpm install --frozen-lockfile && pnpm build`; existing `scripts/verify_local_api.py` and `scripts/verify_model_run.py` with fresh output directories and exact immutable binaries. Diff and hash-bind source/receipts; do not infer final pass from old partial runs.

**Task 2: Close formatting debt in small mechanical batches.** Quality lane; depends 0; freeze file inventory first, split baseline files into batches of at most five; no concurrent writer on those files.
- Acceptance: no behavioral/schema changes; full `cargo fmt --all -- --check` succeeds; strict lint/test gates remain green.
- Verification: scoped diffs after every batch, final full formatting/lint/test gate. Do not add suppressions or `continue-on-error`.

**Task 3: Produce one integration checkpoint.** Integrator; depends 1 and 2.
- Acceptance: exact intended implementation, tests and necessary docs form one reviewed commit/branch; all original WIP recoverable; fresh committed-tree checks pass; old drafts explicitly dispositioned, not deleted to manufacture cleanliness.
- Verification: exported committed snapshot, all suite manifests, source/binary hashes and change-scope analysis. Local commit only after task authorization; GitHub push/CI is a separate approval gate.

Checkpoint: usable coherent local MVP, not production factory. Tasks 1 and 2 may perform source review in parallel, but their Cargo verification shares one queue; final Task 3 rebuilds their union.

### Wave 1 — safe speed and trustworthy acceptance

**Task 4: Bound subprocess output.** Runtime lane; depends 3. Likely `ghost-process/src/lib.rs`, runtime `worker/custom.rs`, supervision and cleanup tests.
- Acceptance: stdout/stderr have explicit byte/line/log limits; flooding cannot exhaust memory/disk; timeout/cancellation still closes owned processes and produces truthful incomplete evidence.
- Verification: output-flood, oversized NDJSON, early stdout during large stdin and cancellation fixtures; relevant runtime/process/engine tests, then workspace gate. Keep acknowledged Windows attachment and detached-group limitations explicit.

**Task 5: Validate dependency workflows.** Contract lane; depends 3. Likely core `workflow.rs`, error/version fixtures and focused workflow tests; compatibility registrations controller-owned.
- Acceptance: duplicate/missing nodes and dependency cycles fail before dispatch; existing valid order behavior remains compatible; bounded loop semantics not confused with a DAG cycle.
- Verification: deterministic no-model malformed/valid graph fixtures and full consumer compile. Do not prematurely build a general workflow compiler.

**Task 6: Define criterion evidence contract.** Integrator/contracts; depends 3. Likely core spec/evidence version fixtures and tests.
- Acceptance: original requirement/base/policy identity is immutable; each criterion is passed/failed/unverified with real evaluator references; passing one shell command cannot mark every prose criterion satisfied.
- Verification: serialization/version migration and evidence-completeness negative tests. Deliver named contract SHA before engine consumers start.

**Task 7: Implement criterion acceptance against protected evaluator inputs.** Engine lane; depends 6. Likely engine evidence/runner plus narrow conformance tests.
- Acceptance: complete declared evaluator results required; missing/tampered/duplicated criteria rejected; bounded repair cannot weaken intent. Cooperative-local checking stays labeled until stronger isolation lands.
- Verification: seeded defects, receipt forgery/truncation regressions, candidate/verifier mutation fixtures and actual end-to-end journey.

Checkpoint: alternate runtime quota task 4 with graph-contract task 5; task 6 contracts land before task 7 writes. Two independent writers maximum, no shared file contention.

### Wave 2 — resumable scheduling and useful project work

**Task 8: Specify restart ownership/effect policy.** Contract/store lane; depends 3 and validated policy contract. Scope core ownership fixtures, canonical store extension and narrow tests.
- Acceptance: define attempt identity, fencing/lease ownership, restart categories and unknown external-effect policy; retain terminal-winner CAS; never rerun effects solely because persistence failed.
- Verification: cross-process claim, stale writer and terminal cancellation fixtures. Retain existing interprocess store; a database rewrite needs measured justification.

**Task 9: Add checkpoint-aware scheduling/admission.** Scheduler owner; depends 5 and 8. Scope scheduler/lifecycle/persistence plus focused test file; registration controller-owned.
- Acceptance: dependency-ready jobs admitted within resource limits; stale attempts cannot finalize; interrupted work resumes only at declared safe/idempotent checkpoints; unknown effects block/escalate rather than replay.
- Verification: crash at claim/execute/verify/finalize, resource pressure, fairness, stale-result, duplicate dispatch and shutdown barrier fixtures. Existing interruption-to-failure behavior remains default until each resume class is proven.

**Task 10: Bounded repository context and a second worker adapter.** Two successive independent small cards, not one large rewrite; depends 3 and stable worker/contract versions.
- Context card: discover manifests/test commands/protected paths and changed scope into reproducible bounded context; test on Rust/Python/TypeScript fixture repositories.
- Adapter card: one additional available runtime through the existing protocol; reject unsupported capabilities; run the same success/nonzero/timeout/cancellation conformance. DMR-X routing only when exact client streaming/tool probes pass.
- Verification: manifest/context fixtures and real native CLI proof in disposable trusted repositories; no model-name assumptions or paid fallbacks.

Checkpoint: prove a useful brownfield bugfix/refactor across a representative repository corpus, measure throughput and rework, then choose wider graph/review work. Do not use ATHENA/ARGUS as the first crash test.

### Wave 3 — isolation, remote release, and unattended operation

**Task 11: Qualify one isolated execution/evaluator backend.** Security/runtime lane; depends stable contracts and verified supported remote/local container capacity. Split platform spike, implementation and conformance into separate cards.
- Acceptance: builder cannot access evaluator inputs, host secrets or forbidden network/files; resource quotas enforced; deliberate escape/forgery fixtures rejected; unsupported native Windows capabilities explicit.
- Verification: supported-platform conformance with synthetic secrets, protected holdouts, egress and filesystem tests. Existing process guards do not satisfy this gate.

**Task 12: Release/operate under explicit approvals.** Separate small CI, packaging, approval and rollback cards; depends 3 and applicable safety gates.
- Acceptance: authorized hosted Linux/Windows CI actually runs and passes; signed-off source-bound release artifacts install in a clean environment; publication approval bound to immutable commit/artifact; rollback and deduplicated observation-to-repair journey tested.
- Verification: read back exact GitHub runs/artifacts/deployment target; injection of failed deploy and provider outage; extended crash/resource-budget runs with measured false-acceptance/escalation rates. No automatic production merge until the demonstrated low-risk profile qualifies.

Dashboard/MCP, research/evolution and universal transformation modes follow stable execution/acceptance contracts; they are not prerequisites for the next usable checkpoint.

## Delivery evidence and risks

- Never add overlapping test counts across runs. Use final complete-run result sets and reconcile with the expected test-file manifest.
- Primary main WIP and integration source are different snapshots; a passing suite in one does not certify the other.
- Historical receipts remain useful evidence but cannot substitute for the final selected source/binary acceptance gate.
- Two read-only delegates in this audit did not deliver usable completed reports before their timeout; no independent new-review PASS is claimed.
- Safe defaults preserve host applications/services; resource cleanup and remote compute need separate verified scope.
- No honest calendar speedup can be promised before measuring two integrated batches. Scale from accepted throughput, not task/agent count.

Audit receipts: `C:/Users/pc/AppData/Local/hermes/profiles/clara/cache/ghost-audit/` including `worktrees.json`, `github.json`, `rust-tests.log`, `integration-python-tests.log`, `retained-evidence.json` and `model-artifact-validation.json`.
