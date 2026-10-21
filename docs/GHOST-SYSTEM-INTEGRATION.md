# Ghost Factory + REE + Research: local harmonized workspace

## Scope

The workspace includes the completed Factory workflow/repair implementation, REE's completed native inspection checkpoint and Research's bounded Harness2 component. It retains separate native executables and native evidence authorities. It does not claim full REE parity, scientific efficacy, a qualified AI worker, autonomous research adoption, production deployment or hostile-code isolation.

`ghost` remains Factory's CLI, `ghost-research` owns Research studies, and the REE executables own inspection/observation. The Python `scripts/ghost_system.py` command is an explicit trusted-local operator composition of those native tools. It is not an autonomous scheduler, daemon or replacement native ledger.

The older bridge remains available through `scripts/research_factory_bridge.py`. Its standalone source manifests and acceptance receipts are historical; they do not qualify a newer combined tree. Likewise, branch-specific Research/REE test totals are not combined-workspace totals.

## Operator journey

1. Supply a manifest pinning a combined Cargo build, approved finite REE observations, the registered Research workload, a clean target repository and an explicit worker.
2. `prepare` revalidates native build/source/artifact identity, exports the approved REE examples, runs an independent native context-selection study, and writes an unapproved Factory task declaration. Research DEFER, uncertainty and non-adoptability retain their meaning.
3. Independently review the task/checks/disclosure and complete the four explicit consent fields plus a declaring operator name. Names are local declarations, not authenticated human signatures.
4. `execute` requires the exact approved bytes and invocation-level trusted-local consent. It dispatches once, consumes native Factory criterion evidence, compares the retained candidate using the pinned REE observer, and performs independent full evidence readback before returning or persisting acceptance.
5. `verify` reopens the exact retained native Factory/Research/REE artifacts. Changed candidates, source/build bindings, comparison evidence or approvals must not pass. Uncertain dispatches cannot be replayed automatically.

Use `python -B scripts/ghost_system.py --help` and its subcommand help for literal syntax. All paths must be explicit, absolute and satisfy the bridge's path/pin constraints.

## Combined build identity

The system manifest requires `component_build`, a regular file pin with `path`, `sha256` (literal `sha256:` prefix) and `byte_len`. The pinned JSON receipt has:

- `schema_version: 1`, `state: "passed"`, `passed: true`;
- the exact `source_root`, equal to the checkout consuming the system commands;
- identical `source_before` and `source_after` maps of relative paths to lowercase raw SHA-256 digests;
- the complete current native inventory: root Cargo manifests/lockfile, crate Cargo manifests and Rust source/test files;
- `build_log` with the actual Cargo JSON stream's absolute path and literal tagged SHA-256;
- `binaries` for exactly `factory`, `research`, `observer` and `native`. Each has the normal file pin plus its actual `compiler_artifact` event from that log, binding respectively `ghost-cli`, `ghost-research`, `ghost-ree-observe` and `ghost-ree-native`;
- the actual build `command`.

Copy and hash executable outputs immediately after a successful Cargo build, before another build can overwrite a mutable target. The consuming manifest must use those exact pinned paths, not an unrelated later copy. Source-set additions, source drift, executable drift, missing compiler records and altered build logs are refusals. These cooperative local records are not signed compiler/hostile-writer execution attestation. A successful build receipt is not a substitute for complete tests or live qualification.

## Finite offline qualification

The authored input fixture is retained in the REE worktree under `.agent-work/ree/runtime-handoff-live-002`. It provides finite recorded examples and a deliberately scripted lookup worker; it is not an AI-model qualification. The qualifier uses current-checkout REE Python helpers and Research workloads, and the newly built native artifacts—not the old standalone Factory/Research source manifests.

```text
python -B scripts/verify_ghost_system.py --ree-root ABSOLUTE_REE_FIXTURE_CHECKOUT --component-build ABSOLUTE_COMBINED_BUILD_JSON --output NEW_ABSOLUTE_OUTPUT --allow-trusted-local-fixtures
```

This exercises the actual REE export → native Research study → explicit Factory approval → native Factory candidate/checks → native REE comparison → independent readback, including refusal, drift and replay controls. It also checks that the combined Research executable still exposes `init --harness-policy`. That CLI check preserves the surface; Harness2's actual consuming tests/journeys remain separate required gates.

Qualification outputs are create-only. Keep failed/interrupted runs and their raw artifacts; use a new output directory for a new attempt. Never rewrite old passing/failed receipts to describe the new tree.

## Required acceptance and remaining work

Before calling a harmonized checkpoint accepted: run the complete combined Rust workspace suite, strict Clippy/format, complete Factory/REE Python consumers, Research Python consumers, bridge consumers, Harness2 consuming journeys and the actual finite system journey, then review the exact resulting source hashes. No source-only review, help probe, isolated test replay or build launch is completion.

The operator console and supervised-repository review branches are independently owned and are not imported by this integration. Existing unrelated main/REE/Research files, stashes and feature branches remain preserved. Publishing, deployment, model installation and later REE/scientific milestones require their own scope and acceptance.
