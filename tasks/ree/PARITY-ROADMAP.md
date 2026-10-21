# REE full-parity roadmap

## Target and measurable baseline

Target: the original `https://github.com/morluto/rea`, not a JavaScript-only subset. Reuse its engines and qualify each exposed operation/effect rather than implement a raw passthrough or call an inventory a working system.

The frozen baseline is `tasks/ree/parity.json`: installed `rea-agents@6.4.0` has 170 unique tool contracts, 127 primary CLI commands, one alias, 53 MCP-only contracts and 11 CLI-only commands. The separately pinned research source `f75b1a416ba67b8421e7dbd248160afedb79581f` has 153 primary commands and 65 MCP-without-dedicated-CLI names. Its 26 additional primary commands and 12 additional MCP-only names are not installed-release capabilities. The upstream HEAD observed during this continuation was `3fcba07962a1f9f23130a5210dba242f6a331a5b`; it has not been adopted or audited.

The baseline Ghost interfaces map ten restricted operations: JS application analysis; five retained-evidence workflows; inventory, managed identity, managed members and PE resources. An exposed operation is not necessarily complete upstream semantic parity. Existing fixture acceptance and the strict parity-attestation set remain separate; the catalogue's zero qualified count is intentionally inventory-only metadata.

## Execution order and acceptance boundaries

1. **Native PE investigation — first bounded increment verified.** Explicit Ghidra 12.1.4/JDK configuration, engine/loopback permissions, `analyze_function` and `read_function_instructions`, native x86/x64 PE admission, retained streams/reports and an independent GNU instruction/call oracle. The authored x64 DLL passed three real analysis cases, semantic-evidence tamper rejection and exact missing-procedure refusal in `native-live-v4`; final source/build/record reconciliation passed, as did 151 REE Rust and 391 Python tests. Other files/architectures remain unqualified. No target launch. Follow-on authored discovery and xrefs increments have since been exercised; the current xrefs result is recorded below. Next: byte reads and call-target selectors as separately qualified increments. Full graph traversal is not supplied by a function's direct callees.
2. **MCP investigation lifecycle.** Typed open/query/close, evidence import/export, unknown tracking, session metadata and separately permitted annotation. Account for all 53 MCP-only installed tools; CLI names cannot cover them. Bound graph traversal and session resources. Verify cancellation, cleanup failure, source identity and appropriate recovery. Do not introduce an unbounded generic proxy.
3. **Managed workflows.** Native-boundary declarations/verification, member comparisons, dependency/application graphs and reconstruction import. Qualify actual CIL/dependency facts, tool configuration and unknown/missing dependency behavior; the current metadata profiles do not establish this.
4. **Portable native and Apple families.** Actual ELF and Mach-O profiles, Apple resources/signatures/interfaces, recorded crashes, offline EVM and supported provider/tool combinations. PE success does not qualify another format or host.
5. **Browser, Electron and runtime.** Owned browser and explicit origin scope; distinguish passive capture from UI/network actions, screenshots and scenarios. Add Electron/V8/runtime reconciliation and supported process capture. Scope every launch and preserve runtime errors, side effects and uncertain observations.
6. **Android/mobile.** Real authorized APK fixtures and JADX, then Apktool/JEB; separately qualify ADB observations, transfers and mutations against an explicitly selected device. A helper pack or ZIP is not an APK/device qualification. iOS needs its own host/tool/signing boundaries.
7. **Firmware.** Bounded region detection and extraction with independent region/hash oracles, then handoff to supported native profiles. No inferred emulation or automatic extraction execution.
8. **Remaining installed release operations.** JS recovery/comparisons/obligation/coverage tools, all session workflows and all 11 CLI-only entries. Setup/update/uninstall and client administration retain separate authorization; an analysis permission does not authorize global agent configuration.
9. **Research-source parity and upstream updates.** Reviewed provider/source update, regenerated catalogue and real host/tool acceptance for Go/Rust metadata, SQLite, WASM, Flutter/Dart, Harmony, packet/pcap/signal tools, Cutter/objdump/Rizin, debuggers and Frida lifecycle. Preserve pinned baseline, compatibility, attribution and rollback.
10. **Broader reconstruction and governed evolution.** Real approved-worker reconstruction from observations, recovery from its own unsuccessful first candidate, useful probe selection and unseen-input evaluation. Keep hypotheses, facts, operator approval and independent behavioral checks separate. Benchmark matched inputs before optimization claims.

