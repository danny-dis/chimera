# REE platform expansion

## Contract for the first non-JavaScript increment

User direction: expand beyond JavaScript toward systems and applications. This is a per-operation qualification program, not a claim that one parser can reconstruct every application. Reuse pinned REA 6.4.0 first; retain the existing JavaScript and runtime approval lanes unchanged.

The first increment adds an operator-only `ghost-ree-artifact` library/CLI path:

- `inventory`: `inspect-artifact --integrity-policy fail` for static artifact/container identity and contents. Native bytes are not decompiled; archive contents are not executed or extracted as runnable targets.
- `managed-artifact`: `inspect-managed-artifact` for PE/CLI identity, assembly/module/references, classification and explicit unknowns.
- `managed-members`: `inspect-managed-members` for declared types/methods/fields, CIL anchors and static call edges. This is not recovered C# or observed execution.
- `pe-resources`: `inspect-pe-resources` for Windows PE resource identities/ranges and hashes. This is not function decompilation or application behavior.

All operations require an explicit allowed root, trusted-local acknowledgement, configured Node/REA, bounded input/process/output limits and a fresh evidence directory. Only the fixed operations above may run; provider next-probe strings are retained data, never automatically executed. No engine installation, network service, arbitrary command/plugin, model disclosure or target launch is part of this increment.

Admission must occur before output creation. Reject missing trust, out-of-scope paths, links/reparse points/special files, output collisions/overlap and quota violations. File-based profiles require files; directories are only allowed for inventory. Existing process supervision and minimal environment are reused, not duplicated.

Evidence admission must bind operation, provider, predicate, subject path/format/digest and operation-specific result identity. File SHA-256 is checked against Ghost's pre-invocation inventory; directory digests remain REA's scheme, with Ghost's separate before/after input inventory. Preserve coverage, hypotheses, unexplored branches and limitations separately from verified observations. Failure, timeout, malformed output, mismatched request or changed input cannot produce a successful report. Retain raw streams and failed manifests where capture permits. Local hashes are not signed evidence authentication.

Acceptance requires tests-first negative guards, real authored C# and native PE fixtures and a package containing both, independent receipt read-back, unchanged input/source/runtime checks, regressions and independent review. Do not call generated archive fixtures real Android applications. Do not claim a speedup from unpaired timings.

## Platform tracks and honest boundaries

- **JavaScript/Electron source:** retain existing selected JavaScript directory inspection/reconstruction. General Electron runtime coverage remains separate.
- **Windows native:** start with artifact identity/resources. Add decompiler-backed procedure/call/data analysis only with explicit tool/version/license qualification.
- **Managed .NET/Mono/Unity:** start with static PE/CLI identity and members. Dependency resolution, decompilation, native boundaries and reconstruction require further contracts and tests; language/runtime labels must remain unknown when evidence is insufficient.
- **Linux native / macOS native:** artifact inventory is not ELF/Mach-O layout, disassembly, decompilation or UI testing. Qualify actual formats and host-specific tools separately.
- **Browser/web apps:** separate passive capture from browser actions; use an owned test browser and explicit origin scope. Network/backend behavior cannot be inferred from frontend source alone.
- **Android/mobile:** package inventory and the pinned helper pack are not manifest/DEX semantics, device observation, native-library analysis, app rebuilding or device acceptance. Add those independently with authorized fixtures/tools.
- **iOS/macOS bundles:** inventory is not signing, provisioning, native execution or device testing. Host/tool limitations must be explicit.
- **JVM, Go, Rust, Flutter, WebAssembly:** container/native identification is not language-specific semantic recovery; qualify the relevant REA operations individually.
- **Firmware/embedded:** raw unknown bytes must remain unknown. Region detection, extraction and emulation have separate tools, quotas and effect permissions; no automatic Binwalk/Unblob installation.
- **Universal safety/recovery:** trusted-local parser execution is not hostile-input isolation, verified descendant cleanup, resumability or power-loss durability.

## Operator usage

Build from this worktree with the repository's installed Rust toolchain:

```bash
cargo build -p ghost-ree --bin ghost-ree-artifact --locked --offline
```

Example managed-member inspection (use your own absolute paths and a fresh output name under an existing parent):

```bash
target/debug/ghost-ree-artifact.exe \
  --operation managed-members \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --allowed-root C:/work/authorized-artifacts \
  --target C:/work/authorized-artifacts/Example.dll \
  --output C:/work/evidence/example-001 \
  --trusted-local --deadline-ms 180000
```

On Unix the executable has no `.exe` suffix; cross-host execution has not been qualified in this increment. Select `inventory`, `managed-artifact`, `managed-members` or `pe-resources` explicitly. There is no automatic execution of suggested next probes. Inventory rejects DMG files, including renamed files with the UDIF footer, because REA can mount those containers. Archives may be parsed in the operation-local temporary directory; that is not general safe unpacking or a hostile-input sandbox.

