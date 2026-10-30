# Ghost Factory: autonomous delivery with independently verified quality

Status: CI checkpoint `60471a1` and C04a library checkpoint `c3bed969` are saved. C05a behavior-grader slice is verified and included in the latest user-authorized local checkpoint; resume from `docs/AUTONOMY-QUALITY-SESSION-HANDOFF.md`. C05b dependency freezing/export/tamper integration and hosted-platform/full-workspace/model/app gates remain open. Section 10 is the continuation sequence; C01-C16 remains the sole milestone ledger. Earlier authorization statements are historical, not a fresh push/deployment instruction.

Historical execution authorization: the user requested “Commit done work then plan for next steps and keep working with subagents and with opencode deepseek.” That instruction produced the local CI/C04 saves. The later C05 continuation did not itself authorize another commit; the latest explicit request to explain, commit and hand over now authorizes this C05a local save. Stop implementation at this checkpoint. Push/merge, production publication/deployment, paid resources and global toolchain changes remain unauthorized. Evidence is under `.agent-work/autonomy-quality/`; sealed historical records retain their original verification-time state.
Prepared 2026-10-30 for Dismas. Checkout: `C:/Users/pc/Documents/projects/ghost-autonomy`.
Audited branch: `feat/autonomy-research-ree`; HEAD: `dff8589e9a4f40a00d2db517913f44f2f63d5d59`.
Main remains `898dbaa7b876d94e4c61a0af4ece98086144e345`; this checkpoint is not integrated into main.

## 1. Recommendation in plain English

Keep the Factory we have. Finish one reliable production loop before adding agents, dashboards, general self-improvement or full reverse-engineering parity.

The first product milestone is: an approved request produces a genuinely model-written, clean-installable app; Factory detects defects, repairs within a fixed budget, independently verifies real user journeys, and returns the exact accepted artifact without a person stitching the stages together.

The next milestone is unattended processing of approved low-risk work, inside enforced execution boundaries, with durable status, safe recovery and honest escalation. Autonomy means freedom inside a defined policy, not permission to invent requirements, rewrite tests, repeat uncertain effects or deploy anywhere.

Factory owns production. Research is an optional experiment laboratory. REE is optional evidence gathering for tasks that need it. Neither is required for ordinary application builds. Keep their existing lifecycle and evidence authorities; do not create a competing scheduler.

## 2. What is established, and what is not

### Fresh checks in this planning pass

- Git status was clean before documentation creation; exact branch and HEAD were read back.
- Current-helper read-only delivery verification exited 0 for `.agent-work/autonomy/factory-v6/delivery`: `passed:true`, `runtime_qualified:true`, `read_only:true`, commit `a4ba338df6f5f5c318b9badca08d6140c6c966f0`. This revalidated retained commands/evidence/artifact identity, not a fresh app execution or AI generation. Its one configured final checker is distinct from the journey receipt's ten named assertions.
- The retained native v6 receipt says `model_qualified:false`. The worker is authored template-copying code with a deliberately seeded defect (`examples/autonomy/worker.py:16-25`).
- A new read-only model-prerequisite check exited 1 at `2026-10-30T06:03:58.003412+00:00`: total memory 8451002368 bytes, available 1051607040, required reserve 2147483648; free disk 11008626688, required 1610612736. Runtime/model files existed; no model call ran. The reserve is frozen operator policy, not a proven model minimum. This transient observation must be repeated before execution.
- Static inspection found 66 `test_*.py` files under `tests/python`, five importing pytest. This is a file inventory, not a collected test count or a passing suite. Python 3.12 exists at the handoff path; the conventional Python311 path checked did not exist, which does not prove Python 3.11 is unavailable everywhere.

### Reusable implementation observed in source

- Frozen graph/spec/check inputs and ownership: `crates/ghost-engine/src/workflow/contract.rs:13-95,106-141`.
- Dependency readiness requires persisted accepted outcomes: `crates/ghost-engine/src/workflow/contract.rs:167-180`.
- Native one/two-worker waves and serial combined-tree requalification: `crates/ghost-engine/src/workflow/execute.rs:159-176`; `crates/ghost-engine/src/workflow/integrate.rs:82-165`.
- Per-step bounded repair and evidence-backed acceptance: `crates/ghost-engine/src/slice/repair.rs:190-201`; `crates/ghost-engine/src/slice/runner.rs:379-434,475-547`.
- Clean export and externally pinned final checks, plus non-executing readback: `scripts/factory_artifact_acceptance.py:120-218`.
- Server queue/CAS/cancellation and workflow journal/effect markers exist, but are different execution paths: `crates/ghost-api/src/scheduler.rs:285-369,492-545`; `crates/ghost-engine/src/workflow/journal.rs:68-104,136-171`.

