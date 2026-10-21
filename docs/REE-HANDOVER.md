# REE handover — inspection and AI-assisted reconstruction

Start the next session with [REE-NEXT-SESSION.md](REE-NEXT-SESSION.md). The native
implementation, tests, public qualification helpers, roadmap and original plan
are saved together in the containing local checkpoint commit. Resolve its exact
ID with `git log -1 -- docs/REE-NEXT-SESSION.md`; do not confuse parent `0e2e72e`
with this new native checkpoint. No push or merge was authorized.

## Verified native increment — authored x64 fixture; full upstream parity OPEN

User scope is exclusively REE. Continue in
`C:/Users/pc/Documents/projects/ghost-reverse-engineering`, branch
`feat/reverse-engineering-engine`, accepted parent `0e2e72e`. The completed native
source snapshot is preserved in this local checkpoint. Preserve unrelated
`agents-checklist.md`, both pre-existing stashes and all ignored evidence. Do not
modify Factory/Research worktrees or commit/push/merge without new authorization.

Target: full original REA parity, not only JavaScript. Read
`.hermes/plans/ree-full-parity.md` and `tasks/ree/PARITY-ROADMAP.md`. Installed
6.4.0 has 170 tool contracts, 127 primary CLI commands, one alias and 53 MCP-only
contracts; the research-source surface and newly observed upstream HEAD differ.
Do not count catalogue availability or a passthrough as working parity.

### Implemented and verified on the frozen source snapshot

- Separate `ghost-ree-native` library/operator: fixed Function and Instructions
  queries, explicit Ghidra 12.1.4/JDK roots, separate engine/loopback permission,
  native x86/x64 PE scope, streamed bounded capture, retained failure manifests,
  request/tool/input binding and unchanged-target checks. No target launch, model,
  snapshot, annotation, fallback or generic command passthrough.
- Shared `artifact::checked_path` is reused through crate-only visibility. Its
  recorded upstream impact is LOW, one indexed caller/no indexed flows. Native
  symbols are unindexed (UNKNOWN graph coverage), not cleared risk.
- Contract, authorization, unsupported-input, capture-failure/overflow/deadline and
  evidence-collision tests; scripted provider cases do not qualify Ghidra.
- Independent authored C DLL/GNU symbol/instruction/call oracle and a repeatable
  `scripts/verify_ree_native.py` qualifier. The qualifier requires a current Cargo
  JSON build receipt, verifies retained upstream semantic Evidence IDs separately,
  compares actual Ghidra results with GNU facts and retains failed controls.

### Completed evidence and historical diagnostics

Evidence root: `.agent-work/ree/native-parity-dev/`.

- `provision-v1.json`: official Ghidra/JDK archives passed pinned SHA-256 before
  extraction; parent independently recomputed both archive hashes and executed
  portable Java `--version` successfully. Tools are below ignored
  `.agent-work/ree/native-tools-v1/`; no global Java/configuration was changed.
- Five Python oracle-guard tests passed. GNU fixture compile/disassembly passed in
  `fixture-oracle-v2`: scale at `0x180001000` (10 instructions), score at
  `0x180001015` (18 instructions), with the independently checked direct call.
  These are not Ghidra or behavioral-equivalence acceptance.
- `engine-readiness-v1/stdout.json`: actual pinned REA installation discovery
  returned available Ghidra 12.1.4, Java 21.0.12.1 and true Windows native
  authority, with no failed checks. This is readiness, not target-analysis proof.
- Initial diagnostic `native-contract-red-v1`: six passed/two failed, exposing
  explicit-null native-fact rejection and incorrect null Function-dossier
  pseudocode admission. Corrections follow the exact installed upstream schema.
  Its source inventory drifted as additive Python helpers were created; preserve
  it as diagnostic RED, not source-bound acceptance.
- The v1 consuming queue failed compilation after splitting the native shape
  module: the parent removed an import still needed by envelope parameter checks.
  The import is restored; preserve v1 as a failed compile, not a test verdict.
- The v2 queue passed eight evidence contracts, then exposed two new test-fixture
  mistakes: timeout/overflow tests expected published complete streams, while
  `ghost-process::output_to_files` deliberately retains `.partial` files on failed
  capture. Tests now require the partial files and absence of complete destinations;
  the shared process implementation was not changed or weakened.
- The v3 queue passed its 17 focused tests, strict REE Clippy and build on the
  prereview source. It was stopped for review corrections before any native live
  qualification was accepted. The live receipt is absent; do not call its interrupted
  startup a completed Ghidra result. These source snapshots are now historical.
- Review returned NEEDS_REVISION: executable-path-only build qualification,
  target/tool hard-link aliasing, contradictory body metadata/stripped uncertainty,
  and an address-only instruction oracle. It also required a typed missing-procedure
  refusal rather than accepting any failed fourth invocation.
- Corrections implemented: immediate build-time executable SHA-256 plus Cargo
  package/source/non-test-profile checks; Windows volume/file-index identity checks
  (reusing windows-sys 0.61.2), body range/count/span/entry consistency and required
  Ghidra uncertainty, documented mnemonic/direct-call-target oracle comparisons,
  and a specific structured missing-procedure control. All 20 native Python guards
  passed, including invented-mnemonic and changed-call-target negatives. Other
  instruction operands and general behavioral equivalence remain unqualified.
- Rust `native-review-diagnostic-v1.json`/`.log` passed 13 tests (two real file-identity
  regressions and 11 evidence/body checks). Source inventory, actual named case
  count and log SHA-256 were reconciled against current source: 232 inventoried files.
- Completed consuming queue: `python -u .agent-work/ree/native-parity-dev/preflight.py v4 --live`,
  handle `proc_6279ed4e57d1`; receipts `preflight-v4.json` and its named stage receipts.
  This runs all native targets plus library tests, strict all-target REE Clippy,
  fresh byte-bound native build, then the actual Ghidra qualifier in `native-live-v4`.
  Its current-source native gate passed 22 tests (2 library, 11 evidence/body,
  5 failure/capture and 4 operator tests); named cases, totals, source inventories
  and log digests were reconciled. Strict all-target REE Clippy and the fresh
  native build passed. The build-time executable hash was read back successfully;
  `cli-smoke-v4/receipt.json` also records help/version success with System32-only
  PATH. The real Ghidra qualifier completed successfully; see the readback below.
  The full Python consuming suite completed: 391 passed, zero failures or skips,
  with JUnit case enumeration and log digest reconciled in
  `python-consuming-v4.{json,log,xml}`. Read-only correction review found no actionable
  remaining code blocker. Full consuming Rust package regressions passed 151 tests,
  receipt/log `native-package-consuming-v4.{json,log}`. The 22 native tests are a
  subset of those 151, not an additional count. These are REE package results,
  not a new full-workspace Rust result. Changed Rust formatting, Python Ruff F checks
  and Git whitespace checks also passed.
- Actual Ghidra 12.1.4 qualification passed in
  `.agent-work/ree/native-live-v4/qualification.json`, SHA-256
  `8d3d44ad749d25ffaff3162a620cb66b08cfd539668ff42e9fa8a7477c3fc313`.
  Independently reread all three saved records and reran GNU oracle comparisons:
  Function dossier for `ghost_score`, Instructions for `ghost_scale` and for
  `ghost_score`. Addresses, normalized mnemonics, direct CALL targets, body ranges
  and byte counts agreed; evidence tampering and the exact structured unknown
  procedure were rejected. Target execution was not requested. Retained-record,
  source and build-byte binding passed in `native-live-readback-v4.json`.
  This qualifies the authored x64 Windows DLL, not arbitrary third-party files,
  32-bit native analysis, other formats/hosts, general operand/behavioral equivalence,
  publisher authenticity, hostile-code isolation or resumable native sessions.
