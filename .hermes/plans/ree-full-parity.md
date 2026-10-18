# REE full upstream parity — execution contract

## Scope and target

User direction: work exclusively on REE; pursue full feature parity with the original `https://github.com/morluto/rea`, across software families, not only JavaScript. This authorizes implementation and local verification, not commit, push, merge, deployment, global configuration changes, model disclosure, commercial engine installation or uncontrolled target execution.

Worktree: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`.
Branch: `feat/reverse-engineering-engine`; accepted starting checkpoint: `0e2e72e`.
Preserve unrelated untracked `agents-checklist.md`, both pre-existing stashes and all ignored historical evidence. Factory, repo-pilot and Research are not implementation targets. Shared Git ancestry is not integration permission.

## Baseline and moving upstream

- Installed analysis provider: pinned `rea-agents@6.4.0`, retained under `.agent-work/rea-runtime/node_modules/rea-agents`.
- Existing research-source pin: `f75b1a416ba67b8421e7dbd248160afedb79581f`; source reference is read-only at `C:/Users/pc/Documents/projects/rea-reference`.
- Read-only `git ls-remote https://github.com/morluto/rea.git HEAD` during this continuation returned `3fcba07962a1f9f23130a5210dba242f6a331a5b`. That is an observed upstream head, not a downloaded, audited or qualified replacement.
- `tasks/ree/parity.json` inventories 170 installed MCP contracts, 127 primary CLI commands plus one alias, 53 MCP-only contracts and 11 CLI-only commands. The separately pinned research source lists 153 primary CLI commands and 65 MCP-without-dedicated-CLI entries. Do not equate these inventories or their semantics.
- The catalogue's zero `qualified_operations` denotes an empty strict parity-attestation set, not absence of the separately qualified JS and artifact slices. Never promote a listed command, CLI help, passthrough, exported schema or old acceptance to full operational parity.
- Historical accepted baseline: 464 Rust tests, 371 Python tests and six authored native/managed/package static records, recorded in `docs/REE-HANDOVER.md` and `.agent-work/ree/platform-dev/final-gates.json`. These are not fresh continuation results.

## Architecture and safety contracts

Reuse REA first. Ghost owns typed admission, effect permissions, evidence retention, uncertainty, operator interfaces and acceptance. Do not recreate the analysis engines or introduce a generic unchecked CLI/MCP passthrough to claim parity.

Each operation must independently declare:
1. Exact provider/release/source identity and CLI or MCP contract.
2. Input formats, explicit allowed scope and operation-specific limits.
3. Effects: local analysis/session/filesystem, target launch, UI change, network, device access, mutation and data discard. Approval for one category is not approval for another.
4. Actual host/tool/license requirements. Missing tools produce an explicit unsupported/blocked result, never fabricated findings or silent fallback.
5. Retained raw outputs and request/source/tool binding; observed, inferred, partial, unavailable and unknown results remain distinguishable.
6. Executed positive, negative, timeout/cancellation/publication and independent oracle checks appropriate to that operation.

Use the existing `ghost-process` owned-process boundaries. Trusted-local process supervision is not hostile-code containment or proof of all-descendant cleanup. Do not launch target programs, mutate user systems, attach to user processes, operate devices or contact targets simply because upstream supports those effects. Use authored local fixtures and explicit bounded effect contracts.

## Execution order

### P0 — reconcile and track full scope

Audit the complete installed/source inventories programmatically and classify supported paths, missing integrations, missing prerequisites and unqualified effects. Preserve exact operation names. Record source-only and newly observed upstream drift separately. Save a maintainable full-parity roadmap; do not change the pinned provider automatically.

### P1 — next complete non-JavaScript analysis increment

Investigate the installed native procedure/call/disassembly contracts and available local engines. Select a concrete runnable static-analysis vertical slice. Define typed selectors and explicit engine/effect permissions before edits. Prefer an additive operator/library path sharing existing admission/process/evidence mechanisms, without changing Factory or JS builder authority.

Acceptance: tests-first refusal/identity/uncertainty guards; real authored native fixture compilation with existing tools; actual REA execution; independent symbol/address/bytes or call oracle; reopen retained evidence; unchanged original/source/tool checks; focused consuming regressions, lint/build and independent review. If a deeper decompiler is genuinely unavailable, do not relabel metadata as decompilation; implement a supported native step and record deeper engine prerequisites separately.

### P2 — finish passive multi-format coverage

Managed dependency/project graph and decompilation; native PE/ELF/Mach-O structure, procedure/call/data analysis; JavaScript/Electron recovery and feature/semantic paths; Go/Rust/Flutter/Wasm/JVM; archives and firmware. Each family needs real-format fixtures, exact upstream contract coverage and honest partial states. Inventory alone is not semantic support.

### P3 — bounded runtime/session workflows

Add a typed session adapter only for actual upstream lifecycle needs. Separate browser passive capture from UI/network effects, native runtime observation from static analysis, Android/APK helpers from device execution, and process/Frida/debugger observation from mutation. Explicitly scope fixture origins/processes/devices; retain failures and session cleanup status. No generic arbitrary process/network control.

### P4 — reconstruction and operator integration

Qualify observed-example approval through a real approved worker, then recovery from the AI's own failed first candidate without protected-answer leakage. Add useful probe selection and unseen-input checks while hypotheses remain proposals. Carry broader profiles into REE operator/API/MCP workflows only after their library contracts are qualified; do not modify separate Factory worktrees or infer universal reconstruction from finite cases.

### P5 — parity closure and governed upgrades

Account for every installed and pinned-source operation, every CLI-only command and lifecycle effect. Full parity requires real operation-specific qualification, including supported hosts/tools and failure behavior, not one all-true capability flag. Reconcile a newer upstream pin through a separate reviewed update; preserve compatibility, evidence, attribution and rollback. Benchmark matched inputs before performance claims. Universal arbitrary-program semantic equivalence is not a finite acceptance criterion.

## Verification and closeout

- Run GitNexus upstream impact before modifying existing symbols; report HIGH/CRITICAL scope before edits. New/unindexed symbols have unknown graph coverage, not zero risk.
- Add and execute failing tests before new behavior. Keep baseline tests intact; add dedicated targets rather than weaken the existing closed operation contract.
- One Cargo queue, `CARGO_BUILD_JOBS=1`, serial subprocess-heavy fixtures; reuse the worktree's target/cache and native GNU tools. No cleanup or toolchain installation without its own permission.
- Continuation evidence gets new labels under `.agent-work/ree/`; never overwrite old failed or passing records.
- Freeze source before consuming final tests; bind source path inventory, logs, compiler artifacts, executable and actual live records. Reconcile counts without adding overlapping subsets.
- Update `docs/REE-HANDOVER.md` with the completed slice, runnable command, current versus historical results, exact remaining parity gaps and next step. No commit or publication without explicit permission.

## Authorized checkpoint closeout

The user subsequently authorized committing all completed work and preparing a
next-session handoff. Save the verified native slice, tests, public qualification
helpers and these planning/handoff documents in a local commit. Preserve unrelated
`agents-checklist.md`, both stashes and ignored evidence. This supersedes only the
initial no-commit restriction; it does not authorize push, merge, deployment,
Factory/Research changes or claiming full upstream parity.
