# Final native specification and quality review

## Verdict: PASS

No HIGH blocker found in the shared Windows Job Object host, its shell integration, or the new LSP launch integration. This is a static source review, not an independently executed native test certification.

## Reviewed contract

The supplied scope requires one shared, atomic Windows launch owner; target execution only after Job Object ownership is established; descendant cleanup through the private Job Object handle; no process-name killing or reinstated process-table polling; host isolation from target `NODE_OPTIONS`; preserved shell escaping and LSP stdio; bounded shell cancellation settlement; and shipping the CJS host with the LSP package.

## Findings and evidence

### Atomic ownership and fail-closed launch

- `packages/chimera-lsp/src/windows-owned-process-host.cjs:7-16` creates an unnamed Job Object with null security attributes, configures `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, and assigns the current host process before parsing or spawning the target.
- The allocation, limit configuration, and assignment are checked together. Any failure enters the startup-error exit path rather than falling back to an unowned target (`windows-owned-process-host.cjs:16,32-34`).
- Target creation occurs only afterward (`windows-owned-process-host.cjs:24-28`). The private, non-inheritable handle remains owned by the host until process exit; neither launch branch exposes it to the target. Target exit causes host exit (`windows-owned-process-host.cjs:31`).
- The host contains no parent-birth monitor or process-table polling. No such monitor should be restored on the basis of this review.

### Shared implementation and launch fidelity

- `packages/chimera-lsp/src/windows-owned-process.ts:3-8` provides one launch descriptor for the Node host, transports command and arguments through JSON, and disables verbatim argument handling for that outer launch.
- Both consumers use the shared helper: `packages/chimera-lsp/src/connection.ts:71-77` and `packages/chimera-tools/src/tools/shell.ts:174-189`. There is no duplicate native Job Object implementation in these paths.
- The shell preserves its existing `cmd.exe /d /s /c` command shape, with target-side verbatim arguments enabled while the JSON-bearing host launch remains normally escaped (`shell.ts:175-186`; `windows-owned-process-host.cjs:26-27`).
- Explicit `.cmd`/`.bat` targets use the installed execa dependency rather than custom batch escaping; other targets use `child_process.spawn` with inherited stdio (`windows-owned-process-host.cjs:24-28`). Spawn errors and exits have explicit handlers, and the execa promise has a rejection observer (`windows-owned-process-host.cjs:29-34`).

### Host environment isolation

- The shell removes every case-insensitive `NODE_OPTIONS` key from the host environment, disables execa environment extension, and passes the selected target value through the payload (`shell.ts:177-187`).
- LSP performs the same case-insensitive host-environment removal and payload transfer (`connection.ts:72-76`).
- The host restores the payload value only in the target environment, validating its type before launch (`windows-owned-process-host.cjs:19-23`). Target Node preload options therefore do not run before the host establishes its Job Object.

### LSP protocol and cleanup integration

- LSP retains configured cwd and environment handling, disables shell execution, and gives the host three pipe-backed streams (`connection.ts:64-81`). The target inherits those streams directly, while the host's own diagnostics go to stderr (`windows-owned-process-host.cjs:25-33`).
- JSON-RPC continues to read stdout and write stdin (`connection.ts:51-57`). No host status messages are inserted into the protocol stream.
- Existing startup error/exit races, connection disposal, late-factory cleanup, and Windows tree-cleanup routing remain connected (`connection.ts:83-155,167-171`). The underlying native snapshot/held-handle implementation was not independently reviewed in this bounded pass.

### Shell settlement and ownership targeting

- Windows cancellation targets the owned subprocess handle through `subprocess.kill('SIGKILL')`, not a process-name search or an unverified PID selected from a global process list (`shell.ts:115-123`).
- The shell awaits both execa settlement and the subprocess `close` event before interpreting the outcome (`shell.ts:200,216-220`).
- Abort/timeout invokes owned-tree termination and starts a one-second cleanup deadline; the race reports failure if settlement does not complete, and timers/listeners are removed in `finally` (`shell.ts:203-219,249-252`). This avoids silently reporting a settled cancellation while inherited pipes still prevent closure.

### Packaging and quality

- `packages/chimera-lsp/package.json:12-20,23` publishes `dist` and explicitly copies `windows-owned-process-host.cjs` into it during build. The inspected dist host and helper reflect the source launch design.
- Required host dependencies are declared in the owning package (`package.json:29-33`).
- The shared descriptor and single-purpose native host are small and reusable. The simplification removes a polling mechanism rather than moving it into another abstraction. No additional process monitoring, generic launcher framework, or custom shell-escaping implementation is warranted.

## Verification boundary

No runtime commands, test execution, native API probing, or network access were performed. No source files were modified. Four direct file-read requests were made, including one unsuccessful request for `packages/chimera-core/src/tools/shell.ts`; source searches located the actual shell implementation under `packages/chimera-tools` and supplied the host/helper content.

The supplied context reports passing shell and raw-spawn SIGKILL owner-death controls without a monitor, plus a clean-consumer shell positive. Those results were not re-executed or their logs independently inspected here. The verdict accepts that supplied runtime evidence and adds source-level review of the shared LSP launch.

Job-backed LSP launch can legitimately strengthen descendant-death behavior. A fault test expecting a descendant to remain alive may need its expectation reconciled with the new ownership contract; this is not evidence that polling should return. No particular test failure is asserted by this report.

## Deliverable

Only this review report was written. HIGH blockers: none identified within the reviewed scope.
