# LongCat Safety Research — Safe Tool Execution, Permissions, and Containment

Research date: 2026-10-11 (E. Africa Standard Time, UTC+03:00). Audited HEAD: `0624d6b` on `feat/chimera-next-generation-coding-agent`.
WIP worktree: `.worktrees/daily-tools` on `harden/daily-tools` (3 source files, 5 test files modified/new vs HEAD).

## Scope

Inspect safe tool execution, permissions across surfaces, inherited environment, workspace path/junction
containment, and child-process tree cancellation. Assess existing WIP repairs rather than reimplement.
Identify Windows-specific gaps and deterministic harmless probes. No source edits made.

## Primary sources (retrieved 2026-10-11)

- S1: OpenCode Permissions — https://opencode.ai/docs/permissions/ — allow/ask/deny; auto mode
  preserves deny; granular rules by tool input; external_directory; doom_loop guard; .env denied by default.
- S2: Codex Agent Approvals & Security — https://learn.chatgpt.com/docs/agent-approvals-security —
  two layers: sandbox (what agent can do) + approval policy (when to ask); network off by default in
  workspace-write; cloud containers have setup-phase network then agent-phase offline.
- S3: Node child_process — https://nodejs.org/api/child_process.html — detached on POSIX makes child
  a process group leader; kill(-pid) kills group; subprocess.kill() signals only direct child;
  env defaults to process.env; timeout kills direct child only on Windows.

## WIP repair assessment (daily-tools worktree)

### path-restrictions.ts (+68/-8) — SAFE TO INTEGRATE

Changes:
1. Constructor fail-closed: realpathSync(EACCES/EPERM) sets workspaceUnresolvable=true, all paths denied.
   ENOENT still legitimate (not-yet-created target). Correct: ENOENT is not a security failure.
2. getCanonicalRoot() added — returns realpath of workspace root for canonical cwd resolution.
3. isSymlinkEscaping rewritten: ENOENT walk checks ancestor chain; existsSync(false) no longer
   misinterpreted as ENOENT. Fixes the EACCES-as-ENOENT vulnerability.

Additive only. No API change. All existing callers unaffected.

### shell.ts (+150/-37) — SAFE WITH ONE CAVEAT

Changes:
1. cwd containment: replaced string startsWith with PathRestrictionEngine.isPathAllowed(). Fixes
   sibling-prefix attack (workspace `repo` accepting `repo-extra`).
2. Canonical root resolution via getCanonicalRoot() — junction/alias workspace roots now accepted.
3. Env isolation: blocklist → allowlist model. SAFE_ENV_ALLOWLIST (24 vars) for inherited process.env;
   EnvironmentFilter (blocklist) for explicit params.env. extendEnv: false.
4. Child tree kill: ownedTreeKill() — taskkill /T /F /PID on Windows, kill(-pid) on POSIX. No global
   name kill. Correct: kills only the owned tree.
5. Abort/timeout: onAbort listener + setTimeout(timeout+150) both fire treeKill before awaiting.
   execa's own timeout NOT passed (would kill cmd.exe before treeKill fires). This is correct.
6. detached: !isWindows — POSIX gets process group isolation for kill(-pid); Windows relies on
   taskkill /T. Comment says "On Windows we run the child in its own process group (detached)" but
   code says detached:false on Windows. Comment is wrong, code is correct.

Caveat: SAFE_ENV_ALLOWLIST is restrictive. Common build env vars (JAVA_HOME, GOPATH, CARGO_HOME,
MAVEN_HOME, ANDROID_HOME, GOROOT, etc.) are NOT in the allowlist. Builds needing these will fail.
Escape hatch: user passes env: { JAVA_HOME: '...' } via params, which goes through EnvironmentFilter
(blocklist) and allows it. But this is not discoverable. This is a P1 gap, not a blocker.

### tool-executor.ts (+134/-37) — SAFE TO INTEGRATE

Changes:
1. Permission checked BEFORE hooks (originalDecision). Hooks cannot mutate params to bypass deny.
2. Approval obtained BEFORE hooks run. Hook cannot erase an ask by mutating params into allow.
3. Abort checks at 5 points: before hooks, after loadFromWorkspace, after runPreHooks, before execute,
   before overwrite retry. All return { success: false, error: 'Execution cancelled' }.
4. promptForApproval() extracted as shared method — used by initial dispatch, post-hook re-check, and
   overwrite retry. All three route through the same boundary.
5. Overwrite retry now routes through same authorization boundary (deny/ask/allow). Never a direct
   registry bypass.

No API change. promptAsk/setAutoApprove signatures unchanged. promptForApproval is private.

## Remaining gaps and minimal fixes

### P0 — should fix before daily driving

**Gap 1: edit.ts and skill.ts path containment still vulnerable to sibling-prefix attack.**
- edit.ts:13 and edit.ts:382 use `resolved.startsWith(path.resolve(workspaceRoot) + path.sep)`.
- skill.ts:13 same pattern.
- Workspace `repo` accepts `repo-extra/file.txt` — same class of bug shell.ts was fixed for.
- Suggested fix: replace startsWith with PathRestrictionEngine.isPathAllowed(). ~6 lines per file.
- Files: packages/chimera-tools/src/tools/edit.ts, packages/chimera-tools/src/tools/skill.ts