- Combined final audit passed: `native-final-audit-v4.json`, generated by
  `python .agent-work/ree/native-parity-dev/final_audit.py v4`. It reconciles all
  four source/log-bound Rust stages, actual named test counts, the 391 JUnit Python
  cases, live record hashes, rederived GNU facts, semantic authentication, the exact
  missing-procedure refusal and the actual semantic-ID tamper rejection (not merely
  a nonzero exit). It also rechecks the build-time executable bytes and unchanged
  accepted parent. This accepts this bounded source snapshot, not full REA parity.
- Any new source correction requires a NEW consuming label and fresh readback.
  Root-package command-local `strip="debuginfo"` is now used in addition to `debug=0`
  to reduce disk use, retaining debug assertions/overflow checks and the existing
  dependency cache. No global profile, source, evidence or other project's cache was
  removed. Record these exact flags in each new receipt.
- No old native build receipt qualifies corrected source: the new validator requires
  `built_executables` captured immediately after Cargo exits, not a later binary
  hash beside a historical build. The completed v4 chain supplies this binding;
  preserve old failures and do not substitute their binaries or receipts.

Next pickup: overview/procedure discovery so an unfamiliar binary can be explored
without already knowing a function selector, then explicit xref/byte/call-target
queries and bounded graph traversal. Keep the existing Function/Instructions
permission and evidence contracts compatible. After that, continue the MCP lifecycle
and remaining platform roadmap; no full-parity claim follows from this fixture.
The user authorized committing the completed work for handoff. No push, merge or
Factory/Research change is included. Local engines, build outputs, raw receipts and
one-off verification supervisors remain ignored local evidence, not commit content.
The historical `final_audit.py v4` is create-only and asserts its original parent;
do not rerun it after this commit. Reconcile its saved source hashes and build-byte
binding, and verify the recorded parent is an ancestor of the checkpoint instead.
The historical platform section below is not current native proof.

## Historical accepted expansion — beyond JavaScript

Continue in `C:/Users/pc/Documents/projects/ghost-reverse-engineering` on
`feat/reverse-engineering-engine`, based on local checkpoint `f6bcfae`.
Preserve other worktrees, both existing stashes, ignored receipts and the unrelated
untracked `agents-checklist.md`. No push, merge or release is part of this work.

The additive `ghost-ree-artifact` library/standalone operator now supplies four fixed
static profiles: artifact/package inventory, managed PE/CLI identity, managed members
and Windows PE resources. It reuses pinned REA 6.4.0 and `ghost-process`; it does not
change the shared runner, JavaScript static authority, runtime handoff, builder or
server/API routes. Commands, effects, limits and platform tracks are documented in
[REE-PLATFORM-EXPANSION.md](REE-PLATFORM-EXPANSION.md).

This is the first **non-JavaScript static inspection** increment, not full REA parity,
all-system reconstruction, native decompilation or new runtime equivalence. The new
reports explicitly deny runtime verification and reconstruction authorization. Broader
Windows/Linux/macOS/browser/mobile/firmware work remains individually gated.

Current-source gates passed: **464 Rust tests**, **371 Python tests**, strict REE
Clippy, changed-Rust formatting and Python Ruff `F` checks. All **six** live static
records passed in `.agent-work/ree/platform-live-003/qualification.json` (SHA-256
`7462e60e72ce92d148d6b2252db00df7dd5c904d055f84f6d957709b17284f44`).
The C# fixture retained assembly version `1.2.3.4` and independently bound `Clamp`/
`Describe` method bytes; each authored PE exposed one checked resource; the ZIP
contained exactly the three authored files plus its root. Inputs, sources, tools and
provider remained unchanged. This does not qualify actual third-party applications.

Final gate/source/log bindings: `.agent-work/ree/platform-dev/final-gates.json`.
Final saved-record rederivation and current-source/review reconciliation passed in
`final-audit.json`; the additive implementation and this handover are saved together
in the local commit following `f6bcfae` (use `git log -1` for the actual ID).
Independent follow-up passed in `review-followup.json`; the initial rejection remains
in `review-final.json`. Preserve incomplete `platform-live-001`; prereview
`platform-live-002` is historical, not final acceptance after the projection repair.
No new target runtime behavior or reconstruction was tested in this increment.

Next: qualify deeper native procedure/call analysis with explicit existing tool
versions/effect permissions and independent authored facts, then separate ELF/Mach-O,
browser and mobile tracks. Do not infer application behavior from headers/resources,
run suggested probes automatically, or route these records into the JS-only builder
contract as if they already supplied approved behavioral requirements.

## Previous checkpoint — approved runtime-example handoff

### Repository and save-point

- Continue in `C:/Users/pc/Documents/projects/ghost-reverse-engineering`, branch
  `feat/reverse-engineering-engine`; remote is `danny-dis/ghost-factory`.
- The commit containing this entry follows `4b9bd25`. It saves the completed additive
  Python runtime handoff, qualifier, tests and documentation. Use `git log -1` for its ID.
- No push, merge or release is authorized. Preserve both existing stashes, ignored
  `.agent-work/ree` evidence and other worktrees. Do not move this work to the separate
  `ghost-factory` main worktree. Verify actual status on entry rather than trusting a summary.

### What is now usable

**Yes, the narrow feature is usable through operator command-line tools for trusted
local JavaScript CLIs named `main.cjs`, taking one JSON argument. It is not a one-click
UI workflow or an arbitrary-program reconstruction service.**

Ghost can record selected inputs without supplied answers, retain exact behavior,
propose requirements for those inputs, require a separate operator selection/approval,
export those selected examples into the existing Factory builder interface, then
independently check a candidate against the retained outputs and exit codes.

New entry points are `scripts/ree_runtime_handoff.py` (`template`, `export`, `verify`,
`compare`) and `scripts/verify_ree_runtime_handoff.py` (repeatable local fixture qualifier).
Full commands, approval fields, disclosure controls and output requirements are in
[REE-RUNTIME-HANDOFF.md](REE-RUNTIME-HANDOFF.md). Original observation commands remain in
[REE-BEHAVIOR-DISCOVERY.md](REE-BEHAVIOR-DISCOVERY.md).

The template selects nothing, names no approving operator and disables disclosure.
An operator must review and complete it separately, pin its exact bytes, and explicitly
approve export. External-model use additionally requires a disclosure-approved declaration
and invocation permission. No helper in this lane calls a model by itself. Approval is a
local declaration, not authenticated human identity or signed execution evidence.

### How the Factory connects

1. **Inspect source, where supported:** the existing REA adapter produces saved static
   findings, relationships and explicit unknowns through the existing CLI/API integration.
2. **Observe behavior separately:** `ghost-ree-observe` uses the existing owned-process
   runner to capture exact stdout, stderr and exit status twice for each selected public input.
3. **Propose, do not approve:** `ree_behavior_proposals.py` rereads pinned captures and
   proposes only stable exact-input behavior. Other behavior remains unknown.