For every operation retain: exact contract/source/release; actual tool/host/license prerequisites; explicit scope and effect policy; positive and negative/failure captures; raw evidence and uncertainty; source-bound executable qualification; independent authored facts. Track implemented, prerequisite-blocked, fixture-qualified and generally unqualified states separately. Universal semantic equivalence is not a finite acceptance claim.

## Native increment command

Build the new operator with `cargo build -p ghost-ree --bin ghost-ree-native --locked --offline`. The completed consuming build records exact command-local debug/strip settings in its receipt; those settings do not change assertions or global Cargo configuration. Use a fresh source-bound JSON build receipt for another qualification run.

Operator shape exercised by the authored native qualification:

```text
ghost-ree-native --operation function --selector=ghost_score --node <absolute-node.exe> --rea <absolute-rea.mjs> --ghidra <absolute-ghidra-12.1.4-root> --java-home <absolute-full-JDK-root> --allowed-root <authorized-fixture-directory> --target <absolute-native.dll> --output <new-evidence-directory> --trusted-local --allow-engine-execution --allow-loopback-ipc
```

Use `--operation instructions` for the complete provider instruction list for one selected function. No snapshot, target launch, annotation, provider fallback, model call, installation or arbitrary command is enabled by these operators. The initial path is Windows native x86/x64 PE applications/DLLs, not managed PE, ELF, Mach-O or hostile targets.

Native projection checks selected envelope/profile/request/result fields and hashes; it does not authenticate every native semantic claim. The qualification harness separately uses pinned upstream `parseEvidence` for profile/Evidence semantic digest verification and an independently compiled GNU oracle. Neither is a signed execution attestation or runtime equivalence proof.

## Current evidence pointers

- Current byte increment is ACCEPTED at245 unchanged source entries by Clara cache `ree-parity-wave02/bytes102-parent-acceptance.json`:513 full-workspace Rust passes,417 Python passes,41 focused Rust passes (subset, not additive), strict Clippy78, feature specification76/quality77, evaluator specification101/quality101, Cargo-JSON build92 and fresh real Ghidra live95. Parent reopened exact21/50-byte GNU spans, unmapped empty/incomplete result, semantic Evidence,16 command-stream pairs/9 phase captures/8 negatives, complete approved Ghidra/JDK trees and129 owned exits. Actual live receipt SHA256 `2ddc01f72566516eaad70ab6e74ef22feabf32feaa7f8a49baeb79b3b024dfe7`. This is finite authored Windows x64 PE byte qualification, not runtime/general parity. Completed code/progress are saved by the containing local checkpoint, whose prior base was `17fb94b`; the REE branch is retained for later. No byte gate or next implementation writer is running. Call targets have32 installed-schema preparation controls only, no implementation/live acceptance. Active plan `.hermes/plans/ree-parity-restart-81.md`; all170 installed contracts,11 CLI-only entries and26/12 pinned-source additions remain accounted for. Full parity stays OPEN; old failures remain failed.

- Accepted baseline: `docs/REE-HANDOVER.md` historical platform section and `.agent-work/ree/platform-dev/final-gates.json`.
- New plan: `.hermes/plans/ree-full-parity.md`.
- Native continuation: `.agent-work/ree/native-parity-dev/`.
- Portable official archives: `provision-v1.json`; SHA-256 checked before extraction and independently reread. Tools live below ignored `.agent-work/ree/native-tools-v1/`; global Java/settings were not changed.
- Initial new contract diagnostic: `native-contract-red-v1.json`/`.log`, six passed/two failed. It reproduced nullable native-fact rejection and incorrect null dossier-pseudocode admission; corrections are now implemented. Source inventory changed as Python qualification files were added, so this is diagnostic RED, not frozen acceptance.
- GNU authored-fixture diagnostic: `fixture-oracle-v2/oracle.json`; original compile attempt without compiler-directory PATH is retained separately as failed `fixture-oracle-v1`.
- Completed native consuming queue: `preflight-v4.json` passed focused tests, strict lint, byte-bound build and actual Ghidra qualification; `native-live-readback-v4.json` reconciles retained facts against current source and built bytes. `native-package-consuming-v4.json` passed all 151 REE Rust tests, and `native-final-audit-v4.json` closes source/log/build/live/Python reconciliation. Historical `v1`/`v2` failures and interrupted `v3` live attempt are preserved, not current verdicts.

Work stays exclusively in `ghost-reverse-engineering`. The user authorized local commits of completed work. No merge, push, deployment, generated-file cleanup or Factory/Research changes are authorized by that request.