### Concrete gaps that determine this plan

1. Full regression/CI acceptance and two final delta reviews remain open in the checkpoint (`docs/AUTONOMY-CHECKPOINT-HANDOFF.md:41-53`). Historical passes are not current-source acceptance.
2. CI uses Python 3.11/unittest without a pytest install or pytest invocation (`.github/workflows/ci.yml:100-118`), while files contain top-level pytest tests and parametrization (`tests/python/test_ree_ai_intervals.py:13,44-95`). Installing pytest alone would not make unittest execute those function tests. Collection coverage must be repaired and measured.
3. Unsupported Markdown headings discard requirements (`crates/ghost-engine/src/slice/specparse.rs:35-51`). An accepted plan schema is not proof the original request survived into the worker prompt.
4. Ordinary-language planning, decomposition and trustworthy checker authoring still need operator preparation (`docs/WORKFLOW-EXECUTION.md:48-50`).
5. Final whole-app checks run once; known failure blocks future execution, while interruption becomes Unknown (`crates/ghost-engine/src/workflow/execute.rs:117-141,190-235`). Safe stopping is implemented; generic final-app repair is not.
6. The HTTP job scheduler invokes a single slice, not the dependency-aware app workflow (`crates/ghost-api/src/scheduler.rs:524-545`). A second scheduler is unnecessary; a workflow dispatch contract is missing.
7. Existing local qualification is a small slug-coding workload, not app competence (`scripts/qualify_local_worker.py:52-56,90-97`). Presence of weights, endpoint metadata or a successful file probe is not qualification.
8. The task-tracker evaluator's UI check searches HTML, not browser interactions (`examples/task-tracker/evaluate.py:87-95`). Historical API/persistence acceptance does not establish usable UI behavior.
9. Trusted-local workers/checkers have host access (`docs/WORKFLOW-EXECUTION.md:19-21,100-106`). Locks, ownership checks and process supervision are not filesystem/credential/egress containment.
10. Existing Research optimizes six-field context ranking; current software diagnostics are authored and adoption-ineligible. Retrieval improvement is not coding improvement (`crates/ghost-research/src/contracts/candidate.rs:7-14`; `research/software-context/campaign.py:67-89`).

## 3. Target operating loop and authority

`Request -> approved immutable contract -> independent checks -> validated dependency plan -> qualified worker -> isolated candidate -> node checks/repair -> serial integration -> clean-export app checks -> bounded app repair -> exact artifact -> approved delivery`

- Models propose decomposition, implementation and bounded corrections. Native code controls authority, attempts, dependencies, resource admission, evidence and termination.
- Every requirement has an ID mapped to tasks and observable checks. Assumptions and non-goals are separate. Unknown or contradictory requirements block admission or return one concise clarification.
- Builder-generated tests are useful development feedback, never the only acceptance authority. Freeze independent evaluator inputs outside builder reach.
- Fixable product failure, infrastructure failure and uncertain effects are separate typed outcomes. Never infer safety to retry from a generic nonzero exit.
- A logical effect ID remains stable across retries; each dispatch has a fresh attempt ID. Lost acknowledgements require reconciliation/deduplication, not blind replay.
- Worker handoffs include accepted base, dependency evidence, scope, exact remaining budget and retained failure diagnostics. Worker notes cannot change completion state.
- Start with one active coding worker and one serialized build queue on this constrained host. Native support for two builders does not prove two local models fit or improve throughput.
- Initial operator approval covers contract, checks, resources and allowed effects. Routine code edits proceed inside that envelope; ambiguity, depleted budget, uncertain effects and publication outside policy escalate.

## 4. Quality means an accepted product, not a high test count

Every app profile defines these gates before generation:

- Functionality: every mandatory requirement exercised; invalid/empty/boundary inputs covered; no hidden extra requirements in the evaluator.
- Integration and data: actual API/database behavior, persistence after process restart, migrations and recovery where required.
- Delivery: clean exported source installs with declared locked dependencies and starts using its documented command in a fresh environment.
- UI, when present: real browser create/read/update/error journeys, keyboard use, loading/error/empty states, agreed viewports and accessibility checks. Retain screenshots/traces and inspect usability against an explicit rubric; HTML strings are insufficient. Visual model judgment is supporting evidence, not sole correctness authority.
- Security and scope: protected inputs unchanged, no leaked credentials, declared auth/access rules enforced, dependency/security checks and mechanically enforceable architecture rules appropriate to the profile.
- Operation: agreed startup/response/resource budgets, owned process cleanup, bounded logs, observable failure and exact commit/tree/checker/model identities.

Mandatory gates are conjunctive: good styling or speed never compensates for broken data/security. Thresholds are profile policy, not universal scientific guarantees. Calibrate graders with valid alternative implementations and deliberately defective candidates before trusting their scores.

## 5. Ordered implementation cards — authoritative checklist for this proposal

Existing `tasks/plan.md`, `tasks/todo.md` and `.hermes/plans/autonomy-research-ree.md` are preserved. This file is the new proposal ledger; do not mark inherited tasks complete from this plan. Each card is a small independently reviewable slice, generally no more than five files. Split if implementation crosses that boundary. Proposed new filenames below are designs, not existing commands.

### Phase A — make the baseline trustworthy

- [ ] C01: Close checkpoint reviews and Python collection gaps. Dependencies: none. Scope: `.github/workflows/ci.yml`, new pinned test-dependency file, a collection/receipt verifier and focused tests; handoff addendum.
  Acceptance: reconcile pending reviews to exact bytes; one supported runner strategy collects both unittest and pytest cases; missing dependencies and empty/omitted collections fail. JUnit identities/totals reconcile without adding overlapping counts.
  Verification: reproduce missing collection with existing tests, then prove representative parametrized and TestCase tests execute on Python 3.11/Linux and Windows. Run the owning Python roots, preserve failures and explicitly disposition skips. No weakening assertions/timeouts merely to obtain green.
  Deliverable: a current-source test manifest and completed Python receipts, not a prepared queue.
- [ ] C02: Establish a reproducible Factory runtime package. Dependencies: C01's reviewed source freeze; worker investigation may proceed independently.
  Scope: native binding/build helper, packaging manifest, focused tests and usage docs; use existing Cargo workspace/build interfaces.
  Acceptance: current-source format, strict Clippy, build, Rust workspace and TypeScript gates complete; clean package can run without depending on another profile's disappearing cache. Reuse an unchanged controlled binary only when its existing complete source binding still verifies.
  Verification: clean export/source-to-executable binding and CLI smoke; retain exact toolchains/exits. Actual hosted CI requires later push/dispatch authorization; local checks are not relabelled CI.
  Deliverable: one source-bound usable runtime and explicit residual platform gates. No merge into main is implied.

### Phase B — one useful model-generated product

- [ ] C03: Preserve requirements through intake. Dependencies: C01. Scope: `slice/specparse.rs`, `slice/intake.rs`, focused parser/intake tests and format docs.
  Acceptance: preserve original request unchanged; reject or explicitly preserve unsupported sections rather than silently losing requirements; distinguish assumptions. Every mandatory requirement survives into effective prompts.
  Verification: unknown/nested headings, duplicated/contradictory/missing criteria and exact effective-prompt readback. Existing approved specs remain compatible or receive an explicit migration, not silent reinterpretation.
- [ ] C04: Compile a narrow app contract into native workflow inputs. Dependencies: C03. Scope: new contract module, compiler/CLI seam and focused tests; split shared registration if necessary.
  C04a library slice is verified: approved exact-byte inputs compile and publish to native plans/specs/checks; 18 compiler tests, 36 disjoint native regressions, scoped formatting, strict engine Clippy and exact-hash spec/quality review passed. See `docs/APP-CONTRACT-COMPILER.md` and `c04a-final-readback-v1.json`. This does not close the full C04 card: no model proposal authoring or compiler CLI; operator commands remain trusted-local, not a safe command language. Broader C01/C02 gates are still open.
  Acceptance: start with one approved Python/SQLite web-app profile; produce requirement/task/check/ownership mappings and a valid native Plan. Preserve the same original contract for evaluator and builder. Planning-model output is a proposal validated before dispatch.
  Verification: uncovered criteria, cycles, overlapping ownership, unsafe commands and unsupported stacks block before execution. Initial operator approval remains; test authoring competence is not assumed from schema-valid JSON.