4. **Operator approval bridge:** `ree_runtime_handoff.py` validates a separate pinned
   selection/approval and emits a normal Factory markdown spec containing selected data only.
   Runtime records are never disguised as REA static evidence.
5. **Existing Factory builder:** `ghost run --spec ...` creates its candidate worktree and
   invokes the configured worker. Existing AI custom-worker integration is separate; this
   newly connected runtime path was qualified with an explicitly scripted worker.
6. **Independent checking:** the runtime comparator reuses the Rust observer to run the
   candidate and checks BOTH repeats against frozen exact outputs and exit codes. Builder
   prose or a successful worker exit is not an acceptance verdict.
7. **Saved evidence:** existing typed builder logs plus separate approval/handoff/observation/
   comparison receipts preserve what was requested, executed and accepted. This runtime
   lane is operator/script driven; it does not add server endpoints or UI orchestration.

The earlier **static inspection -> authored approved contract -> real AI builder ->
protected holdout checker** path remains available and separately qualified. The new
**runtime observations -> selected approved examples -> builder -> exact checker** path
now works locally. These are connected building blocks, not proof of automatic semantic
understanding or one fully autonomous end-to-end reverse-engineering system.

### Verification and exact evidence

- Final full Python suite: **350 tests and 393 subtests passed**; source inventories
  were unchanged during the run. Receipt/log: `.agent-work/ree/runtime-handoff-dev/`
  `python-final-full.json` and `python-final-full.log`.
- New focused guards: **34 tests and 16 subtests passed**. A deliberately dropped final
  candidate-evidence reread was caught by the late-corruption test.
- Fresh real local qualification **passed**: `.agent-work/ree/runtime-handoff-live-002/qualification.json`,
  SHA-256 `9656b60571fd12ece5218903135fa2c45cffb39cf503c818ff07f42f05f1ca07`.
  **Eight public examples, 48 target executions**: original and correct/wrong candidates,
  each observed twice per input. Correct candidate matched all eight; an extra-space
  candidate was rejected on all eight despite identical parsed JSON values.
- The scripted worker constructed a finite lookup from the actual selected examples
  received in its normalized Factory prompt. It did not read the original implementation
  and was **not an LLM**. A lookup legitimately passing public examples proves wiring,
  not unseen-input correctness or an inferred algorithm. No holdout was disclosed.
- Example retained behavior: ranges `[2,5]` and `[4,7]` produced merged `[2,7]`, coverage `5`.
- Source-bound independent follow-up review passed after narrowing an unsupported
  Git-history claim. The qualifier now explicitly says Git history was not reconciled.
  Review: `.agent-work/ree/runtime-handoff-dev/review-final.json`; earlier finding is
  preserved in `review-initial.json`. Optional suggestions are not new tested guarantees.
- Final independent read-back reconciled helper/source/build/binary hashes, typed builder
  log, worker request/candidate, originals/protected records and all exact comparison captures:
  `.agent-work/ree/runtime-handoff-dev/final-gates.json`, produced by `final_gates.py`.
- CLI/server and observer were built with controlled locked/offline Cargo receipts.
  No Rust/Cargo source changed. The earlier **444 Rust tests** and strict Rust lint/format
  gates remain historical results, **not a fresh Rust test/lint run for this Python slice**.
- Initial full regression had four existing five-second Node-launch subtest timeouts;
  the final serial full rerun passed without weakening deadlines. `live-001` also remains
  failed after a 30-second owned-subprocess deadline on the wrong candidate. The same
  nested input outside the guard with the same Node/SystemRoot-only environment completed
  in 1.453 seconds; this does not establish the cause or a guard defect. Preserve failures.
- Real qualification here uses exit-zero JSON examples. Nonzero/stderr/unstable candidate
  comparison is covered by synthetic guard tests, not an additional real fixture claim.
- Final staged GitNexus scope detection reported HIGH aggregate impact across the nine
  changed Python/test/documentation files and new runtime-handoff flows. No Rust builder,
  shared process-runner or scheduler source changed; this is not release/merge approval.
- No external model or REA call was made by this runtime-handoff qualifier. No measured
  speedup, hostile-code isolation, general equivalence or production release is claimed.

### What is left, in recommended order

1. **Qualify this newly connected runtime contract with a real AI worker** after explicit
   disclosure permission for the selected public fixture. Bind the actual prompt, model
   trace and final candidate bytes; preserve this scripted qualification as separate evidence.
2. **Recover from an AI's own failed first implementation:** bounded safe feedback/repair/
   recheck without exposing protected answers. Seeded repair alone did not prove this.
3. **Discover beyond supplied examples:** select useful probes automatically and infer
   general rules, keeping hypotheses separate from facts; add unseen protected checks.
4. **Broaden program families independently:** browser/native/managed/mobile/firmware;
   Android currently has pinned procedures/helpers, not real APK/device qualification.
5. **Strengthen safety/recovery:** hostile-code isolation, stronger authentication of findings,
   independent descendant-exit proof, crash/power-loss tests and resumed investigations.
6. **Operator usability and maintenance:** optional runtime-lane API/UI orchestration,
   real nonzero/stderr comparison fixtures, bounded handoff-output enumeration, portable
   fixture-seed setup, matched-input performance benchmarks and safe upstream upgrades.

Before continuing, load `ghost-ree-dev`, check branch/status, read this entry plus the
lane docs/task list, and run GitNexus upstream impact before existing-symbol edits.
Keep Cargo and subprocess-heavy stages serial on this host, use `CARGO_BUILD_JOBS=1`
and explicit `GHOST_REE_TEST_NODE=C:/Users/pc/bin/node.exe`. The real qualifier requires
a current source-bound build receipt, a fresh ignored output directory, trusted-local
execution and separately allowed synthetic fixture approval; it does not approve real
user records. `runtime-handoff-build-20261017-045052/build.json` is the recorded build
receipt, not an automatically valid receipt after future Rust changes.

All sections below are historical checkpoints; their old pending/clean/current statements
must not override this entry or a fresh Git/evidence check.

## Historical next-session entry — after ddeb6ea

### Where to continue

