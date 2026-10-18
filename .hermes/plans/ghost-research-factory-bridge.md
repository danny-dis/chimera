# Ghost Research → Factory: opt-in local bridge

> Original implementation plan and acceptance are retained below as history. The separately authorized Factory integration is **bridge-only**: preserve Research commit `9eef40606cb8ba49fc6b3e6e1b4faa20ea432816` and all older Research history; do not import its Rust/runtime/workspace changes. Prepare from Factory `691a96dc538805d4319948a4a299acc4cde74c1f` in `ghost-factory-bridge-merge`, with byte-verified WIP backups and backup branch refs recorded in `C:/Users/pc/Documents/projects/ghost-research-m0/.agent-work/bridge-main-merge-20261018T184113Z/`. The qualification tool's explicit `--research-source-root` keeps fixture/source verification attached to standalone Research instead of relying on files absent from Factory. Its three new distribution regressions passed after failing first. Runtime/helper sources are frozen separately for consuming verification before the authorized local merge. No push, worktree removal, stash deletion or raw-evidence deletion is authorized.

## Authorization and scope

The user requested research, a plan, then execution after the readiness assessment. Deliver a working **experimental, report-first integration**, not autonomous/scientific completion. Work only in the Research worktree; preserve Factory main, REE, stashes, existing plans/tasks and raw evidence. Do not merge, commit, push, deploy, provision models or invoke inference. Existing tasks/plan.md and tasks/todo.md belong to the older Factory program and are not overwritten; scoped tasks are tracked by the session todo tool and this document.

## Research findings and sources

- Research `crates/ghost-research-cli/src/lifecycle.rs`: real init/run/status/cancel/export commands. Rust remains authoritative for study identity, one-executor admission, budgets, cancellation and unknown-effect fences.
- Research `crates/ghost-research/src/program/mod.rs`: status includes snapshot/revision/report/unresolved attempts; export is exclusive, outside the managed store, sanitized and bounded at 4 MiB. Report artifacts are hash/length-addressed `.json` blobs, not necessarily JSON contents (`adapters/artifact_store.rs`).
- Factory main 691a96d `crates/ghost-cli/src/commands/run.rs`: custom worker execution needs explicit trusted-local permission, spec, repository and test command. Actual JSONL RunEvents, not exit zero/prose, establish worker/test/final outcome (`ghost-core/src/runlog.rs`).
- Main and Research diverged; integrating via independently pinned executables avoids copying older Factory runtime over newer main. No new HTTP/MCP service is needed for this first vertical slice.
- Runtime discovery found Python 3.11.15 in the active Hermes venv (not the global-shell 3.14 assumption). Sources rechecked against https://docs.python.org/3.11/library/subprocess.html#subprocess.Popen and https://docs.python.org/3.11/library/json.html#json.JSONDecoder. Literal argument lists/shell=False, bounded simultaneous pipe draining, duplicate/nonfinite JSON rejection and exclusive files are required.

## Architecture

Add an isolated stdlib Python operator bridge in `research/factory-bridge/`, exposed by `scripts/research_factory_bridge.py`. Do not change existing Rust execution or broaden its evidence claims. A bridge root owns a separate `store/` plus append-only operation receipts and one-use dispatch intents. Binary identities are explicit absolute paths plus SHA-256, checked before/after dispatch. Bridge metadata/receipts are not alternate study truth.

Operations: configure; submit finite/manual study; run synchronously; native status; durable native cancel; collect and verify terminal finding; produce unapproved handoff template; execute separately completed/byte-pinned approval through an explicitly pinned Factory custom worker. No proposer-policy option, arbitrary Research flags, background daemon, automatic retry, inferred model identity or automatic adoption.

Collected evidence binds root, study, native revision, exact report, selected config (when available), manifest and trial artifact references. Revalidate native status and every raw reference before handoff. Preserve failed/DEFER reports as inspectable results; never treat completed lifecycle as successful research. Fixture results can authorize only an explicitly acknowledged local **engineering exercise**, not production adoption. Scientific/production promotion stays refused.

Approval freezes exact evidence, Factory executable, target repository HEAD, complete spec, checks, worker program/args and declared worker files; invocation must separately acknowledge trusted host access. Default template is unapproved with no operator. Do not forward raw evidence/private dataset text to workers; operator-authored spec is the only bridge disclosure. The bridge does not attest human identity or sandbox code.

