# Ghost Research: remaining GR-M0 engineering gates

Starting checkpoint: c6b20bb on feat/ghost-research-m0. User requested research, a plan, and execution. This is a Research-only continuation, not permission for remote publication, paid inference, hostile-code execution, Factory adoption or other worktree edits. Existing tasks/plan.md and tasks/todo.md concern unfinished Factory work and remain untouched. Tasks are tracked in this document and the current session checklist.

## Research and design

The final authoritative section of docs/GHOST-RESEARCH-HANDOFF.md identifies three open contracts. Source confirms CLI main directly awaits execute without console-signal registration; existing durable cancellation already serializes cancellation against process spawn and persists cleanup plus a final report. Reuse it rather than dropping the running future (which would lose its receipt). Abrupt controller death must retain unknown-effect barriers; stored PID is not kill authority.

Official references:
- https://docs.rs/tokio/latest/tokio/signal/fn.ctrl_c.html : listener registration happens on polling, process-wide handler caveats.
- https://docs.rs/tokio/latest/tokio/signal/windows/index.html : Ctrl+C/Break/Close/Logoff/Shutdown listeners.
- https://learn.microsoft.com/en-us/windows/console/generateconsolectrlevent : Ctrl+C cannot target a process group; Ctrl+Break can, and a shared console is required. Tests must isolate the console and owned process group, never broadcast to user consoles.

## Ordered vertical slices

### 1. OS interruption and conservative recovery
- [ ] Run repository-correct upstream impact before editing existing symbols; report HIGH/CRITICAL graph risk.
- [ ] RED: actual isolated OS console signal during owned active execution / before dispatch; check exit status, retained evidence, report and no later process launch.
- [ ] Register platform listeners before dispatch. On catchable interruption durably request normal cancellation, keep execution future alive until bounded process cleanup and authoritative finalization finish. Exit 3; no fabricated success.
- [ ] Test abrupt death after a proven child-birth boundary using real process exit handles; verify root/same-study replay blocked and no PID-based recovery kill. Preserve unknown effects.
- [ ] Test status/export and independently verify process exits; label untested platforms and noncatchable termination honestly.

### 2. Frozen phase schedule
Depends on source research of existing confirmation registry and ledger.
- [ ] RED: arbitrary replay digest, repeated/out-of-order confirmation roles, unconfigured confirmation or altered session/finalist.
- [ ] Persist an explicit versioned frozen schedule in authoritative events; reducer validates reservations against it. Historical snapshots remain readable and do not acquire new compliance claims.
- [ ] Runner and confirmation/reproduction consumers use exactly the persisted contract; ordinary DEFER and existing lifecycle journeys continue to work.

### 3. Complete disk materialization accounting
Depends on schedule identity/phase contract where budgets share reservations.
- [ ] RED: trial copies/inputs/artifact duplicates/metadata consume bytes beyond current evidence estimate; reject before materialization when insufficient.
- [ ] Define checked conservative reservation accounting for immutable bundle, trial copies, generated files, capture plus artifact copies, report, snapshot/metadata headroom and interruption leftovers. Do not call a payload-byte budget a filesystem-block or hostile-child quota.
- [ ] Enforce before owned writes/dispatch, retain failed reservations and unknown effects without refunds. Historic snapshots remain inspectable; new compliance is explicit.
- [ ] Verify boundaries, overflow, interrupted partial materialization and real CLI disk inventory against the declared scope.

### 4. Source-bound acceptance
- [ ] One Cargo queue, one build job, Research-owned target only; inspect live disk/RAM before compilation. Preserve all earlier evidence and user applications.
- [ ] RED/GREEN receipts per slice. Full workspace tests, strict Clippy, formatting, build; full benchmark Python suite.
- [ ] Freeze executable; run original pilot and complete lifecycle plus new OS interruption/accounting/schedule tests against exact binary/source.
- [ ] Independent scoped spec/security review; reproduce findings, then rerun affected and final consuming checks on unchanged source.
- [ ] Update concise handoff with exact counts and limits. No acceptance inferred from worker reports or partial suites; no push/merge/deployment.

## Parallel independent task: apk-reverse
- [ ] Pin requested GitHub repository commit; inspect license, instructions and supporting code before execution.
- [ ] Install in Clara's profile-local skill store, preserve provenance/support files and add Hermes/Windows/authorization notes.
- [ ] Verify discovery and safe host-side checks only. No connected-device actions, APK modifications, package installs or root/kernel changes implicitly authorized.
- [ ] Explain: Android APK investigation playbook and helpers, not automatic Ghost integration or an AI model; list missing dependencies/unverified capabilities.

## Risks
Windows signal tests require a dedicated console; no broad kill or signal broadcast. Low free disk/RAM demands serialized warm-target builds. Shared reducer edits have broad graph impact; explicit persisted compatibility is required. Trusted local scripts are not sandboxed: disk accounting cannot claim hard enforcement against malicious arbitrary writes. No prior test totals certify new source.

## Checkpoint and launched continuation

The original unchecked gates above are historical planning, not proof that implemented code is absent. Current implementation and non-additive focused test evidence are recorded in the latest handoff section. The user requested local checkpoint commits before the next fix/verification launch.

Research found and reproduced export-scope, post-publication lineage and pre-first-execution-poll interruption defects; all three are corrected. Follow-up independent review v5 passed, with all 24 reviewed source hashes matching current files. No additional current production defect is invented from the fact broader gates remain pending.

Next execution order:
1. Save only scoped Research source/tests/harnesses/docs in local commits; run staged changed-symbol analysis before each commit and verify committed bytes. No push or merge.
2. Run the `final_verification_v5.py` serialized queue in `.agent-work/gr-m0-completion`: current focused tests including early interruption, strict workspace Clippy, workspace build/format, both Python suites, immutable executable freeze and pilot/lifecycle/active-signal/early-signal/disk CLI checks, then full workspace Rust tests.
3. Independently reconcile full raw logs, Cargo target manifest, exact counts, review hashes and source/binary identities using `reconcile_finish_v5.py`. The older v2-v4 incomplete chains remain historical.
4. On an actual failure, retain its log, distinguish resource/infrastructure failure from a product defect, and start a bounded scoped fixer. Code fixes require correct-repository upstream impact plus a real failing-first test; no assertion weakening, guessed output, cache/evidence deletion, unapproved installs, paid provider runs or unrelated worktree edits. Source changes invalidate consuming checks and require a new generation.
5. Update the handoff only with verified results. Launching a queue or a worker is not milestone acceptance.