- Worktree: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`.
- Branch: `feat/reverse-engineering-engine`.
- Completed implementation commits: `8723af1` (AI inventory reconstruction), `5259c16`
  (authored interval repair/holdouts), `ddeb6ea` (finite runtime behavior proposals).
- Implementation was committed and the worktree was clean when this handover was prepared.
  This handover-only follow-up does not change tested code. Verify actual Git state on entry.
- No push or merge has been performed for this handover. Preserve both existing stashes,
  ignored `.agent-work/ree` evidence and all other worktrees. In particular, do not switch to
  or modify the separate `ghost-factory` main worktree to continue this branch.
- No implementation, review or live-test gate is pending for the completed finite slice.
  Broader roadmap items below are intentionally unfinished, not leftover running jobs.

### What is delivered, in plain English

1. **Inspect selected JavaScript projects:** real pinned REA inspection through Ghost's CLI/API,
   saved evidence, bounded summaries, feature/relationship tracing and explicit unknowns.
   Cancellation and reading completed/cancelled records after restart were exercised.
   Restart read-back is not resuming an interrupted investigation. Large saved output was
   verified at 10,052,908 bytes; the corresponding analysis was partial, not complete.
2. **Build from written requirements:** a real AI built an inventory example and passed all
   30 protected checks. The independent checker also rejected a wrong candidate on 29 checks.
3. **Repair a supplied broken example:** Muse Spark and Space Bunny each repaired the interval
   program in one attempt and passed all 36 checks; 35 inputs were withheld, including 24
   designated holdouts. The broken seed failed 34 checks. This was not recovery from an AI's
   own failed first implementation. Additional exact-output/invalid-JSON/argv checks passed.
4. **Record behavior without supplied answers:** eight public input-only probes produced eight
   unapproved exact-input proposals. Twenty actual target executions included changing-output
   and exit-code-7 cases; altered saved output was rejected. These proposals are not yet
   connected to approval or the AI builder and do not infer a general algorithm.
5. **Android preparation only:** a pinned upstream procedure/helper pack is present. Archive
   helper tests are not real APK, device, Android-provider or mobile reconstruction proof.

Latest code regression evidence is **444 Rust tests, 316 Python tests and 377 subtests passing**,
strict REE all-target Clippy, scoped formatting and independent source-bound Rust/Python reviews.
These are the recorded implementation gates, not freshly rerun tests for this documentation edit.
The source/capture/review reconciliation is `.agent-work/ree/observation-dev/commit-gates.json`;
actual finite discovery acceptance is `.agent-work/ree/behavior-live-001/qualification.json`.
Prior REA/AI live receipts remain separate historical qualifications; the new lane calls neither.

### What remains and recommended order

1. **Connect observed examples to a separately approved build contract.** Recommended next
   bounded slice: retain the exact runtime evidence/proposal bindings, require explicit operator
   approval and disclosure permission, then reuse the existing builder/protected comparison path.
   Do not relabel runtime records as REA static evidence, auto-approve proposals, expose holdouts,
   or claim that matching the public examples proves general equivalence.
2. **Recover from the AI's own mistakes.** Prove a capped diagnose/repair/recheck loop after an
   actual failed first candidate, without leaking protected answers into feedback.
3. **Discover more than examples.** Choose useful probes automatically, test unfamiliar programs
   and infer general rules while keeping observations, hypotheses and unknowns distinct.
4. **Broaden supported programs separately.** Browser apps, native executables, managed code,
   real Android/mobile and firmware each need their own implementation and actual qualification.
5. **Stronger guarantees.** Hostile-program isolation, stronger semantic/execution authentication,
   independent descendant cleanup, crash/power-loss testing and resumable investigations remain open.
6. **Performance and maintenance.** Timings/approximate memory are recorded, but no measured
   speedup is established. Matched-input benchmarks, safe upstream upgrades and selective REA
   replacements with independent evaluation/rollback remain future work. Reuse REA first.

Before coding, load `ghost-ree-dev`, read `tasks/ree/todo.md` and the relevant lane documentation,
check repository/branch/status, and run GitNexus upstream impact for existing-symbol edits.
Use one serial Cargo queue with `CARGO_BUILD_JOBS=1`; provision the explicit test Node via
`GHOST_REE_TEST_NODE` where needed. Read `REE-BEHAVIOR-DISCOVERY.md`, `REE-AI-RECONSTRUCTION.md`
and `REE-AI-EXPANSION.md` for commands, evidence boundaries and optional review follow-ups.
New qualification runs need fresh ignored output directories; preserve failed records.
GitNexus incremental indexing encountered inconsistent `file_fts`; the supported `analyze
--repair-fts` followed by `analyze --force --index-only --workers 1 --name ghost-ree` repaired it.
The final implementation change scan reported high aggregate scope (17 files, 193 symbols,
11 execution flows); this is not merge/release approval.

The detailed sections below retain prior checkpoints. Their older pending/WIP statements are
historical and must not override this entry point or the latest qualified section.

## Qualified finite behavioral discovery — continuation from 5259c16

This checkpoint adds a separate original-only trusted-local JavaScript observation lane:
`ghost-ree-observe`, `scripts/ree_behavior_proposals.py` and
`scripts/verify_ree_behavior_discovery.py`. Input-only public probes supply no expected answers.
Repeated retained executions yield unapproved exact-input proposals, not general inferred rules.
No REA provider, external model, approval or builder is invoked by this lane.

Actual qualification passed at `.agent-work/ree/behavior-live-001/qualification.json`:
eight public probes, eight proposals and twenty target executions including changing-output and
nonzero-exit fixtures. Changing output yielded no fixed proposals; exit code 7 was preserved;
altered raw captures were rejected. All accepted evidence, sources, helpers, runtime and built
observer identities were reconciled before acceptance.

Current-source regression gates passed: **444 Rust tests**, zero failed/ignored;
**316 Python tests and 377 subtests**; strict REE all-target Clippy and scoped formatting.
Independent source-bound Rust and final Python reviews found no remaining scoped blockers.
Earlier identity-binding, final-evidence-recheck and Windows UTF-8 output findings were repaired
and regression-tested. Evidence is under `.agent-work/ree/observation-dev/`; `commit-gates.json`
checks current build/review identities and retained live results before the local commit.

Existing authored AI repair examples remain separate. Automatic probe selection, general-rule
inference, separately approved runtime-backed builder handoff, recovery from the AI's own failed
first candidate, broader program families, hostile-code isolation, stronger authentication and
crash/power-loss guarantees remain open. No measured speedup is claimed. See
[REE-BEHAVIOR-DISCOVERY.md](REE-BEHAVIOR-DISCOVERY.md) for commands, boundaries and optional follow-ups.

This checkpoint saves completed local work only. Existing stashes, ignored evidence and other
worktrees are preserved; no push or merge is authorized. Sections below are historical checkpoints.

## Qualified authored expansion — continuation from 8723af1

The current continuation from `8723af1` adds the interval-union/query fixture, explicit one-attempt
repair from a deliberately faulty seed, type-sensitive persisted metadata, Windows environment
failure regressions, complete pre-model seed binding and a stricter read/write-only tool policy.
No Rust/Cargo source, server/API routing, upstream installation or other worktree is changed.

Final source-bound live/regression gates passed at `.agent-work/ree/ai-expansion-8723af1/gates-002/`.
Space Bunny and Muse Spark each repaired the faulty interval program in one attempt and passed all
36 cases (35 inputs withheld, including 24 labelled holdouts); the seed failed 34. The default inventory
run passed 30 cases and rejected the wrong candidate on 29. Separate exact-output/argv/invalid-JSON
checks passed 92 original/candidate executions for each interval run.

The full Python suite passed **298 tests and 339 subtests**. Independent full review plus final narrow
follow-up passed; prior suggestions were fixed and the follow-up had no remaining findings. Final
read-back (`final-audit.json`) verified 55 frozen inputs, 14 reviewed-file hashes, exact model output/
candidate bindings, comparison receipts, unchanged original/protected files and the existing source-bound
CLI build. Historical 434-test Rust verification remains relevant; Rust was not changed or freshly tested.

Space Bunny's earlier `glob` run remains rejected; final permission controls were tightened, not acceptance
relaxed. The earlier successful Muse runs predate that final hardening and are not final-source receipts.
The accepted interval model calls took 64.828/122.297 seconds, reported $0.00 each, and sampled
627.1/669.8 MiB summed process-tree RSS. These are observations, not exact peaks or measured speedups.

The commit containing this update saves completed local work only; no push or merge is authorized.
The commit read-back is retained separately under the expansion evidence root as `commit-result.json`.
Recovery from a model's own failed first implementation, automatic requirement derivation, broader
program families, real Android testing, hostile-code confinement and maintenance/optimization remain open.
See [REE-AI-EXPANSION.md](REE-AI-EXPANSION.md) for scope, exact counts, failed-run explanations and remaining gates.

The earlier sections below are historical checkpoints, not new qualification for modified scripts.

## Previous inventory checkpoint — 8723af1 / 2026-10-16

This checkpoint extends `e79b227` with a qualified **authored JavaScript inventory example built by a real AI model**. It does not enable arbitrary-program recreation, automatic requirement derivation or a native OpenCode runtime adapter. The existing Ghost custom-worker path is reused; Rust/Cargo inputs and the source-bound CLI/server build remain unchanged.

- Entry points: `scripts/verify_ree_ai_reconstruction.py`, `scripts/ree_ai_worker.py` and independent `scripts/ree_ai_qualification.py`; usage/limits: [REE-AI-RECONSTRUCTION.md](REE-AI-RECONSTRUCTION.md).
- Final current-source real run passed: `.agent-work/ree/ai-continuation/commit-final/live-004/qualification.json`. Actual REA inspection and read-back -> authored approved inventory contract -> free Muse Spark builder -> protected comparisons. Both original and AI candidate matched all **30** authored expectations; the wrong candidate was rejected on **29**. Original/protected inventories stayed unchanged. Exact model streams/request/report and last-write candidate bytes were independently bound and rechecked.
- The contract was explicitly authored. REA's selected source-module observation binds location/identity, not those behavioral requirements. The model was not supplied the original implementation or protected expected outputs. Finite parsed-JSON scenarios do not qualify malformed-JSON/wrong-argv invocation clauses or general equivalence.
- Final full Python regression: **230 tests and 305 subtests passed**, exit 0, `commit-final/final-python.stdout`. Focused final new tests separately passed **17 tests and 103 subtests**. The historical **434 Rust tests** remain the Rust checkpoint, not a fresh run; there were no Rust/Cargo source changes.
- Independent full follow-up review passed at its recorded source hashes; a subsequent narrow Windows-environment follow-up also passed and is copied to `commit-final/final-review.json`. Prior blocking review findings were repaired and regression-tested. Low-priority type-sensitive persisted-receipt metadata equality and extra environment failure/exclusion tests remain documented maintenance suggestions; no scoped acceptance bypass was demonstrated.
- Retained `live-001` failed an obligation-ID mismatch; `live-002` passed before final guard edits. `live-003` failed the unchanged allowed-file check because PowerShell created `Microsoft/Windows/PowerShell/ModuleAnalysisCache` relative to cwd without LOCALAPPDATA. Its exact trace records no model write of that directory. The repair moves Windows app-data, temporary and module-cache paths into owned runtime storage; an actual native PowerShell probe exited 0 with an empty candidate. Failed records are preserved, not relabelled passing.
- Final measured model invocation: **124.203 seconds**, **$0.00 reported cost**, **690,176,000 bytes (658.2 MiB) sampled summed process-tree RSS**. This is approximate sampled RSS, not exact peak/total host memory or a measured speedup. Full stage timings are in the accepted receipt.
- Gate/index/commit identity receipts live below `.agent-work/ree/ai-continuation/commit-final/`: `commit-gates.json`, `commit-impact.json`, `commit-candidate.json` and `commit-result.json`. These are local ignored receipts, not signed supply-chain/model attestations. The requested commit is local only; no push or merge is authorized. Existing stashes, other worktrees and prior evidence remain preserved.

Broader browser/native/managed/mobile/firmware workflows, real APK/device qualification, hostile-code confinement, complete semantic authentication, power-loss guarantees, general reconstruction and representative optimization/upstream-maintenance gates remain unfinished. See `tasks/ree/todo.md`.

## Previous qualified worktree status — e79b227 / 2026-10-16

- Worktree: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`; branch `feat/reverse-engineering-engine`, parent implementation checkpoint `1fbe0e4`.
- Rust/Cargo inputs and CLI/server binaries remain bound to `.agent-work/ree/resume-20261015-221424/commit-build.json` (132 source/configuration inputs). No Rust/Cargo changes were required for the qualification repairs. The checkpoint's 434 Rust-test result is retained historical verification, not a freshly rerun test count for Python-only work.
- The commit containing this handover saves the completed Android knowledge/helper integration, Python qualification tools/tests and documentation after their recorded verification. The broader unfinished capabilities below are not included as completed work. No push or merge is authorized; existing stashes, ignored evidence and other worktrees remain preserved.
- Detailed verified facts, failed-attempt explanations, authority limits and receipts: [REE-QUALIFICATION-2026-10-16.md](REE-QUALIFICATION-2026-10-16.md). This current section supersedes the historical checkpoint/WIP sections below.