## Ordered execution and acceptance

1. **Baseline and graph discovery** (no product edits): pin Git identity/state, historical engineering inputs and existing Factory WIP. Discover Graph flows. Impact before existing-symbol edits; favor new modules only. Preserve/recover the stale FTS index using documented repair. Verification: inventory and receipts.
2. **Bounded I/O and lifecycle**: test-first strict configuration, binary pinning, path rejection/no overwrite; literal bounded subprocess capture with retained failure bytes; init/run/status/cancel; durable dispatch intent blocks replay after interruption. Verify ordinary finite campaign, cancellation and restart readback with real native Research; negative subprocess/timeout/overflow tests.
3. **Verified report collection**: rederive report/selected config and artifact hashes from native status; bind revision and executable. Verify DEFER remains DEFER; reject missing/mutated/changed-state evidence, invalid paths and malformed JSON. Keep exports outside native store.
4. **Explicit Factory handoff**: template selects no authority. Approval and invocation are independent; pin full spec/checks/worker/repo/executables. Exclusive one-use dispatch before spawn. Parse/bind actual Factory JSONL, job/worktree, worker exit, tests and final typed pass; verify candidate is retained without merge/push. Unknown effects fence retry. Negative tests: missing/changed approval, stale report/config/spec/repo, unsafe paths, duplicate approval use and false success.
5. **Qualification and review**: run new tests and existing Python consumers serially, freeze helper/source/executable hashes. Qualify real Research + current Factory main using an explicitly scripted offline engineering worker. Retain commands/raw streams/failures and independently verify report/artifact/runlog/candidate bytes. Independent review of final exact source; fix findings with RED→GREEN and rerun consuming acceptance. No full Rust reacceptance claimed when Rust is unchanged; current Factory executable needs source-bound provenance.
6. **Delivery docs**: actual commands, schemas, measured timings, boundaries and remaining gates. State local uncommitted publication state and preserved WIP. Broader scientific provenance, capable model qualification, fair comparison orchestration, generated-code isolation, HTTP/MCP and production adoption remain separate milestones.

## Risks

- Cooperative trusted-local only. Reject link/reparse/ADS ancestry, but same-user hostile races and credential/egress isolation are not solved.
- Bounded pipe capture is not a child CPU/RAM/disk quota. Timeout attempts durable Research cancel, then bounded drain; uncertainty is retained, never replay permission. Factory timeout has no fabricated graceful-cancel claim.
- Existing host has limited disk; one serial subprocess/build queue. Reuse source-bound frozen binaries only after independently verifying provenance; do not overwrite another worktree's target or delete evidence to create room.
- No data/model/provenance flags are upgraded. An honest negative finding is acceptable; zero valid model candidates is not autonomous qualification.

## Task checklist

- [x] Baseline/discovery and plan recorded
- [x] Strict bounded bridge lifecycle verified
- [x] Current-state-bound finding ingestion verified
- [x] Explicit one-use Factory handoff verified
- [x] Real offline combined journey and regressions verified
- [x] Final-source independent review closed
- [x] Usage/status docs and final evidence reconciliation complete

Final acceptance: all 71 discovered/named bridge tests passed on the final 16-source inventory in 248.453 seconds (`qualification-queue-v3`). Independent static review `final-review-v3/review.json` PASS closes F1/F2 and R1–R4 for those same bytes; parent rehashed all 16 sources and three review artifacts. Fresh real active-owner cancellation `active-cancel-v2` returned cancelled with no unresolved attempts and an inspectable negative report. Real combined Factory execution `e2e-v5` passed 25 checks/28 commands; retained checked fixture candidate `bc93c8a4513f4a6f63e1998bf3623fc6d4039aa1` records DEFER without adoption. Fresh parent readback `final-acceptance-v1/receipt.json` verifies actual runlog/contract/check output/candidate, original 273 Research and 161 Factory source pins and preserved WIP; 194 existing Python regression successes/logs reconciled. Both project HEADs are unchanged; all bridge product additions remain local/uncommitted. Usage and limitations are in `docs/GHOST-RESEARCH-FACTORY-BRIDGE.md`. This closes only the controlled engineering bridge milestone, not scientific or production acceptance.