- [ ] C05: Freeze and challenge independent app graders. Dependencies: C04. Scope: external API/data checker, browser checker, grader challenge tests and check manifest/docs.
  C05a behavior-only slice is verified and saved in this local checkpoint: both valid implementations passed all17 named checks, all eight seeded defects failed for their expected product reason, and consuming Python3.11 checks passed48/skipped1 with a separate real-browser pass. Exact-hash spec/quality review and final evidence/source readback passed. See `c05a-final-readback-v1.json` and the session handoff. Full C05 remains open: effective dependency/config freezing, clean-install/export/native-hook integration and missing-dependency/tamper challenges are C05b, not implied by authored fixtures.
  Acceptance: clean-install/start plus real browser/API/restart coverage; frozen checker code/dependencies/config are outside candidate authority. Valid alternate implementations pass and seeded shortcuts/defects fail.
  Verification: broken UI with correct HTML, lost persistence, missing dependency, wrong HTTP behavior and checker tampering are rejected. Capture browser traces and actual saved-data readback.
- [ ] C06: Qualify the exact open-weight coding configuration. Dependencies: C02, C05; small protocol qualification can begin earlier. Scope: existing Ollama adapter/qualifier, resource-dispatch admission and focused tests; split admission from coding-corpus work.
  Acceptance: record weights revision/digest/license/quantization, runtime/adapter/prompt/context/generation policy; recheck identity/resources at dispatch. Progress from strict output/file operations to unseen multi-file coding and repair after the model's own failed attempt. Reject malformed/truncated output without inventing repairs to its framing.
  Verification: retain actual model responses/actions and every consumed generation; run independent checks through Factory, not an operator-written substitute. Model/service uncertainty blocks dispatch; no silent hosted fallback. Tiny transport/proposer demonstrations do not qualify coding.
- [ ] C07: Add bounded final-app correction in native workflow authority. Dependencies: C02, C05; deterministic worker first, C06 for model acceptance. Scope: workflow contract/state transition, dedicated repair helper and focused tests; split cards before exceeding five files.
  Acceptance: only a known product-check failure with complete evidence can request an owned corrective attempt. Use an explicit total generation/repair budget; preserve the failed export. Re-run affected and prior criteria plus whole-artifact acceptance on a fresh export. No checker edits or wrapper restart of terminal workflows.
  Verification: seeded integration defect repairs; exhausted budget stops; checker crash/timeout, missing evidence, stale result, changed contract and unknown effects refuse correction. Recovery does not reset consumed generations.
- [ ] C08: Prove the complete real-model app journey. Dependencies: C03-C07. Scope: one end-to-end verifier, frozen app contract/checker configuration and usage docs.
  Acceptance: one request builds a task-tracking app with actual browser use and SQLite persistence; a follow-up change preserves prior behavior. Factory owns coding, integration, final acceptance and retained artifact; no manual stitching. Known-safe checkpoint resume does not repeat accepted work.
  Verification: start from clean input; independently clean-install/start final commit, perform browser/API/data/restart checks, inspect repair history and verify no unreported human edits. A deterministic defect test proves harness behavior; a separately retained real-model failure/repair proves model efficacy only if observed.
  Checkpoint A: an approved bounded request becomes a real runnable model-written app. This is not yet unattended production or arbitrary-app reliability.

### Phase C — safe unattended work inside a declared envelope

- [ ] C09: Select and qualify one isolation backend. Dependencies: C01; discovery can overlap Phase B. Scope: backend interface/probe, tests and deployment note.
  Acceptance: discover actual Windows/Linux/VM/container capabilities and resource costs; choose one viable backend, not assumed Docker/WSL availability. Define candidate/evaluator/controller/network/model-service boundaries and a tested dependency-install policy.
  Verification: observable denied out-of-workspace/credential/checker access and unapproved egress, including child processes. If no viable backend exists, report blocked rather than call trusted-local execution sandboxed.
