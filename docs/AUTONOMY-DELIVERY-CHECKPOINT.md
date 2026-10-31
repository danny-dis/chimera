# Autonomy delivery — committed-work checkpoint

## Scope and resume location

- Worktree: `C:/Users/pc/Documents/projects/ghost-autonomy-delivery`.
- Branch: `feat/autonomy-model-repair`; inherited base `27c334060cc8f884614c7c4650b1733c276f7cc7`.
- User requested local commits of completed work and an explanation. This closes implementation; it does not authorize push, merge, deployment or more runs.
- The original `ghost-autonomy` checkout and its accepted C05b runtime remain untouched.
- Find the local save points with `git log --oneline -4`. Raw verification receipts remain local under `.agent-work/autonomy-quality/`, not in Git.

## Completed work saved in Git

### Frozen native task-app approval gate (C05b)

The existing native final hook requires the independent task-app checker before approval. Declared checker, Python, package, SDK and browser inputs are pinned. Changed or missing inputs stop approval. Source/export integrity is rechecked on failed checks as well as success.

The saved source matches the original reviewed C05b bytes. Retained acceptance has two working apps and eight correctly rejected seeded defects; each positive passed the 17 named journeys. Consuming regression evidence is 94 passed and one explicit skip, with mandatory live-browser verification separate. This is a bounded authored-app profile, not universal app correctness or hostile-code isolation.

Evidence in the original checkout: `c05b-final-readback-v1.json`, `c05b-closeout-v1/receipt.json`, `c05b-review-admission-v1.json`.

### Final-correction limits value type

`FinalCorrectionLimits` validates repairs 0–2, worker calls 1–64 and final-check timeout 1–600 seconds, with strict JSON fields/types. Its source and public registration passed 19 Rust tests before the later budget work. This is a validated policy value, not an automatic repair loop.

Delivery evidence: `c07-limits-review-v1.json`, `c07-limits-consuming-v2/receipt.json`.

### Opt-in free OpenCode worker profile

The adapter can pin the main, small and discovered auxiliary models to an explicit free SKU, bound build iterations and deny shell/outside-directory/subagent/web/interactive access without changing global settings. Native UTF-8 request decoding preserves Unicode text on Windows.

Configuration discovery happens once in an operator preparation phase. Only the safe profile is cached; workers verify its bytes, executable, repository scope, model and steps before use. This avoids repeating slow full SDK bootstrap before every worker attempt. The native worker deadline remains 240 seconds.

The exact reviewed Python source passed 141 tests; two symlink tests were skipped because the host did not permit fixture creation. Actual SDK metadata preparation and cached loading passed across the correct Git worktree: 14 model roles pinned and one MCP entry disabled. The selected `openrouter/cohere/north-mini-code:free` route separately passed text and exact-file-write readiness with reported probe cost zero. Billing, offline operation and exact remote model weights are not attested.

Delivery evidence: `c06-cached-profile-review-v1.json`, `c06-model-qualification-v2/consuming-receipt.json`, `c06-cached-profile-live-v1/receipt.json`.

## Uncommitted unfinished work deliberately preserved

The worker-call ledger/decorator has source-review PASS/PASS and formatting only. It has not compiled or run, and the workflow controller does not use it. It is excluded from completed-work commits:

- `crates/ghost-engine/src/workflow/final_budget.rs`
- `crates/ghost-engine/tests/final_worker_budget.rs`
- `crates/ghost-engine/tests/final_worker_budget_support/dispatch.rs`
- The `pub mod final_budget` registration in workflow/mod.rs.
- The journal atomic-writer visibility change in workflow/journal.rs.

Evidence: `c07-budget-review-v1.json`, `c07-budget-integration-v1.json`, `c07-budget-consuming-v1/receipt.json`. The native verification guard stopped before Cargo dispatch. Review coverage gaps remain for cancellation, Windows reparse points and the complete 64-reservation boundary. Existing copied raw/EOL overlays outside the committed path set are preserved, not swept into these commits.

## Left and exact next gate

1. Free sufficient RAM without interfering with other Hermes profiles. Both actual coding and the new native compilation stopped before dispatch at the unchanged 1 GiB guard. The browser-cleanup question expired unanswered; no consent was inferred and nothing was closed.
2. Revalidate source/program/native identities, then run the never-dispatched coding stage in a fresh operator continuation. Do not overwrite existing result roots or replay the failed v1 workflow. V2 passed its consuming checks but created no Factory repository/candidate and dispatched no model.
3. Compile and exercise the budget component and ordinary workflow regressions before wiring it into the native lifecycle.
4. Implement typed final-failure admission, durable native correction, whole-tree requalification and final approval under one native attempt.
5. Prove a complete real-model generated/checked/repaired working app. This has not happened yet.
6. Qualify an actual isolation backend. CLI permissions and Windows Job Objects are not a security sandbox; no usable backend was established.

No verification jobs remain active. No work was pushed. Older pending headings in the long execution/session history are historical; this checkpoint and `delivery-resource-blocked-v1.json` supersede them.
