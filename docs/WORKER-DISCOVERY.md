# Worker discovery (T10c)

`ghost-cli workers list` inventories known coding CLI filenames without executing them. This is **discovery, not readiness or automatic dispatch**. Local Windows GNU qualification is recorded in `tasks/plan.md`; Unix execution and hosted CI are not claimed.

## Interface

```bash
ghost-cli workers list
ghost-cli workers list --search-dir 'C:/approved/tools' --search-dir 'C:/another/tools'
```

The command returns JSON, needs no Ghost server, and reads no provider credentials or agent configuration. Explicit absolute `--search-dir` values replace PATH and all fallback roots. No installation, recursive scanning, `--version` execution, model call or worker selection occurs.

## Known CLI catalog

Catalog order is stable; OpenCode and Hermes retain their original positions and adapter hints. Additional entries have `adapter_hint: null` because adding inventory must not invent a Ghost adapter.

- OpenCode: `opencode` — [official CLI](https://opencode.ai/docs/cli/).
- Hermes: `hermes` — [official CLI](https://hermes-agent.nousresearch.com/docs/user-guide/cli/).
- Claude Code: `claude` — [setup](https://code.claude.com/docs/en/setup).
- Codex: `codex` — [official CLI](https://developers.openai.com/codex/cli).
- Pi coding agent: `pi` — [current quickstart](https://pi.dev/docs/latest/quickstart) and [legacy standalone/npm installation](https://github.com/badlogic/pi-mono/tree/main/packages/coding-agent). Both use the `pi` command; inventory does not distinguish releases or forks.
- OpenClaw: `openclaw` — [installation](https://docs.openclaw.ai/install). A general agent/gateway CLI, not yet a Ghost coding adapter; finding it does not establish gateway status or coding capability.
- Cursor coding agent: `cursor-agent`; current `agent` name is treated as ambiguous — [installation](https://cursor.com/docs/cli/installation). The `cursor`/`Cursor.exe` editor launcher is deliberately excluded.
- Grok Build: `grok` — [official overview](https://docs.x.ai/build/overview) and [CLI reference](https://docs.x.ai/build/cli/reference).
- Gemini CLI: `gemini` — [official repository](https://github.com/google-gemini/gemini-cli).
- Aider: `aider` — [installation](https://aider.chat/docs/install.html).
- Goose CLI: `goose` — [installation](https://block.github.io/goose/docs/getting-started/installation). The desktop app alone is not a CLI readiness receipt.
- Continue CLI: `cn` — [official CLI guide](https://docs.continue.dev/guides/cli).
- Amp: `amp` — [official CLI](https://ampcode.com/docs/cli). Platform support, including WSL notes, remains an adapter-qualification question.
- Qwen Code: `qwen` — [official repository](https://github.com/QwenLM/qwen-code).
- GitHub Copilot CLI: `copilot` — [getting started](https://docs.github.com/en/copilot/how-tos/copilot-cli/cli-getting-started). This is not the older `gh copilot` extension.
- Cline CLI: `cline` — [installation](https://docs.cline.bot/getting-started/installing-cline#cli). An IDE extension without a CLI executable does not count.

### Shared `agent` name

Cursor currently documents `agent`, but [Grok's official installer](https://x.ai/cli/install.ps1) also installs an `agent` launcher. Other programs may use the same name. Inventory retains these potential Cursor-name candidates with `name_match: "ambiguous"`; a generic-only Cursor record has `status: "ambiguous"`, **not** `discovered`. No product identity, compatibility or readiness is established. `cursor-agent` is a more specific catalog-name match, still not authenticated. Readiness qualification must resolve the actual product before any launch.

## Search and platform behavior

Default roots are PATH, followed by fixed common layouts derived from application-data/user-home environment values:

- Windows: `%APPDATA%/npm`, `%APPDATA%/npm/node_modules/opencode-ai/bin`, `%LOCALAPPDATA%/hermes/hermes-agent/venv/Scripts`, `%USERPROFILE%/.local/bin`, `%USERPROFILE%/.grok/bin`, `%USERPROFILE%/.openclaw/bin`.
- Unix: `$HOME/.local/bin`, `$HOME/.opencode/bin`, `$HOME/.hermes/hermes-agent/venv/bin`, `$HOME/.grok/bin`, `$HOME/.openclaw/bin`.

These are fallback layouts, not exhaustive installers. Home-local binaries cover common Claude/Cursor/Aider installs; npm shims cover global npm tools; Grok/OpenClaw private prefixes have fixed fallback roots. Custom npm/pnpm/Bun prefixes, virtual environments, extracted Pi archives and other locations are found when on PATH or supplied explicitly. Ghost does not invoke package managers, traverse WSL, inspect IDE extensions or crawl version directories.

- PATH uses `std::env::split_paths`, including Windows delimiters/quoting.
- Windows checks exact known names with `.exe`, `.cmd`, `.bat`, `.ps1` and extensionless shell-wrapper variants; arbitrary PATHEXT additions do not extend the catalog. Kinds are `native`, `cmd_shim`, `bat_shim`, `powershell_shim`, `shell_shim`.
- Unix checks exact extensionless names and executable mode bits.
- Filename kind is not verified file format, product authenticity, a working interpreter or an approved launch configuration.
- Metadata excludes directories. Canonical paths deduplicate candidates while encounter order is retained; Windows results may use extended-length `\\?\` paths.
- Distinct installations remain visible. No preferred candidate is selected.

## JSON contract, limits and errors

Schema version 1 has an ordered `workers` array. Each candidate records input `path`, canonical `resolved_path`, source (`path`, `explicit`, `known_installation`), filename `kind` and `name_match` (`catalog_name` or `ambiguous`). `catalog_name` means only that the filename is more specific, not that the product is trusted.

Every worker retains `version: null`, `readiness: "unprobed"`, `adapter_status: "not_qualified"`; top-level `probed` is false. Status is `not_found`, `discovered` (specific filename found) or `ambiguous` (generic matches only). Only OpenCode/Hermes have intended existing custom-protocol adapter hints, which still require explicit configuration and conformance. Consumers must not assume the catalog always has two entries or treat a null hint as an executable adapter.

Maximum inputs: 128 roots and 32,768 encoded bytes. Explicit roots are checked before filesystem lookup; PATH is bounded before splitting; fallback/combined roots are bounded before metadata. Empty/relative/network/device implicit roots are excluded. Explicit relative/network/device roots and oversized inputs reject the request. Duplicate roots still consume the budget. An existing file used as a root is an error. Filesystem/canonicalization/serialization failures return nonzero with no partial success JSON.

Direct UNC/device inputs are rejected lexically before filesystem operations. **This is not a network sandbox:** local symlinks, junctions, mapped drives and stalled filesystems can lead elsewhere or block. Filesystem call count is bounded, not wall-clock duration.

## Still separate work

- T10b/T10d: real adapter conformance, supported versions, executable/config identity, authentication, bounded real-tool readiness and expiry.
- T10e: deterministic approval/cost/capability-bound selection and dispatch.
- T8/T9/T11 and product milestones: recovery, isolated execution, whole-app orchestration and GitHub PR handling.

Existing `run --runtime custom:... --worker-program ...` remains explicit. Finding more CLIs does not make Ghost able to use them automatically.

The separate opt-in [`workers probe` conformance harness](WORKER-PROBE.md) tests
an explicitly approved custom-protocol program in a disposable retained workspace.
It never launches inventory candidates automatically and always leaves readiness
unqualified. It is not full T10b/T10d adapter or live-model qualification.

## Filesystem research

[Rust PATH splitting](https://doc.rust-lang.org/std/env/fn.split_paths.html), [metadata](https://doc.rust-lang.org/std/fs/struct.Metadata.html), [canonicalization](https://doc.rust-lang.org/std/fs/fn.canonicalize.html), [Unix permission bits](https://doc.rust-lang.org/std/os/unix/fs/trait.PermissionsExt.html), [Microsoft executable lookup/PATHEXT](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/where), [Claude local-bin troubleshooting](https://code.claude.com/docs/en/troubleshoot-install), [Grok installer](https://x.ai/cli/install.sh), [OpenClaw prefix installer](https://docs.openclaw.ai/install/installer#install-clish).