- [ ] C10: Execute workers and candidates through that boundary. Dependencies: C09, C02. Scope: isolated executor adapter, policy configuration and focused containment/lifecycle tests.
  Acceptance: read/write mounts and egress allowlist are enforced; resource caps, descendant cleanup and controller/evaluator separation survive interruption. Publication credentials stay outside the coding environment. Dependency installation runs inside the same boundary.
  Verification: injected subprocess escape attempts, evaluator mutation, secret access, fork/flood/hang and parent termination; separate model-service access from general network permission. Existing cooperative path checks are not substituted for OS enforcement.
- [ ] C11: Route queued app jobs to the existing workflow controller. Dependencies: C08, C10 for unattended activation. Scope: workflow-job request contract, scheduler dispatch adapter, router/status seam and focused tests; split public contract from dispatch implementation.
  Acceptance: one durable app-job identity references the native workflow journal as execution truth. Reuse the existing queue; do not run the single-slice scheduler and workflow against the same active repository. Status returns queued/running/checking/repairing/accepted/failed/blocked/unknown honestly.
  Verification: duplicate submissions, stale results, concurrent owners, cancellation and controller restart cannot duplicate work or accept stale artifacts. Queue -> app workflow -> export -> independent readback is exercised through the actual public entrypoint.
- [ ] C12: Add bounded operational recovery and observability. Dependencies: C11. Scope: effect-reconciliation seam, status/events/notification adapter and focused fault tests, split as needed.
  Acceptance: health/progress/resource/budget and current artifact are visible; distinguish idle inference, useful progress and stalled work. Repair only known safe failures. Unknown effects require proof of containment/reconciliation or explicit operator handling; a timeout is not that proof.
  Verification: crash before dispatch, after dispatch, after effect/before acknowledgement, during integration/final checks and during receipt persistence. No duplicate external effects; cancellation/stop and safe resumption tested. Notifications carry evidence links without raw secrets; delivery channel setup is separately authorized.
  Checkpoint B: approved low-risk jobs can run unattended within enforced limits and escalate honestly, even if not every app succeeds.

### Phase D — measure reliability before scaling

- [ ] C13: Run representative repeated trials and a bounded soak. Dependencies: C08, C10-C12. Scope: benchmark manifest, runner/aggregator and independent result tests; reuse native execution and evidence.
  Acceptance: proposed pilot has ten development tasks and five sealed confirmation tasks, each repeated three times; include greenfield apps, brownfield changes, multi-file repair and regression-preserving follow-ups within declared supported profiles. Predeclare deadlines/generation budgets and failure rules. No cherry-picking or replacement trials hidden from the denominator.
  Verification: report first-attempt acceptance, bounded-repair acceptance, false accepts, regressions, escalations, Unknowns, interventions, resource use, wall time/tokens and accepted output per elapsed time. Label service/model/worker failures separately, retain every history and report uncertainty intervals. Reusing confirmation feedback makes it development data.
  Graduation proposal: at least 90% within-budget acceptance on the declared profile pilot, zero observed false acceptance/unauthorized effects, and every mandatory containment/recovery test passing. These are operator targets, not proven reliability bounds; the small sample cannot certify arbitrary apps. Run a separately frozen 24-hour mixed-job/outage soak before expanding active capacity.
  Scale only after measured accepted throughput improves without correctness/containment regression. Queue size is not concurrent capacity.

### Phase E — useful improvement and controlled delivery, not prerequisites for Checkpoint A

- [ ] C14: Turn Factory outcomes into a governed experiment dataset. Dependencies: C08, stable evidence from C13. Scope: new observation exporter, split/provenance validation and tests.
  Acceptance: use approved task/source/outcome fields; independently label software obligations; exclude secrets, hidden graders and prior-trial answers from optimizer context. Unknown/failed data is retained honestly, never fabricated into a success score. Keep Research/REE optional states explicit: absent, verified, unavailable, unresolved.
  Verification: input drift/overlap/inherited exposure blocks before proposal; optional absent REE/Research does not block an ordinary Factory build, required unavailable evidence does. Keep current fixture provenance unchanged until a separately reviewed stronger evidence contract exists.
- [ ] C15: Demonstrate a bounded worker-input improvement. Dependencies: C14, C06, qualified Research proposer if model-driven. Scope: context export/consumption, paired trial verifier and focused tests, in separate slices.
  Acceptance: begin with current six-field context configuration, not arbitrary prompts/plugins/evaluator edits. Freeze baseline/candidate/budgets; compare app acceptance with the same coding setup and independently recompute scores. Record proposal overhead and actual compute; equal proposal slots are not equal compute.
  Verification: useful coding gain must survive unused confirmation variants without correctness/security regression. Better retrieval alone, no gain, incomparable runs or uncertainty retain baseline. Only exact approved versions activate; rollback does not rewrite studies or replay workflows.