**Gap 2: CLI router installs allow-all permission callback.**
- buildRunContext (cli-router.ts:349-353) installs a callback returning allow for every tool, no policy
  engine. Only the one-shot route attaches a permission engine. TUI/REPL/workers have no policy.
- This is outside the tools WIP scope. The tools WIP cannot fix this. CLI controller to address.
- Not a tools-package gap — recorded for completeness.

**Gap 3: execa cancelSignal not passed in shell.ts.**
- The WIP uses its own onAbort listener + treeKill + cancelled flag. This works, but execa itself
  has no knowledge of the abort signal. If execa adds internal signal handling in the future, it may
  conflict with the manual listener.
- Suggested fix: add `cancelSignal: context.signal` to execa options. 1 line. Harmless if signal is undefined.

### P1 — should fix

**Gap 4: SAFE_ENV_ALLOWLIST too restrictive for common build tools.**
- Missing: JAVA_HOME, GOPATH, GOROOT, CARGO_HOME, MAVEN_HOME, GRADLE_HOME, ANDROID_HOME, SDKMAN_DIR,
  NVM_DIR, PYENV_ROOT, CONDA_PREFIX, VIRTUAL_ENV, npm_config_*, PNPM_HOME.
- Fix: add common build/tool paths to SAFE_ENV_ALLOWLIST. ~10 lines. Or make allowlist configurable
  via env var CHIMERA_ENV_ALLOWLIST (comma-separated).
- File: packages/chimera-tools/src/tools/shell.ts

**Gap 5: Await hang risk after treeKill.**
- If taskkill/kill does not kill the process (zombie, ignored SIGKILL), `await subprocess` hangs forever.
- Fix: after treeKill, race the await against a short timeout (e.g., 500ms). If timeout wins, return
  the cancelled/timed-out result. ~5 lines.
- File: packages/chimera-tools/src/tools/shell.ts

### P2 — nice to have

**Gap 6: shell.ts comment says "On Windows we run the child in its own process group (detached)"**
but code says `detached: !isWindows` (false on Windows). Comment is wrong. Fix comment. 1 line.

**Gap 7: No test for filterEnv blocking a secret in explicit params.**
- controller-tools-spec-gaps.test.ts tests env isolation via process.env sentinel, but not explicit
  params.env with a secret name. Add a test: pass env: { AWS_SECRET_ACCESS_KEY: 'x' } and verify
  it is filtered. ~15 lines.

**Gap 8: No test for buildChildEnv dropping non-allowlisted inherited var.**
- The env sentinel test (CHIMERA_SPEC_ENV_SENTINEL) covers this implicitly. Already adequate.

## Windows-specific gaps

1. **taskkill.exe availability**: ownedTreeKill uses spawnSync('taskkill.exe', ...). If taskkill.exe is
   not in PATH (e.g., minimal Windows container), the kill silently fails (caught by try/catch).
   Mitigation: use absolute path `C:\Windows\System32\taskkill.exe` or fall back to `process.kill(pid)`.
   Low probability but deterministic. Fix: 2 lines.

2. **Windows process group semantics**: On Windows, cmd.exe and children share a process group by
   default. taskkill /T /F /PID kills the tree. This is correct. No detached needed. Verified by
   controller-trust-boundary.test.ts on this host.

3. **Junction test**: controller-trust-boundary.test.ts:84 creates a junction via
   `fs.symlinkSync(real, alias, process.platform === 'win32' ? 'junction' : 'dir')`. This is correct
   for Windows. No gap.

4. **No Windows-specific env isolation test**: The env sentinel test uses CHIMERA_SPEC_ENV_SENTINEL
   which is not a Windows-only var. A test with a Windows-only inherited var (e.g., SYSTEMROOT)
   would be more realistic but not necessary — the mechanism is platform-independent.

## Deterministic harmless probes (from WIP test files)

All probes are non-destructive and use temporary directories:

1. **EACCES ancestor denial** (controller-tools-spec-gaps.test.ts:22): mock realpathSync to throw
   EACCES for a path prefix, verify engine denies that path but allows a legitimate sibling.

2. **Ask-before-hooks** (controller-tools-spec-gaps.test.ts:40): register a tool with ask permission,
   provide a hook that mutates params to 'allowed', verify hook is never called and tool is denied.

3. **Overwrite retry authorization** (controller-tools-spec-gaps.test.ts:64): write_file fails with
   "overwrite is false", retry with overwrite:true is denied by callback, verify run called once.

4. **Timeout tree kill** (controller-tools-spec-gaps.test.ts:81): spawn parent→leaf with 120s
   timeout, set shell timeout to 20s, verify both PIDs are dead after timeout fires.

5. **Env isolation** (controller-tools-spec-gaps.test.ts:116): set process.env sentinel, run child
   that prints sentinel, verify NOT_FOUND in output.

6. **Cancellation tree kill** (controller-trust-boundary.test.ts:29): spawn parent→leaf, abort
   controller, verify both PIDs dead.

