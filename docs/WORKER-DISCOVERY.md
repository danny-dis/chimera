# Worker discovery (T10c)

Status: implemented and locally qualified on Windows GNU. This is non-executing inventory, not agent readiness or automatic dispatch. Final source-bound qualification and immutable-binary proof are recorded in the current `tasks/plan.md` checkpoint; Unix-specific execution and hosted CI are not claimed.

## Interface

```bash
ghost-cli workers list
ghost-cli workers list --search-dir 'C:/approved/tools' --search-dir 'C:/another/tools'
```

`workers list` is local and returns JSON. Explicit absolute `--search-dir` values replace default search roots. It does not require a Ghost server and does not read provider credentials. All candidates stay unprobed; installed version and compatibility are not inferred from filenames.

Default roots are PATH followed by a fixed set of common OpenCode/Hermes installation directories derived from user-home/application-data locations:

- Windows: `%APPDATA%/npm`, `%APPDATA%/npm/node_modules/opencode-ai/bin`, `%LOCALAPPDATA%/hermes/hermes-agent/venv/Scripts`.
- Unix: `$HOME/.local/bin`, `$HOME/.opencode/bin`, `$HOME/.hermes/hermes-agent/venv/bin`.

These are fallback layouts, not an exhaustive installer search. Other approved locations can be supplied explicitly. No recursive search or installation occurs. Empty and relative implicit roots are excluded to avoid current-directory discovery. Explicit relative roots, oversized inputs and network/device roots are rejected rather than silently changing the request.

The initial catalog is deliberately limited to OpenCode and Hermes. Adapter hints identify their intended existing custom-protocol connection, not a qualified adapter. Additional tools require explicit catalog/adapter work. Finding a filename is neither proof of authenticity nor authorization to execute it.

## Platform behavior

- PATH is parsed with `std::env::split_paths`, preserving platform delimiters and Windows quoting.
- Windows inventory checks fixed known `.exe`, `.cmd` and `.bat` names. Executables and shell shims are labeled separately; arbitrary PATHEXT additions do not extend the allowlist.
- Unix inventory checks the exact extensionless name and executable permission bits.
- File metadata rejects directories. Canonical paths resolve symlinks for deduplication; Windows canonical paths may use extended-length `\\?\` syntax. Reported candidate identities are not ready-to-spawn launch configurations.
- Search order is deterministic; all distinct installations are retained. Listing does not choose a preferred worker or silently replace a pinned one.
- Bounds limit search roots and input size, not filesystem-call wall-clock time. Mapped/stalled filesystems may block metadata operations; this feature is not a sandbox or a hard-deadline filesystem scanner.

## Output and bounds

The schema-versioned JSON has a `workers` array with OpenCode and Hermes records. Each retains all distinct candidates with input `path`, canonical `resolved_path`, source (`path`, `explicit`, or `known_installation`) and filename kind (`native`, `cmd_shim`, or `bat_shim`). Kind describes an executable/shim filename, not an authenticated binary format or working CLI.

Every record has `version: null`, `readiness: "unprobed"`, and `adapter_status: "not_qualified"`; the top-level `probed` flag is false. `adapter_hint` names a custom-protocol connection that still needs explicit configuration/conformance. No candidate is selected automatically. Input/filesystem/serialization errors return nonzero with no partial JSON inventory.

The maximum is 128 search roots and 32,768 encoded input bytes. Explicit roots are checked before cloning/lookup; PATH is bounded before splitting; fallback inputs and combined roots are checked before metadata operations. Duplicate supplied roots still consume the input budget. Implicit empty/relative/network/device roots are excluded, not resolved against the working directory. An existing file used as a root is an error rather than a successful empty inventory.

## Explicitly not implemented here

- Executing `--version`, authenticating, calling a model or using tools through an agent.
- Establishing supported version ranges, readiness expiry or executable trust.
- Worker selection, automatic fallback or dispatch from discovered paths.
- New adapters, enforced isolation, app orchestration or GitHub PR handling.

Those are T10b/T10d/T10e or later safety/product milestones. Existing `run --runtime custom:... --worker-program ...` configuration remains explicit.

## Research

- [Rust PATH splitting](https://doc.rust-lang.org/std/env/fn.split_paths.html): platform-specific parsing and Windows unquoting.
- [Rust file metadata](https://doc.rust-lang.org/std/fs/struct.Metadata.html): regular-file type checks.
- [Rust canonicalization](https://doc.rust-lang.org/std/fs/fn.canonicalize.html): absolute resolved paths and Windows extended-path caveat.
- [Unix permission bits](https://doc.rust-lang.org/std/os/unix/fs/trait.PermissionsExt.html).
- [Microsoft `where`](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/where): PATHEXT lookup; Ghost intentionally uses a fixed suffix catalog and no implicit current-directory lookup.
- [OpenCode CLI](https://opencode.ai/docs/cli/) and [Hermes CLI](https://hermes-agent.nousresearch.com/docs/user-guide/cli/): non-interactive execution is separate from executable discovery. OpenCode's current docs advertise v2; retained v1.18.34 evidence does not qualify v2.