- [ ] C16: Add separately authorized publication/deployment and maintenance. Dependencies: C13, explicit target/credential policy; C15 is not required. Scope: artifact-bound publication adapter, target approval, readback and rollback tests; split Git and deployment delivery.
  Acceptance: publish only the exact accepted source/artifact under scoped credentials outside model context; verify remote result. Deployment additionally requires a chosen environment, secrets/backup policy, health checks, rollback and monitored failure-to-repair path. Local app acceptance never grants publication permission.
  Verification: disposable target pilot covers changed heads, duplicate events, unknown write outcome, failed health check and rollback. Production writes, merges, cost-bearing resources and service changes require explicit approval.
  Checkpoint C: measured narrow-profile autonomous production, optional evidence-backed improvement and governed delivery. Full REE parity, arbitrary-app generation and unsupervised self-modification remain separate ambitions.

## 6. Model and hardware decision

Use open-weight self-hosted models only. Do not choose by leaderboard or the smallest file that happens to load. Qualify model + serving runtime + quantization + context budget + worker protocol + Factory version together [R4].

Candidate experiments, not selected winners: official Apache-2.0 Qwen2.5-Coder 7B GGUF for a smaller coding baseline [R9], and Qwen3-Coder-30B-A3B-Instruct on adequate self-controlled infrastructure [R10]. The latter has 30.5B total parameters despite 3.3B activated; activated parameter count is not the resident-weight budget. These are examples with checked model cards, not a claim to be the latest/best models or to fit this host. Broaden the shortlist only if measured tasks warrant it.

Current host observations do not support promising comfortable multi-worker inference. Options before C06 execution: safely obtain sufficient headroom without stopping user services, provision a suitable self-controlled worker host, or keep provider-independent harness work moving while model qualification stays blocked. Discover GPU/CPU/runtime support and measure peak load/context/throughput before recommending a machine specification. No install, model download, remote-host access, purchase or policy-threshold reduction is authorized by this plan. A remote self-hosted service needs an explicit authenticated adapter/policy extension; the current loopback-only qualifier must not simply be weakened.

## 7. Research findings mapped to decisions

- Long-running agents need small increments, persistent feature/evidence state and usable handoffs, not compaction alone [R1]. Apply C03/C04/C08/C12; native journals remain authority.
- Prefer explicit composable workflow control and bounded agent discretion [R2]. Extend native controllers; do not revive the unimplemented Python BUILD backend or add a generic outer scheduler.
- Make architectural rules, startup procedures and diagnostics executable/legible [R3]. Apply C02/C05 and per-profile quality gates rather than increasing prompt length indiscriminately.
- Evaluate outcomes and the exact model/harness pair with repeated isolated trials [R4]. Apply C06/C13; a successful greeting, file write, fixture or single app does not establish reliability.
- Benchmark instructions/graders can be wrong or contaminated [R5,R8]. Test graders with valid alternatives and shortcuts; hide checker implementation/reference answers, not necessary behavior requirements. Do not infer contamination immunity from a repository's license.
- Durable replay does not guarantee exactly-once effects; idempotency must be enforced at the effect boundary [R6]. Apply C07/C11/C12 with logical-effect/attempt separation and explicit uncertainty.
- Filesystem and network controls must both be enforced and cover child processes [R7]. Apply C09/C10; the cited Linux/macOS implementation does not prove Windows containment.
- Independent end-to-end scenarios are useful factory feedback [R11]. Reuse final clean-export acceptance; do not copy vendor spending guidance or accept self-grading/LLM judgment as sole product correctness proof.

## 8. Research sources and limits

All sources below were fetched during this investigation; none of their experiments were reproduced here. Practitioner reports and author-reported benchmark findings motivate tests, not guarantees of Ghost performance.

