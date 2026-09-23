# Ghost Factory — Worker Runtime Protocol

**Status:** Proposed — September 2026
**Scope:** How the factory drives ANY coding agent (Claude Code, Codex CLI, OpenCode, Pi, custom agents) through one stable contract.

---

## 1. The problem

Ghost Factory must never be coupled to one model, vendor, or coding-agent harness. The factory requests **capabilities**; any eligible worker runtime can execute the work. DMR-X selects the model; the worker runtime layer selects the harness. Neither choice may leak into factory logic.

This document defines the contract between the factory and worker runtimes, based on a survey of the four CLIs installed on the development machine (Claude Code 2.1.226, Codex CLI 0.146.0, OpenCode 1.18.31, Pi 0.80.6) and their documented headless interfaces.

## 2. Survey findings — the convergence

Every major coding-agent CLI now ships the same four primitives:

| Capability | Claude Code | Codex CLI | OpenCode | Pi |
|---|---|---|---|---|
| One-shot non-interactive | `claude -p "<prompt>"` | `codex exec "<prompt>"` | `opencode run "<prompt>"` | `pi -p "<prompt>"` |
| NDJSON event stream | `--output-format stream-json` | `--json` | `--format json` | `--mode json` |
| Structured final output | `--json-schema` | `--output-schema` + `-o file` | (parse events) | (parse events) |
| Session resume | `--resume <session_id>` | `codex exec resume <id>` | `-c` / `-s <id>` | `--session <id>` |
| Permission posture | `--permission-mode dontAsk` / `--allowedTools` | `--sandbox read-only\|workspace-write\|danger-full-access` | `--dangerously-skip-permissions` / agent permissions in config | `--tools read,grep,find,ls` |
| Working directory | `--add-dir` / cwd | `--cd <path>` | `--dir <path>` | cwd |
| Model selection | `--model` | `-m` | `-m provider/model` | `--model provider/id:thinking` |
| Cost/usage in output | `total_cost_usd` in JSON | `usage` in turn.completed | usage in events | usage in events |

**Conclusion:** the worker contract should target the common denominator (spawn process → feed prompt → read NDJSON events → exit code + final message) and treat richer features (schemas, bidirectional steering, server attach) as optional capability tiers.

## 3. The Worker Contract

### 3.1 Core types (Rust, ghost-runtime crate)

```rust
/// What the factory asks a runtime to do.
pub struct WorkerRequest {
    pub task_id: TaskId,
    pub workspace: WorkspaceHandle,      // isolated worktree/container path
    pub prompt: CompiledPrompt,          // compiled task context, NOT a repo dump
    pub capability: CapabilityRequest,   // risk/model/cost/latency constraints → DMR-X
    pub permissions: PermissionSet,      // allow/deny tools, network, paths
    pub budgets: NodeBudgets,            // wall-clock, tokens, retries, tool calls
    pub env: Vec<(String, String)>,      // brokered secrets only (see §6)
    pub evidence_expectations: EvidenceSpec,
}

/// What a runtime must return. The factory NEVER trusts agent prose.
pub struct WorkerResult {
    pub exit_status: ExitStatus,         // process exit code (mandatory)
    pub final_message: Option<String>,   // agent's last message (informational only)
    pub event_log: PathBuf,              // full NDJSON event stream, persisted
    pub usage: UsageReport,              // tokens, cost, wall-time
    pub workspace_diff: PathBuf,         // git diff captured BY THE FACTORY, not the agent
    pub artifacts: Vec<ArtifactRef>,     // declared outputs, verified to exist
}

/// Normalized event types every adapter must map its native events onto.
pub enum WorkerEvent {
    Started { worker_id: String, model: Option<String> },
    ToolCall { tool: String, summary: String },
    Message { text: String },
    Usage { input_tokens: u64, output_tokens: u64, cost_usd: Option<f64> },
    Error { message: String, recoverable: bool },
    Finished { exit_code: i32 },
}
```

### 3.2 Contract rules

