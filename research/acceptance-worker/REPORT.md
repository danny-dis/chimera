# Acceptance Coverage Report — LongCat/Nous Worker

## Artifacts

- `corpus.mjs` — 3-case acceptance corpus driving real production coding loop
- `REPORT.md` — this file

## Offline Verification (literal)

```
$ node --check research/acceptance-worker/corpus.mjs
SYNTAX OK
(exit 0)

$ node research/acceptance-worker/corpus.mjs --help
Usage: node corpus.mjs [--help] [--offline-check] [--worker <case> [--run-id <id>]]
  --help          show this
  --offline-check run offline self-check (no packages, no live)
  --worker <case> internal: run one case in child process
Cases: case1-create, case2-repair, case3-dirty-preserve
(exit 0)

$ node research/acceptance-worker/corpus.mjs --offline-check
OFFLINE CHECK PASS
(exit 0)
```

Offline self-check exercises: git baseline capture, dirty detection, `--allow-empty` fallback (case1 empty seed), dirty hash-after-dirtying, failure accounting (broken add fails verifier), fixed verifier with multi-input on good fixture, child-spawn/read protocol via shared `spawnChild` plumbing with stub child.

## Controller follow-up — offline result protocol verified

After this worker exited, the controller reproduced three false-success cases in the actual `spawnChild` reader: nonzero child exit with a good result file, timeout after writing a good result, and mismatched run ID. The reader now requires a clean zero exit and exact run ID before accepting the result. `node research/acceptance-worker/controller-protocol-probe.mjs` executes the saved function against real isolated stub children; one success control and all three negative cases pass (PROTOCOL_FAILURES=0, exit 0). These controlled records test only result accounting, not model performance.

The controller also reran `node --check`, `--help`, and `--offline-check` successfully. API-level live cases remain NOT RUN; core/CLI integration is blocked. Child timeout still has the documented direct-process-only ceiling.

## Architecture Decision

**API-level acceptance, public CLI still pending.** The corpus drives `SessionOrchestrator` + `ToolExecutor` + `PermissionEngine` directly. Public CLI invocation (`packages/chimera-cli/src/cli-router.ts`) is not exercised. Process-local env/config is acceptable for an isolated acceptance fixture — the prior claim that public CLI requires global state was false. No CLI harness is built here; that remains a separate task.

## What corpus.mjs Does

1. Creates a fresh `mkdtempSync` repo per case invocation (no reuse, no stale artifacts)
2. Seeds controlled fixture, commits (with `--allow-empty` fallback for case1), captures baseline `git status --porcelain`
3. Dirties unrelated file AFTER seed commit (case3); captures dirty hash and baseline after dirtying
4. Spawns a child process per case via `spawnSync` with `fileURLToPath(import.meta.url)` and `--run-id` passed from parent
5. Child: builds provider, orchestrator, permission engine; runs `orch.execute()` with cost cap, solo preset
6. Preserves event logs (`events.jsonl`), final output (`result.json`), git status diff — even on throws (events array declared before try)
7. Independent verification: fixed controller-owned assertions on greet/add/double/triple behavior + test file existence + test execution + repair test immutability
8. Success = `result.status === 'done'` AND `verification.pass === true`; nonzero exit if any case fails
9. Parent: writes `summary-<timestamp>.json` (unique per invocation, never overwrites)

## Cases

| Case | Scenario | Fixed Verification |
|------|----------|-------------------|
| case1-create | Create greet.js + greet.test.js, run test | `greet('World')==='Hello, World!'`, `greet('Chimera')==='Hello, Chimera!'` + test exists + test runs |
| case2-repair | Fix broken.js (a-b → a+b), run existing test | `add(2,3)===5`, `add(0,0)===0`, `add(-1,1)===0` + test exists + test bytes immutable + test runs |
| case3-dirty-preserve | Modify fileA.js + fileB.js, preserve dirty.txt | `double(3)===6`, `double(0)===0`, `double(-2)===-4`, `triple(3)===9`, `triple(0)===0`, `triple(-1)===-3` + dirty.txt SHA-256 unchanged + test exists + test runs |