- R1 — Anthropic, Effective harnesses for long-running agents, published 2025-11-26: https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents — fetched/read; internal web-app experience, not arbitrary-app or open-weight qualification.
- R2 — Anthropic, Building effective agents, published 2024-12-19: https://www.anthropic.com/research/building-effective-agents — fetched/read; architecture guidance; page warns tooling has changed.
- R3 — OpenAI, Harness engineering, published 2026-02-11: https://openai.com/index/harness-engineering/ — fetched/read; one team's product experience; no Ghost-specific causal speedup established.
- R4 — Anthropic, Demystifying evals for AI agents: https://www.anthropic.com/research/demystifying-evals-for-ai-agents — fetched/read; outcome/harness/trial methodology, not a universal pass threshold.
- R5 — OpenAI, Why SWE-bench Verified no longer measures frontier coding capabilities, published 2026-02-23: https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/ — fetched/read; reported defect prevalence concerns a selected difficult subset, not the whole benchmark.
- R6 — Temporal, Activity Definition/idempotency and retry policies: https://docs.temporal.io/activity-definition ; https://docs.temporal.io/encyclopedia/retry-policies — fetched/read; apply contracts without adding Temporal as a dependency.
- R7 — Anthropic, Making Claude Code safer with sandboxing: https://www.anthropic.com/research/claude-code-sandboxing — fetched/read; OS filesystem/network mechanisms, not proof a particular Ghost backend is secure.
- R8 — SWE-Bench Pro Verified authors, benchmark integrity analysis: https://arxiv.org/html/2609.08149v2 — fetched/read; local/Git/network/metadata leakage and task-test alignment; author-reported evidence.
- R9 — Qwen official 7B GGUF model card: https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/raw/main/README.md ; license checked at https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct/raw/main/LICENSE — fetched/read; published capabilities are not Factory acceptance.
- R10 — Qwen official agentic coding model card: https://huggingface.co/Qwen/Qwen3-Coder-30B-A3B-Instruct/raw/main/README.md — fetched/read; Apache-2.0 and total/activated parameter metadata; no local fit/throughput claim.
- R11 — StrongDM, Software Factories, published 2026-02-06, and principles: https://factory.strongdm.ai/ ; https://factory.strongdm.ai/principles — fetched/read; practitioner claims, no independent reproduction or implied spending recommendation.

## 9. Implementation discipline, risks and authorization

- Before changing existing symbols, run worktree-correct upstream impact analysis and report blast radius. Current checkpoint graph coverage was UNKNOWN; resolve/reindex separately if needed, never pretend a stale/unregistered index cleared new modules.
- Freeze scoped contracts and file owners before parallel implementation. Safe parallel tracks: test/receipt work, isolated grader work and backend discovery; serialize shared workflow/state contracts, native integration and one Cargo queue. Do not assign unrelated sibling worktrees.
- Required consuming checks run after the final source correction. Bind logs/checkers/model/runtime/artifact to exact inputs; source review is not runtime qualification, and a running queue is not a pass.
- Main risks: weak worker, wrong grader, lost requirements, final-app failure, duplicated effects, uncontained code and resource pressure. Cards above target each with explicit negative tests; adding agents alone addresses none of them.
- No defensible overall completion percentage, calendar deadline or throughput claim exists yet. C08 exposes real integration/repair cost; C13 measures reliability and capacity. Re-estimate after those gates, not from code volume.
- Authorization updated: implementation and local verification of this plan are now approved. Commits, push/merge, publication/deployment, paid resources, global toolchain changes and unrelated sibling-worktree modifications remain unauthorized; qualify resources and effects before model/engine execution.
- Recommended first execution scope if approved: C01-C02 plus C03 and independent C05/backend discovery preparation, then finish C04-C08 as the first product milestone. Do not postpone a working app until every optional Research/REE capability is complete.

## 10. Current continuation after saved checkpoint

Checkpoint `18ddd9120f9e3b1db05b510e40499c71e93f66c9` contains the parser/runner work, tests and documentation. Its commit readback verified all 13 staged blobs, empty index and a clean worktree. Recovery reran the 31 focused Python runner/bridge CLI tests successfully. The full Python failure was still open at that checkpoint; the later complete Windows rerun below passed without explaining its historical cause. Broader product gates remain open, and no C01-C16 card is marked accepted merely by a checkpoint.

### Earlier slice: local C01 baseline observation; hosted acceptance open

