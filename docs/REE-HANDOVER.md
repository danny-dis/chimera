# REE handover — verified library checkpoint and preserved integration WIP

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