7. **EACCES root denial** (controller-trust-boundary.test.ts:16): mock realpathSync to throw
   EACCES for root, verify isPathAllowed(root) is false.

8. **EACCES target denial** (controller-trust-boundary.test.ts:65): mock realpathSync to throw
   EACCES for existing target, verify isPathAllowed returns false.

9. **Junction workspace** (controller-trust-boundary.test.ts:78): create junction, run shell with
   junction as workspaceRoot, verify command executes.

10. **Actual cancellation** (controller-trust-boundary.test.ts:94): start child, abort, verify
    exitCode != 0 and stderr matches /cancel/i.

11. **Cancellation during hook loading** (controller-trust-boundary.test.ts:118): abort inside
    loadFromWorkspace, verify hooks and tool are never called.

12. **Denied after coercion** (controller-authorized-args.test.ts:40): policy denies overwrite=true,
    pass overwrite:'true' (string), verify coerced to boolean true and denied.

13. **Denied schema default** (controller-authorized-args.test.ts:46): policy denies overwrite=true,
    schema default is true, pass {}, verify denied.

14. **Authorized coerced false** (controller-authorized-args.test.ts:52): policy denies overwrite=true,
    pass overwrite:'false', verify coerced to false and allowed.

15. **Unchanged ask** (controller-authorized-args.test.ts:59): policy returns 'ask', auto-approve on,
    verify tool_call_requested emitted once and run called once.

16. **Retry abort** (controller-authorized-args.test.ts:70): policy aborts signal on retry, verify
    run called once and result is failure.

## Test gaps (not covered by WIP)

- No test for filterEnv blocking a secret in explicit params.env (Gap 7 above).
- No test for ownedTreeKill when subprocess.pid is undefined.
- No test for detached option on POSIX (Linux CI needed).
- No test for extendEnv:false actually preventing inheritance (implicitly covered by env sentinel).
- POSIX descendant-reap branch implemented but only Windows exercised on this host. Needs Linux CI.

## File ownership list for implementation

| File | Owner | Action | Risk |
|------|-------|--------|------|
| packages/chimera-tools/src/permission/path-restrictions.ts | tools-worker | Integrate WIP as-is | LOW — additive, fail-closed |
| packages/chimera-tools/src/tool-executor.ts | tools-worker | Integrate WIP as-is | LOW — additive, pre-hook gate |
| packages/chimera-tools/src/tools/shell.ts | tools-worker | Integrate WIP + fix Gaps 3,4,5,6 | MEDIUM — env allowlist may break builds |
| packages/chimera-tools/src/tools/edit.ts | tools-worker | Fix Gap 1 (startsWith → isPathAllowed) | LOW — 6 lines |
| packages/chimera-tools/src/tools/skill.ts | tools-worker | Fix Gap 1 (startsWith → isPathAllowed) | LOW — 6 lines |
| packages/chimera-tools/src/__tests__/controller-tools-spec-gaps.test.ts | tools-worker | Integrate as-is | LOW — new test |
| packages/chimera-tools/src/__tests__/controller-trust-boundary.test.ts | tools-worker | Integrate as-is | LOW — new test |
| packages/chimera-tools/src/__tests__/controller-authorized-args.test.ts | tools-worker | Integrate as-is | LOW — new test |
| packages/chimera-tools/src/__tests__/trust-boundary.test.ts | tools-worker | Integrate as-is | LOW — new test |
| packages/chimera-tools/src/__tests__/.hermes-tmp.MnOYkL | tools-worker | Delete (0-byte stale temp) | LOW |
| packages/chimera-cli/src/cli-router.ts | cli-worker | Fix Gap 2 (allow-all callback) | HIGH — outside tools scope |

## Verified vs merely exported

- PathRestrictionEngine: fully implemented, fail-closed, used by shell.ts and (after fix) edit/skill.
- EnvironmentFilter: fully implemented, blocklist, used for explicit params.env.
- ownedTreeKill: fully implemented, tested on Windows, POSIX branch needs Linux CI.
- ToolExecutor promptForApproval: fully implemented, tested, all three call sites route through it.
- SAFE_ENV_ALLOWLIST: implemented, tested, but too restrictive for daily builds (Gap 4).
- CLI permission engine: NOT implemented in buildRunContext (Gap 2). Tools WIP cannot fix.

## Key blockers

1. **edit.ts / skill.ts path containment** — sibling-prefix attack still open. Must fix before daily driving.
2. **CLI allow-all permission callback** — outside tools scope, blocks daily-driver readiness.
3. **SAFE_ENV_ALLOWLIST too restrictive** — will break builds needing JAVA_HOME, GOPATH, etc. Must expand
   or make configurable.
4. **Await hang risk** — if treeKill fails, shell tool hangs forever. Must add race timeout.
5. **POSIX descendant-reap** — implemented but not exercised on Linux. Needs CI verification.

## No superiority claims

This report assesses existing WIP repairs against primary-source security principles. No claim that
Chimera's approach is superior to OpenCode or Codex. The WIP repairs are sound and should be integrated
with the minimal fixes listed above. Remaining gaps are precise and bounded.