### Real runs already completed

- Initial expanded CLI: all five workflow commands ran against actual pinned REA; a positive parameter-seeded semantic trace traversed 3 nodes/2 relations while retaining one unknown. The large output captured 10,052,890 exact bytes. Its provider graph was partial (152 source modules from 161 authored JS files); the original all-161 assertion remains a retained failed qualifier, not a passed completeness claim. Separate scoped reconciliation verified exact retention/read-back and honest partial coverage.
- Initial HTTP completion, cancellation and restart checks passed. A later separate run observed an actual owned Node application-analysis process before cancellation and verified the cancelled typed result after restart. These are not resumed investigations or independently verified all-descendant cleanup.
- Actual inspection -> authored approved contract -> scripted Factory worker -> protected comparison passed four JSON-output scenarios for the correct candidate and rejected the wrong candidate. The static source-module observation proves file identity/location, not the authored sum contract or independently authenticated human approval. This is not LLM reconstruction or general equivalence.
- Android integration: pinned upstream skill subtree plus MIT license, 126 files / 2,101,629 bytes, passive integrity/PATH status, project wrapper and a small reviewed archive-helper smoke test. The ZIP fixtures are not installable APKs. Mobile-provider/native CLI/HTTP Android execution remains unqualified. See [REE-ANDROID.md](REE-ANDROID.md).

### Review-gap repairs and canonical qualification

New repeatable entry points are `scripts/verify_ree_cli.py`, `scripts/verify_ree_http.py` and `scripts/verify_ree_reconstruction.py`. They require explicit `--build-receipt`, `--node`, `--rea` and a **fresh** `--output` below an existing `.agent-work/ree` parent. Use the verified test interpreter; do not implicitly install/change runtime or provider.

Evidence root for this repair run: `.agent-work/ree/review-fixes-20261016-092044/`.