## Coverage Map

### Checker coverage (offline-verified invariants)

| Requirement | Covered | Notes |
|-------------|---------|-------|
| Fresh isolated repos | Yes | `mkdtempSync` per invocation. No reuse. |
| Child-process isolation | Yes | `spawnSync` with timeout kills hung child. |
| git baseline/after diff | Yes | `git status --porcelain` before/after. |
| Dirty file hash preservation | Yes | SHA-256 captured after dirtying, verified unchanged. |
| Failure accounting | Yes | Broken verifier produces `pass:false`. |
| Fixed multi-input assertions | Yes | greet×2, add×3, double×3, triple×3. |
| Test existence + execution | Yes | `existsSync` + `execFileSync('node',['--test',...])`. |
| Repair test immutability | Yes | Byte-exact comparison against seed. |
| Truthful completion status | Yes | `isSuccess = status==='done' && verification.pass`. |
| Parent-child runId handoff | Yes | `--run-id` passed from parent, read by child. |
| Unique per-invocation summary | Yes | `summary-<timestamp>.json`. |
| Event evidence on throws | Yes | `events` array declared before try, written in catch. |
| Module-cache bypass in verify | Yes | `requireCJS` clears `require.cache` before load. |
| `--help`/`--offline-check` load nothing | Yes | Early branches before any `require`. |

### Proposed coverage (live-only, NOT RUN)

| Requirement | Proposed | Notes |
|-------------|----------|-------|
| Permissions (all surfaces) | Partial | `fullAccessProfile` only. readOnly/editFiles/custom not exercised. |
| Shell/junction/env | No | Not tested. |
| Reviewer parse | No | Solo preset has no reviewer. |
| Cancellation/backoff | No | Child-process `spawnSync` timeout hard-kills direct child. Does NOT kill all tool subprocesses spawned by the orchestrator. No graceful cancel/backoff. |
| Budgets | Partial | `costCap` passed to orchestrator. Budget admission/enforcement not proven by corpus. |
| Memory | No | Not tested. |
| Startup help/version | No | Not tested. |
| Real eval vs smoke | No | Not tested. |
| Real git interruption/resume | No | Not tested. |
| Public CLI entrypoint | No | API-level only. Public CLI pending. |
| Round/token limits | No | Parameters set but not proven. |

### LIVE NOT RUN

All three cases require the loopback proxy at `http://127.0.0.1:8647`. No live execution performed by this worker. No proven coding success until controller live run after integration.

## Limitations

- **Not public-CLI acceptance.** CLI arg parsing, config resolution, startup validation not exercised.
- **Solo preset only.** Reviewer, challenger, multi-agent paths not tested.
- **Single permission profile.** `fullAccessProfile` only.
- **No graceful cancellation.** Child-process kill via `spawnSync` timeout kills the direct child process only. Tool subprocesses spawned by the orchestrator within the child may survive. This is a known ceiling.
- **No memory/learning.** `LongTermMemory` and `LearningEngine` not wired.
- **No eval/smoke distinction.** Corpus does not test eval runner or smoke-test paths.
- **Provider dependency.** Requires loopback proxy at `http://127.0.0.1:8647`. Script exits nonzero if proxy unreachable — correct behavior (stop on outage, don't force mock).
- **Budget admission not proven.** `costCap` is passed to orchestrator but corpus does not independently verify budget enforcement.
- **Round/token limits not proven.** Parameters are set but not verified by the corpus.
- **LIVE NOT RUN.** All three cases require the loopback proxy. No live execution performed by this worker.

## Running

```bash
# Prerequisites: packages built, loopback proxy running
node research/acceptance-worker/corpus.mjs --help          # offline setup check
node research/acceptance-worker/corpus.mjs --offline-check # offline self-check
node research/acceptance-worker/corpus.mjs                  # run all 3 cases (live proxy)
```

Controller runs live cases after merging changes and building packages.