Defaults: 60-second per-process deadline, 8 MiB stdout, 1 MiB stderr, 256 MiB Node heap, 4,096 input entries and 64 MiB input bytes. `--deadline-ms` accepts up to 300,000 ms. These are process/input admission bounds, not hard whole-investigation CPU/RAM/filesystem-work limits. Reports retain provider coverage and uncertainties even when incomplete. The standalone binary does not add Factory HTTP/UI endpoints, authenticated approval or reconstruction authority.

Evidence contains `manifest.json`, the raw probe and analysis stdout/stderr streams, `report.json`, and the operation-local runtime directory. A complete manifest means admitted static inspection completed—not that an application was reconstructed or runtime-equivalent. An interrupted operation remains unresolved; it is not automatically resumed. The library's `summarize_artifact` can rederive a report from retained raw bytes, the original target and its pinned digest; this binary does not expose a general offline verify subcommand.

## Repeatable qualification

The explicit local fixture harness compiles authored C and C# fixtures using existing compilers. It inventories a ZIP containing both, checks managed metadata/member identities and exact CIL/resource bytes independently, and reopens each saved record before acceptance. It never loads the managed assembly or launches the authored executable. Compiler execution is authorized local build work; parsing remains trusted-local, not hostile-code isolation.

```bash
python scripts/verify_ree_artifact.py \
  --binary C:/Users/pc/Documents/projects/ghost-reverse-engineering/target/debug/ghost-ree-artifact.exe \
  --node C:/Users/pc/bin/node.exe \
  --rea C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/rea-runtime/node_modules/rea-agents/scripts/rea.mjs \
  --csc C:/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe \
  --cc C:/msys64/mingw64/bin/gcc.exe \
  --output C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/platform-live-002 \
  --trusted-local --deadline-ms 180000
```

Supply a new ignored output directory on every attempt. The harness records byte/source identities but does not itself establish Rust compiler provenance or signed execution attestation. Qualification checks authored fixture requirements more strictly than the generic operator path; generic reports may legitimately contain partial coverage or unknowns.

## Verification status

The first non-JavaScript static increment is qualified on this Windows host:

- Full workspace Rust suite: **464 passed, zero failed/ignored** (54 result groups).
- Full Python suite: **371 passed** using the existing Python 3.12/pytest installation. This runner did not separately enumerate unittest subtests; do not add older subtest totals to this result. The active Hermes Python lacked pytest, so the explicit existing interpreter was used without installing packages.
- Focused guards: **20 Rust tests** and **21 Python tests** passed. Strict REE Clippy, changed-Rust formatting checks and Python Ruff `F` checks passed.
- Fresh current-source real-provider qualification: **six records passed** in `.agent-work/ree/platform-live-003/qualification.json`; SHA-256 `7462e60e72ce92d148d6b2252db00df7dd5c904d055f84f6d957709b17284f44`.
- Authored assembly `ManagedFixture`, version `1.2.3.4`: `Clamp` and `Describe` were independently bound to TypeDef/MethodDef identities, module MVID, RVA, method headers and CIL bytes. This is static identity/byte validation, not recovered C# or verified behavior.
- Authored native 64-bit PE and managed 32-bit PE each exposed **one resource**, checked against payload ranges/hashes. Single-file native inventory retained one root; the ZIP retained the root plus exactly `README.txt`, `managed/ManagedFixture.dll` and `native/NativeFixture.exe`.
- Every accepted saved record was reread, pinned and independently checked, with unchanged fixture/source/tool/provider inventories. No target execution was requested and no authored execution sentinel appeared; that is not OS-level nonexecution attestation.
- Source-bound independent review found and closed resource-sum overflow, missing managed module identity, native inventory acceptance bypass, method/CIL ownership binding and summary/uncertainty projection gaps. Initial rejection is retained in `platform-dev/review-final.json`; approved follow-up is `platform-dev/review-followup.json`. Removing an unused `struct` import from the independently reviewed metadata reader was a lint-only delta; current-source regression/live gates cover that file.
- Retained gates: `.agent-work/ree/platform-dev/final-gates.json`, `rust-full-002.log`, `python-full-final.log`, `live-003.log`, `focused-final.log`, `clippy-final.log`, `build-final.log` and `projection-red.log`. The gate receipt binds source and log hashes and the live receipt.

**Performance:** the fresh qualification recorded about 22–45 seconds per operator call on this host, plus compiler and final reconciliation time. Four Node/REA probe/analysis subprocesses run per inspection. These are unmatched fixture observations, not a benchmark or speedup claim.

**Retained earlier attempts:** `platform-live-001` was interrupted/incomplete. `platform-live-002` passed six checks before the last summary/limitations guard repair; it remains historical and is not the final current-source acceptance receipt. Earlier stopped full Rust attempts remain incomplete, not passing gates. The earlier JavaScript/runtime handoff checkpoint is `f6bcfae` and remains separate.

**Still open:** deeper native analysis/decompilation, browser interactions, ELF/Mach-O qualification, JVM/Android/iOS/device semantics, firmware analysis/emulation, non-JavaScript reconstruction/holdouts, Factory API/UI integration, hostile-input isolation, authenticated evidence and resumable/power-loss recovery. No all-system or full-REA parity is claimed.