- Fixed the unsafe-path test to intercept `Path.open`, not the unused `read_bytes` route. A premature vendor-read mutant survived the old test; the corrected test catches it on every unsafe path and passes against the actual reader.
- Added typed builder-log acceptance and exact log hashing; exit code 0 alone is insufficient. The canonical reconstruction tool also adds explicit valid-boundary/rejection checks against the actual built candidate, with Node heap and minimal environment, retaining exact streams and program hashes.
- The canonical HTTP real run **passed** and retained **1,687 response bodies / 406,369 bytes**, with bound method/path/request/status metadata and no bearer headers. Both completed/cancelled GET bodies had matching raw body hashes across restart, as well as whole-JSON and CLI/artifact equality. Active cancellation recorded the owned `analyze-javascript-application` process. Receipt: `http/qualification.json` and `http/http/index.jsonl`.
- Canonical CLI and reconstruction reruns **passed**: `final/qualification-stages.json`, `final/cli/qualification.json`, `final/reconstruction/qualification.json`. Fresh large capture is 10,052,908 bytes, still honestly partial (152/161 source modules). Returned workflow identity/parent/query binding is now checked for every workflow.
- The actual builder ended with typed test/terminal `pass`, bound to its exact log digest and job/worktree. Correct/wrong protected comparisons behaved as expected. All 13 added boundary/rejection cases matched on both original and built candidate (26 executions); originals and protected evaluator/evidence stayed unchanged. This does not establish general equivalence.
- Final Python regression: **213 tests and 202 subtests passed**. Independent CLI/builder follow-ups and HTTP source/evidence review passed at their recorded current-source hashes. The first repair-run CLI attempt was deliberately interrupted to address review findings; its evidence remains distinct from the passing fresh run. See the detailed execution record and `final-audit.json` for final reconciliation.
- Canonical tools do not promote partial provider coverage or unknown export shapes to complete/equivalent, and do not claim full pagination or automatic requirement derivation. Originals, approval/evaluator files and previous failed attempts remain preserved.

### Still outside the qualified scope

Broader browser/native/managed/mobile/firmware profiles, real authorized APK/device qualification, hostile-code sandboxing, complete semantic authentication, power-loss guarantees, general AI reconstruction, full REA parity, upstream upgrade automation and governed internalization remain unqualified. No measured speedup or reduced peak-RSS claim is made. Android tools not found on PATH are not thereby proven absent elsewhere on the host.

## Historical checkpoint scope — 1fbe0e4

The commit containing this update saves the implemented and independently reviewed integration on `feat/reverse-engineering-engine`, following library checkpoint `55e1fee`. It is a **tested implementation checkpoint**, not acceptance of the complete real-provider workflow, a release, or full REA parity. No push or merge is authorized.

### Saved implementation

- Server-owned, opt-in trusted-local static inspection admission and scheduler/engine routing. Inspection results remain distinct from builder verdicts through success, failure, cancellation and interrupted/unresolved records.
- Admission checks the actual prospective `.ghost/runs` ancestry without writes, including Windows `.GHOST` cases. Builder parsing explicitly rejects inspection jobs even with otherwise valid builder input.
- Bounded derived evidence validation and admitted-request binding for feature/semantic traces, version/export comparison and views. Unknowns cannot claim complete coverage; no-match requires complete coverage but can have matched seeds when an expected sink is absent. JavaScript numeric round-trip matching uses comparison copies, rejecting lossy integers without rewriting provider evidence.
- CLI workflow, approved reconstruction-handoff and protected-comparison commands. These expose existing libraries; an exported task or passed fixed scenario is not general automatic reconstruction/equivalence.
- Local qualification guards for fresh scratch output, retained timeout diagnostics, and build-time server digest/artifact binding.
- Pre-commit lint repairs share a single test-helper module, remove now-unused test imports, box the large comparison argument variant, and use fixed-size pairs in the required-argument test. Runtime command behavior and unique test coverage are preserved.

### Verification and source identity

Receipts are local ignored files under `.agent-work/ree/resume-20261015-221424/`.

- Initial integrated run: **435 Rust tests passed**, including 59 API tests; **104 Python tests and 119 subtests passed**. Its strict Clippy failure exposed test-helper duplication, then final lint checks exposed the large CLI variant and fixed-pair test style. These were repaired, not suppressed.
- Final strict scoped Clippy: `commit-verified-clippy.log`, exit 0, `ghost-process`, `ghost-ree`, `ghost-api`, `ghost-cli` and `ghost-server`, all targets, `-D warnings`. Earlier successful confirmation is also retained in `commit-clippy-final.log`.
- Final workspace regression: `commit-verified-workspace.log`, **434 passed, zero failed/ignored**, exit 0. The count is one lower than 435 because the same helper-test instance is no longer compiled twice; no unique test was deleted. Final Python regression: `commit-python-final.log`, **104 passed and 119 subtests passed**, exit 0. The first queued Python attempt selected an interpreter without pytest and ran no tests; its actual failure remains in `commit-verified-python.log` and `commit-gates-interpreter-failure.json`. The successful retry explicitly used the verified Hermes test interpreter, without installing or changing global packages. `commit-gates.json` records the final successful stages and hashed logs.
- Independent reviews passed for inspection result preservation, derived/numeric/coverage fixes, admission/routing placement, CLI wiring and qualification guards. Complete boundary/CLI reports are `boundary-final-review.json` and `cli-final-review.json`; the final lint-only follow-up is `commit-final-lint-review.json`. Reviews do not substitute for execution qualification.
- Final controlled CLI/server build: `commit-build-final.log` and `commit-build.json`, exit 0, **132 workspace Rust/Cargo/configuration inputs** bound to actual Cargo compiler-artifact/build-finished output and both executable digests. The final candidate check validates current source/binary binding before committing. The older `build-current.json` predates the lint-only cleanup and must not be used to qualify current sources.
- Index/archive comparison and race snapshots must demonstrate the committed source matches the tested checkout, allowing only confirmed text line-ending conversion. `commit-before.json` preserves the prior HEAD, stashes and working-file hashes; `commit-candidate.json` records the explicit 35-file selection and comparison of all 228 tracked files. Final candidate identity is retained separately in `commit-candidate-final.json`.
- Refreshed GitNexus staged change detection (`commit-impact-final.txt`): **35 files, 306 symbols, 112 affected execution flows, CRITICAL aggregate scope**. The affected areas include API admission, scheduler cancellation/shutdown, Factory records, CLI reconstruction and derived workflows. This is an explicit broad-change warning, not a defect finding or merge/release approval. An inconsistent FTS search index was repaired and the index fully rebuilt before this result; the earlier low/zero-process result from the failed refresh is not accepted.

### What is still unfinished

1. Current-source real REA qualification of CLI feature/semantic traces, views, comparisons and output above the former in-memory default.
2. Authenticated real HTTP inspection completion, actual cancellation, server restart and exact durable read-back. A provider that finishes before cancellation is coordinated must be recorded as cancellation-unexercised, not a passed cancellation gate or a product defect.
3. Real inspection -> approved handoff -> existing builder -> independently protected correct/wrong candidate comparison. The prepared builder qualifier uses an authored deterministic custom worker, **not an LLM or automatic product reconstruction**.
4. Source-bound reconciliation of all live receipts and any repairs these runs require. No `run_live.py` stage has been accepted for this expansion.
5. Broader upstream profiles/full parity, hostile-code confinement, complete semantic authentication, measured peak-RSS/speedup evidence, and automatic upstream upgrade detection/testing remain outside this checkpoint. Installed REA stays pinned at 6.4.0.

Prepared local scripts remain preserved under `.agent-work/ree/`: `resume_qualify.py`, `resume_http_qualify.py`, `resume_reconstruction_qualify.py`; the session directory contains `run_live.py`. Read them before running, use fresh outputs and a current source-bound build receipt, and retain actual failures. The canonical qualification programs for the prior inspection-only surface remain under `scripts/`.