1. **The factory captures truth, not the agent.** `workspace_diff` is computed by the factory from git after the worker exits. `final_message` is metadata, never an acceptance signal.
2. **Every worker runs under a hard wall-clock timeout** with a stall watchdog (see §5 — Claude Code's stream-json mode has a documented indefinite-hang bug; assume every runtime can hang).
3. **Events are persisted before processing.** The NDJSON stream is tee'd to the run's evidence directory as it arrives; parsing failures degrade observability, never correctness.
4. **Exit code is authoritative for process health**; content verification is a separate, independent stage.
5. **Adapters are stateless between runs.** Session resume is a capability (`supports_resume`), not a requirement; the factory's durable state lives in its own event store, never in agent session files.

### 3.3 Adapter trait

```rust
pub trait WorkerRuntime: Send + Sync {
    fn id(&self) -> &'static str;                     // "claude-code", "codex", "opencode", "pi", "custom"
    fn capabilities(&self) -> RuntimeCaps;            // resume, steering, schema_output, server_mode
    fn spawn(&self, req: WorkerRequest) -> BoxFuture<WorkerResult>;
    fn health_check(&self) -> BoxFuture<Result<(), RuntimeError>>;  // version, auth state
}
```

## 4. Adapter matrix (Tier 1 — one-shot exec, all runtimes)

| Runtime | Spawn template | Notes |
|---|---|---|
| **claude-code** | `claude -p "<prompt>" --output-format stream-json --verbose --permission-mode dontAsk --allowedTools <set> --bare` | `--bare` skips hooks/MCP/skills discovery for reproducibility. Cost from final `result` event. **Stall-watchdog mandatory.** |
| **codex** | `codex exec --json --sandbox workspace-write --cd <workspace> "<prompt>"` | Strongest sandbox model; `--output-schema` available for structured stages. `--ephemeral` avoids persisting rollouts. |
| **opencode** | `opencode run --format json --agent <profile> --dir <workspace> "<prompt>"` | Agent profiles in `opencode.json` define per-role permissions; read-only profiles for review stages. |
| **pi** | `pi -p --mode json --tools <set> --no-session "<prompt>"` | `--no-session` for disposable runs; `--tools read,grep,find,ls` gives a read-only worker; `--mode rpc` available for Tier 2. |
| **custom** | Any executable obeying the protocol in §7 | See "Custom agent protocol". |

### Tier 2 capabilities (optional, per-runtime)

- **Persistent server/attach** (OpenCode `serve` + `--attach`; avoids cold-boot) — optimization only.
- **Bidirectional RPC** (Pi `--mode rpc`, Claude `--input-format stream-json`) — enables mid-run steering; NOT required by factory logic. The factory's steering need (abort, budget-stop) is met by process signals.
- **Native schema output** (Claude `--json-schema`, Codex `--output-schema`) — preferred when available; adapters fall back to prompt-bounded JSON + parse-validate-retry.

## 5. Supervision rules (learned from production failures)

1. **Stall watchdog:** kill the process if no significant event (tool call, message, usage) arrives within `stall_timeout` (default 120s). This is REQUIRED — Claude Code headless streaming has a documented hang-with-open-TCP-connections bug; every runtime gets the same treatment.
2. **Hard timeout:** `wall_clock` budget kills regardless of activity.
3. **Graceful degradation:** SIGTERM → 10s grace → SIGKILL. Workspace diff is captured after kill; partial work is inspectable, not lost.
4. **Retry policy:** retries are factory decisions (fresh context per retry — never resume a failed worker), bounded by `NodeBudgets.retries`.
5. **Zombie reaping:** supervisor tracks spawned PIDs and process groups; on factory restart, reconciliation kills orphans in its workspace directories.

## 6. Secrets and egress

- Workers receive **brokered environment variables only** — the factory's secret broker injects per-task scoped credentials; the agent identity never holds global API keys.
- Network egress defaults to **deny**; the permission set opens only what a task declares (package registries, git remotes).
- `.env` files and secret paths are excluded from workspace mounts (perimeter enforcement at the workspace layer, before any agent sees a filesystem).

## 7. Custom agent protocol

Any executable can be a worker runtime if it obeys:

1. Accepts the task as a single JSON document on **stdin** (`{"prompt": "...", "workspace": "...", "permissions": {...}}`).
2. Emits NDJSON **events on stdout** mapping to `WorkerEvent` (unknown event types are ignored, not fatal).
3. Writes its final answer as the last stdout line: `{"type":"final","message":"..."}`.
4. Exits 0 on success, non-zero on failure.
5. Performs all file mutations **only inside the provided workspace path**.

This makes "custom agent" a 20-line script away, and lets future runtimes (OpenHands SDK workers, Aider, a Rust-native worker) join without factory changes.

## 8. Selection: who picks the runtime?

- **DMR-X** resolves the model/provider for a task's capability request.
- The **scheduler** picks the runtime based on: task shape (read-only vs. write), sandbox requirement, runtime health, cost history, and pinned project preferences (`runtime_hints` in project config).
- Multiple runtimes may serve the same task type; the benchmark harness (ROADMAP Phase 14) measures them against the same fixtures so selection is evidence-based, not vibes.

## 9. Relationship to existing decisions

- Extends `DECISIONS.md` #004 (deterministic-first): adapters are dumb process supervisors; all intelligence stays in factory stages.
- Implements the UPSTREAMS.md worker-runtime boundary: "OpenHands belongs behind the worker-runtime boundary rather than becoming the factory itself."
- Consistent with LANGUAGE-ARCHITECTURE.md: adapters live in the Rust `ghost-runtime` crate; no orchestration logic in adapters.

## 10. Acceptance criteria for the adapter layer

- [ ] A task can execute end-to-end through ANY Tier-1 runtime with identical factory-side behavior (same events, same evidence, same verification).
- [ ] Killing a worker mid-run never corrupts factory state; reconciliation recovers.
- [ ] A runtime hanging produces a stall-timeout kill, not a stuck queue.
- [ ] Swapping runtimes for the same task requires zero changes to workflow definitions.
- [ ] The custom-agent protocol is proven by a trivial reference worker (e.g., a shell script that runs `grep` and reports).
