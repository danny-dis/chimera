# REE — start the next session here

## Checkpoint and boundaries

- Worktree: `C:/Users/pc/Documents/projects/ghost-reverse-engineering`.
- Branch: `feat/reverse-engineering-engine`; prior accepted parent: `0e2e72e`.
- This handoff and the completed native slice are in the containing local commit:
  obtain its exact ID with `git log -1 -- docs/REE-NEXT-SESSION.md`.
- Work exclusively on REE. Do not modify Factory, Research or repo-pilot, merge,
  push, deploy, change global toolchains or operate arbitrary targets/devices.
- Preserve unrelated untracked `agents-checklist.md`, the two existing stashes,
  ignored engines, build caches, raw evidence and historical failed receipts.
- Local commit authorization was for completed work and handoff, not publication.

## What now works

The additive `ghost-ree-native` library/CLI performs Ghidra Function dossiers and
Instructions queries. It retains raw output, reports, uncertainty and failure
manifests; binds target/tool/query identities; checks native PE admission,
underlying file identity (including hard-link aliases), body consistency and
Ghidra uncertainty. Trusted-local, engine-execution and loopback permissions are
independent and required. Target launch is not requested.

Live qualification covered an authored x64 Windows DLL: the `ghost_score`
function dossier and instruction listings for `ghost_scale` and `ghost_score`.
GNU objdump independently agreed on function/instruction addresses, normalized
mnemonics, direct-call targets and body ranges/byte counts. Pinned REA authenticated
retained Evidence/profile digests; forged pseudocode and an unknown procedure were
rejected for their actual expected reasons, not merely nonzero exits.

This is NOT full REA parity, automatic app reconstruction, arbitrary-program
behavioral equivalence, a hostile-code sandbox, exact profile-semantic binding,
all-operand equality, publisher authentication or resumable native sessions.
The x64 fixture does not qualify x86 analysis, other hosts or third-party inputs.
The standalone native operator is not new Factory/API/UI orchestration.

## Completed verification — do not add overlapping counts

- 151 REE Rust tests, all targets; no ignored tests. The 22 focused native tests
  are a subset, not 22 additional tests. This was not a new workspace-wide Rust run.
- 391 Python tests, no failures or skips, reconciled with JUnit cases.
- Strict REE all-target Clippy; changed Rust formatting; Python Ruff F checks;
  fresh Cargo JSON native build; System32-only PATH help/version startup checks.
- Three actual Ghidra analysis cases, exact missing-procedure refusal, semantic
  evidence-tamper rejection, independent review and final source/log/build/raw-record
  reconciliation. Initial review findings were corrected and consumed by these gates.

Detailed handover: `docs/REE-HANDOVER.md` (the native section at the top is current).
Plan: `.hermes/plans/ree-full-parity.md`.
Full remaining roadmap: `tasks/ree/PARITY-ROADMAP.md`.

## Local evidence and prerequisites

Receipts below `.agent-work/ree/native-parity-dev/`:
`preflight-v4.json`, `native-package-consuming-v4.json`,
`python-consuming-v4.{json,log,xml}`, `native-format-lint-v4.json`,
`native-live-readback-v4.json`, and `native-final-audit-v4.json`.
Raw real-engine records: `.agent-work/ree/native-live-v4/qualification.json` and
`record-0`, `record-1`, `record-2`, `missing-procedure`, tamper diagnostics.
These, the one-off supervisors and portable engines are ignored LOCAL evidence,
not files shipped by this commit. Do not delete them or interpret missing ignored
files in a fresh clone as proof that the committed implementation never worked.

- REA: `.agent-work/rea-runtime/node_modules/rea-agents`, pinned 6.4.0.
- Ghidra: `.agent-work/ree/native-tools-v1/ghidra_12.1.4_PUBLIC`.
- JDK: `.agent-work/ree/native-tools-v1/jdk-21.0.12.1+1`.
- Node: `C:/Users/pc/bin/node.exe`.
- Python tests: `C:/Users/pc/AppData/Local/Programs/Python/Python312/python.exe`.
- GNU tools: `C:/msys64/mingw64/bin/{gcc,objdump,dlltool}.exe`.
- Rust: `C:/Users/pc/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin`.

Use one Cargo queue and process-local native-tool PATH, RUSTC/RUSTDOC and
`CARGO_BUILD_JOBS=1`. Completed receipts record root-package dev/test `debug=0`
and `strip="debuginfo"`; assertions and overflow checks remained enabled.
Do not change global profiles or start a cold dependency build unnecessarily.

Before relying on the old evidence, compare `native-final-audit-v4.json`'s `sources`
with `scripts/verify_ree_native.py::source_inventory()` and validate the recorded
build-time executable digest. Verify the audit's recorded `head` is an ancestor
of the checkpoint, not equal to current HEAD. The old `final_audit.py v4` is
create-only and asserts its original parent; do NOT rerun it after committing.
Use fresh labels for new verification. Cold whole-engine snapshots can take time
before the first live receipt: inspect owned process liveness/I/O, not empty logs.

## Exact next pickup

1. Inspect branch/status, this checkpoint and the current verified-source identities.
2. Add native overview/procedure discovery so unfamiliar binaries can be explored
   without a known function selector. Use exact pinned REA contracts and typed,
   bounded queries, not arbitrary passthrough. Keep Function/Instructions compatible.
3. Next add explicit xrefs, bytes and call-target queries, then bounded graph traversal.
4. Continue MCP investigation lifecycle and the managed, ELF/Mach-O, browser/Electron,
   mobile/device and firmware tracks in the roadmap. Qualification is per operation,
   host, tool and effect. Keep installed 6.4.0, pinned research source and moving
   upstream separate; catalogue counts/zero strict attestations are not live parity.
5. Before symbol edits run worktree-specific impact; before commits run staged
   detect-changes. The current index predates native modules: UNKNOWN coverage is
   not LOW risk or a cleared blast radius. Do not rebuild another worktree's index.
   Checkpoint staged analysis used `--repo ghost-ree --scope staged`: 30 files,
   11 indexed symbols, zero affected indexed processes, reported risk LOW. The
   index was at `f6bcfae`, so that result does not clear the new native modules.

No completed verification remains running at handoff; historical process handles
in old receipts do not establish live processes. No push/merge is part of this checkpoint.