The earlier deliberate commit/working-tree split in `ghost-ree/src/lib.rs` and `workflows.rs` is **resolved by saving their full tested working versions in this checkpoint**. Do not replace them with the old library-only versions. Existing stashes and other worktrees remain outside this commit. The historical sections below describe prior states and are not current acceptance claims.

## Previous continuation history — before the integration checkpoint

The original checkpoint/WIP split below is preserved. The next continuation has made additional local edits; none is committed, pushed or merged. Session receipts are under `.agent-work/ree/resume-20261015-221424/`; `initial-state.json` pins initial source hashes, HEAD and stashes.

- Fixed inspection-specific retained results across cancellation, ordinary provider failure, late-success cancellation winners and pre-execution interruption. Builder result handling and CAS precedence are unchanged. RED: `api-red.log` (8 passed / 4 failed); GREEN: `api-green.log` (**53 API tests passed**). Independent read-only API review passed; optional additional interruption/publication-failure tests were suggested.
- Repaired derived coverage and exact admitted-query binding, including JavaScript numeric round trips without rewriting provider bytes. Precision-losing integer literals are rejected before dispatch. Semantic unknowns cannot claim complete coverage; unsupported/unavailable and partial status implications are enforced. No-match requires complete coverage, but may legitimately have matched seeds when an expected sink is absent. `review-final-green.log`: **28 tests passed** across four focused suites. Independent final follow-up review passed (`deleg_6aafd54f` transcript in the active profile's delegation cache); this is selected-contract review, not full graph authentication.
- Broader integration review (`deleg_aa114d7d`) found admission accepted targets under the actual `.ghost/runs` publication ancestry, and the builder parser accepted inspection jobs with otherwise valid builder input. `boundary-red-admission-parser.log`: **1 passed / 5 failed**, including Windows `.GHOST` present/absent-runs cases. Repairs share side-effect-free Factory placement resolution with execution and reject `InspectStatic` in `ExecutionSpec::parse`. The repair worker's green compilation was interrupted; the parent took over full verification. No green boundary/workspace claim yet.
- Fresh serialized workspace tests, strict scoped Clippy and source-bound CLI/server build are queued by `run_gates.py`. Exact stage outcomes will be recorded in `gates-current.json`; a started process is not a pass. Earlier `workspace-tests.log` stopped during CLI tests and is not accepted as a complete workspace run. Other worktrees/services must not be stopped to speed up these checks.
- `python-expansion-current.log`: **104 tests and 119 subtests passed**, exit 0, 30.09 seconds. Includes new synthetic guards for fresh ignored output placement, timeout-byte retention, and build-time server artifact/digest binding. These tests are not real-provider evidence. Earlier baseline timing failure and successful retry are retained.
- Operational qualifier audit required server build-time hashing, non-overlapping output, and timeout-log retention; these are repaired using `scripts/ree_qualification_support.py` and updated build receipts. HTTP fast-completion races are labelled cancellation-unexercised/incomplete, never passing cancellation evidence. Final follow-up review passed; an optional suggestion remains to use the timeout wrapper for CLI HTTP readback too.
- No new current-source real-provider expansion qualification is accepted yet. Next: complete Rust gates, then run the hardened CLI workflows/large-evidence, authenticated HTTP cancellation/restart, and approved handoff/builder/protected correct-vs-wrong comparison qualifiers. The builder qualifier is an authored deterministic custom worker, **not general LLM reconstruction**.

The sections below preserve the original checkpoint and its initial unfinished-state findings; the current continuation above supersedes historical failure/status statements.

## Start here

- Repository: `https://github.com/danny-dis/ghost-factory.git`.
- Worktree: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`.
- Branch: `feat/reverse-engineering-engine`.
- Previous accepted checkpoint: `55f9ac2`. The commit containing this document is an additional **local library checkpoint**, not acceptance of the whole expansion.
- User requested: commit completed work, preserve unfinished work, hand over to another session. **Do not push, merge, reset, stash, or discard WIP.**
- Other project directory `C:/Users/pc/Documents/projects/ghost-factory` is not the feature worktree.

## What this checkpoint includes

- File-backed process capture with quotas, deadlines, no overwrite, partial-output failure handling and Windows case-alias checks.
- Streaming static-application evidence summary and bounded module paging, with exact hashes and explicit limits/nonclaims in `docs/REE-STREAMING.md`.
- Static inspection provider wiring to streamed files; ordinary Win32 spelling for canonical/verbatim Node dispatcher arguments. Factory investigation IDs can be supplied without overwriting existing records.
- Source-bound REA capability catalogue and qualification-receipt safeguards. Installed REA 6.4.0: 170 MCP tools / 127 primary CLI commands; researched source at its pinned commit: 153 primary CLI commands. These identities are deliberately not treated as equivalent.
- Library-only approved-evidence-to-builder-spec export (`handoff`) and independently protected behavioral comparison (`reconstruction`), with authored example programs/scenarios. These do **not** constitute automatic/general reconstruction.
- Handoff and comparison share uncertainty eligibility rules: selecting a descendant cannot bypass an unknown/inferred ancestor; raw/null evidence cannot become an observed obligation.
- Comparison failures after work-directory creation retain a terminal receipt; publication time is included in the total deadline; expired publication cannot retain a successful receipt. Runtime uncertainty remains inconclusive rather than a mismatch verdict.

## Exact commit / working-tree split — IMPORTANT

The commit was assembled through explicit index paths and tested from an exported index tree, not by trusting the mixed dirty checkout.

Two files deliberately have **different index/commit and working-tree versions**:

1. `crates/ghost-ree/src/lib.rs`: committed version exports only accepted library components and a private hash-helper module. The working version also registers unfinished `derived`, public `workflows` and server admission.
2. `crates/ghost-ree/src/workflows.rs`: committed version contains only the unchanged bounded `file_hash` helper required by the accepted libraries. The full trace/view/comparison workflow remains in the working version, uncommitted.

Do not restore these files from HEAD or overwrite the working versions. Inspect `git diff --` before continuing. This split prevents a commit of unfinished workflows merely to satisfy dependencies. The original full working files were not changed by staging.

API/server/CLI/engine/core job wiring, its Cargo changes, derived validation and related tests remain uncommitted. Local scratch scripts/receipts remain under ignored `.agent-work/ree`.

## Verification receipts

Final exported-candidate gate results are recorded below before committing. Do not infer green gates from a process having started.

- Selected export: `.agent-work/ree/commit-done-export`.
- Selection, pre-commit HEAD/stashes and raw working-file hashes: `.agent-work/ree/commit-done-plan.json`.
- Rust selected-export tests: `.agent-work/ree/commit-done-candidate-tests.log` — **92 passed**, zero failed/ignored, exit 0. Includes the original shared process regression suite and all selected REE tests; not the whole workspace.
- Python selected-export tests: `.agent-work/ree/commit-done-candidate-python.log` — **100 passed**, exit 0.
- Selected-export strict Clippy: `.agent-work/ree/commit-done-candidate-clippy.log` — `cargo clippy -p ghost-process -p ghost-ree --all-targets --locked --offline -- -D warnings`, **exit 0**. This is not a whole-workspace lint or formatting claim.
- Staged change detection: `.agent-work/ree/commit-done-impact.json`; 28 source/test/data files, 284 indexed symbols, 21 affected execution flows, **critical scope**. This is a broad-change warning, not proof of a defect or release approval. New/untracked index freshness limits still apply.
- Prior focused dirty-tree run: `.agent-work/ree/resume-protected-green.log` — **15 handoff and 19 reconstruction tests passed**. Export tests, not this older run, determine commit acceptance.
- Earlier targeted API run: `.agent-work/ree/resume-api-focused.log` — **8 passed**. API is nevertheless excluded from this checkpoint.
- Older `319 Rust / 96 Python` statements in previous task/execution documents belong to the prior accepted checkpoint, **not** current expansion verification.

No new source-bound real-provider end-to-end qualification, complete workspace regression or full parity acceptance is claimed. The existing `55f9ac2` live qualification does not automatically cover this expansion. Streaming architecture does not establish measured peak-RSS reduction or speedup.

## Remaining work — recommended next-session order

### 1. Reconcile source and tools before editing

- Load `ghost-ree-dev`, `test-driven-development`, `local-git-workflow`, `requesting-code-review`; inspect repository status and this handover.
- One Cargo queue, `CARGO_BUILD_JOBS=1`, serial subprocess tests. The host is slow; use background+completion notification for lengthy builds. Never start overlapping Cargo builds or kill unrelated services.
- Windows shell is bash. Installed linker tools are under `C:/msys64/mingw64/bin`; use `export PATH="/c/msys64/mingw64/bin:$PATH"`. Native programs require `C:/...` paths, not `/c/...` arguments.
- Use GitNexus upstream impact before existing-symbol edits and `detect_changes` before any commit. An unindexed symbol's UNKNOWN result is not a zero-risk analysis.

### 2. Finish inspection-specific cancellation evidence

- Relevant files: `crates/ghost-api/src/{ree.rs,ree_tests.rs,scheduler.rs,scheduler_persistence.rs}`, `handlers/jobs.rs`.
- Reproduced RED: `.agent-work/ree/resume-api-cancel-red.log`.
- Test: `ree_cancelled_job_retains_inspection_shaped_evidence_for_both_record_layouts`.
- Current bug: `retained_result` follows builder log conventions. Separate scheduler/REE record roots produce null cancellation results; coincident directories can produce builder-shaped `verdict:"fail"` metadata for a static inspection.
- Attach structured inspection evidence without changing CAS cancellation precedence, reexecuting effects, or claiming incomplete investigations succeeded. Test both separate and coincident record roots.
- GitNexus lookup for `retained_result` in `scheduler_persistence.rs` returned UNKNOWN/not found; inspect actual callers and refresh index if needed before editing.

### 3. Complete derived validation and request/result binding

- `crates/ghost-ree/src/derived.rs` is a **partial replacement** written by a delegated worker whose model-provider connection failed. It has not passed tests. Read it before changing it.
- Confirmed RED before that partial replacement: `.agent-work/ree/resume-review-workflows-red.log`: 3 passed / 4 failed. Failures covered negative feature counters, retained `raw_result`/trace graph, missing semantic coverage, contradictory view parent digest.
- Relevant tests: `workflow_envelope.rs`, `workflows.rs`, CLI `ree_workflows.rs`.
- Finish aggregate allocation/item/depth/read bounds, selected projection, typed operation-specific coverage, status-dependent omission/truncation consistency and view parent-digest identity.
- Bind normalized results to the actual admitted query, including the requested view and semantic seed/direction/selectors. Correct operation/parents alone are insufficient.
- Preserve canonical provider stdout unchanged. Don't loosen valid upstream schemas or silently manufacture coverage. Recheck real pinned package schemas rather than treating test fixtures as authority.

### 4. Qualify the operational wiring, then real provider paths

- `crates/ghost-server/src/{ree_config.rs,main.rs}` has opt-in server-owned REA config; `crates/ghost-cli/src/commands/{ree.rs,ree_reconstruction.rs}` has unaccepted workflow and reconstruction commands.
- API routing uses a distinct `inspect_static` type; builder jobs/default behavior must remain unchanged. Input authorization and provider policy must be server-owned.
- Inspect the authored qualification scripts before executing: `.agent-work/ree/resume_qualify.py`, `resume_http_qualify.py`, `resume_reconstruction_qualify.py`. **They have been written but not accepted/executed successfully**; assertions and expected shapes can still be wrong.
- Provisioned package: `.agent-work/rea-runtime/node_modules/rea-agents`, dispatcher `scripts/rea.mjs`; provisioning record `.agent-work/ree/provisioning.json`. Runtime previously discovered as `C:/Users/pc/bin/node.exe`; rediscover instead of assuming PATH.
- Node 26 script loading rejects canonical `\\?\C:\...` entry arguments with `EISDIR lstat 'C:'`; ordinary Win32 spelling is required. This was reproduced using the real installed REA dispatcher. Don't mistake it for a process-guard failure.
- Build/qualify using `scripts/build_ree_factory.py` and `scripts/verify_ree_factory.py` with fresh receipt/output paths; bind current whole-source inventory and real Cargo executable artifact. Do not reuse stale binaries or claim mocked/synthetic output is a real-provider result.
- Verify CLI traces/views/comparisons; authenticated HTTP admission, completion, cancellation and restart read-back; unchanged original/evaluator and exact hashes; then handoff -> existing `ghost run` -> protected comparison.
- An authored deterministic custom worker only proves builder wiring, not general LLM reconstruction capability. Correct and wrong candidate outcomes must both be observed independently.

### 5. Close regression/review gates and parity gaps honestly

- Run full workspace regression after integration fixes, not only selected tests. Previous full-build attempts failed, were interrupted or stopped; none establishes a green current workspace.
- Run strict scoped Clippy/formatting and independent review of the final source snapshot. A review verdict for older bytes must not be promoted to current approval.
- Recheck capability inventory against both installed package and researched source. No complete REA exposure/native/browser/managed/mobile/firmware profile qualification exists here.

## Review and local evidence locations

- Original independent review artifacts (source-only, prior to repairs):
  `C:/Users/pc/AppData/Local/hermes/profiles/qore/cache/delegation/subagent-summary-{0,1,2}-20261015_131710_*.txt`.
  API review passed with cancellation-shape suggestions; handoff/comparison and derived-workflow reviews requested changes.
- Reproduced/fixed comparison lifecycle REDs: `.agent-work/ree/resume-lifecycle-behavior-red.log`, `resume-obligation-red.log`; GREEN: `resume-protected-green.log`.
- Final selected-export handoff/comparison review **passed** (`deleg_c9783ed1/task-0.log` under the active profile's `cache/delegation/live`). Optional suggestions: remove stale lifecycle-test comments, make the Node fixture path configurable for other hosts. Neither is claimed completed here.
- Selected-export process/streaming review requested correction of inaccurate documentation, not a new implementation of whole-source authentication. The docs previously overstated whole-source duplicate checks and projection-scan hashing. Corrected `docs/REE-STREAMING.md` explicitly says ignored duplicate keys are not checked and projection bytes are not independently hashed; before/after hashes do not rule out modify/restore races. Independent follow-up **passed**, `deleg_38c4be20/task-0.log`.
- Added-line staged security scan: `.agent-work/ree/commit-done-security.json`, no matches in the targeted literal-credential / shell / eval / pickle checks. This is not a full security audit.

## Operational safety

No global Hermes/agent settings, installed runtimes, other worktrees, user services, credential stores or remote repository state should be changed for this handover. Preserve the two existing stashes. Local generated receipts contain paths/fixtures, not a published signed provenance attestation.