1. Correct only the Python CI job's observation envelope. Ten serial captures at the unchanged 900-second bound admit 150 minutes before parent reconciliation overhead. Set explicit checkout/setup/install/suite/upload step policies to 3/2/8/155/12 minutes, respectively; job policy 185 minutes leaves five minutes beyond their 180-minute sum. Pass `--timeout 900` explicitly. These overhead allowances are operator policy, not measured worst-case guarantees; source hashing, OS scheduling and artifact service availability remain external limits. Keep `if: always()` and no continue-on-error. Do not relax any component assertion, negative control or test deadline.
   - Owner: parent; OpenCode/DeepSeek supplies an isolated reviewed proposal. Paths: `.github/workflows/ci.yml`, `docs/PYTHON-VERIFICATION.md`, this plan. No existing code symbol changes.
   - Acceptance: actual YAML parses; only the Python job differs; suite invocation retains all roots and pins 900 seconds; every step has an explicit policy bound; total step budgets plus margin fit the job budget; evidence upload still requests failure on absent output.
   - Verification: parse/compare old and new jobs, source-level runner call count, exact numeric arithmetic, focused local timeout/failure evidence tests; independent configuration review. Hosted execution stays unverified until separately authorized push/dispatch.
2. Diagnose the retained RustClient stalled-header failure before choosing a fix. A subagent owns read-only source/evidence diagnosis; parent owns all production edits. Preserve the 0.06-second request budget and 0.25-second test assertion. Use the original suite's case outcome/elapsed evidence and separate server setup, thread start, caller wait and socket cleanup timings. Ten isolated passes are evidence of nonreproduction, not closure.
   - Likely paths only if evidence demands change: `python/rust_client.py` and a new focused regression module. Existing tests remain unchanged. Run upstream impact before changing an existing symbol; unknown graph coverage must be recorded, never relabelled LOW.
   - Acceptance: reproduce an attributable faulty boundary, implement the smallest repair if warranted and pass unchanged owning cases. If only scheduling variability is observed, record that result honestly without a speculative runtime patch.
3. Freeze source/config/docs and run one complete six-root Python verification with unique evidence and a sufficient operator observation window. Keep failures/skips and exact case identities; do not add focused counts to suite totals. Disposition both existing skips. A fresh full pass alone does not explain a historical timing failure or qualify reliability.

### C04 app-contract compilation: verified bounded library slice

The C04a library implements the researched Python/SQLite profile using native `Plan`, graph, ownership and spec/check admission. It preserves original request and exact approved contract Context, requirement/task/check mappings and separately approved command authority. It rejects uncovered or criterion-free tasks, cycles, global ownership conflicts, unsupported profiles, authority escalation, byte-pin drift and output amplification. Both review findings were reproduced and corrected before final review/consuming checks. No second scheduler or planning-model acceptance authority was introduced.

Local CI correction is committed at `60471a1`; the subsequent complete Windows Python3.11 baseline passed782/skipped2 with explicit skip disposition, without explaining the historical timing incident. C04a's18 compiler +36 disjoint native cases, strict scoped Clippy, scoped formatting and source-bound final readback passed. C05a's ten authored grader challenges, consuming48/skipped1, separate real-browser regression and exact-source final readback subsequently passed without changing the343 native inputs. Wider workspace formatting remains failed on18 unchanged baseline files; do not mark C02 accepted. Full receipts and current checkpoint discovery are in `docs/AUTONOMY-QUALITY-EXECUTION.md`. Next complete C05b dependency/config freezing and existing final-command/export/tamper integration, then separately qualify C06 workers, C07 whole-app repair and C08 real-model app execution. OpenCode assistance is not Factory worker qualification; the local open-weight/self-hosted requirement is unchanged.

### Parallel ownership and closeout

- Parent: commit/readback, plan/CI integration, diagnostic reproduction, source freeze, consuming tests and acceptance.
- Subagent A: read-only RustClient source/retained evidence diagnosis; no edits, new inference or duplicate suites.
- Subagent B: read-only C04 interfaces/acceptance design; no edits or provider calls.
- OpenCode: exact `opencode/deepseek-v4.1-flash-free` route passed a live text-plus-exact-file probe. It works in Charlie-owned isolated scratch with explicit subprocess cwd/CLI `--dir`; proposals are independently inspected before integration. Reported cost zero is a CLI observation, not a billing guarantee. No credentials or private raw service logs are supplied.
- Source reviews precede expensive consuming runs; any source correction invalidates affected prior evidence. Commit each accepted bounded slice locally; no push/merge/deployment. Retain failures and uncertainty in the execution handoff.
