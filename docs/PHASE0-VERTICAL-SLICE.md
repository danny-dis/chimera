# Ghost Factory — Phase 0 Vertical Slice

**Status:** Proposed — September 2026
**Scope:** The smallest end-to-end factory loop that produces real value, built before any horizontal layering.

---

## 1. Why a vertical slice

The 16-phase ROADMAP builds inside-out: kernel → lineage → execution → scheduler → repo intelligence → ... The first genuinely end-to-end run arrives around Phase 8-9. That is the right *architecture* order and the wrong *delivery* order.

Every working software factory in the wild started ugly-but-E2E and hardened upward:

- **Anthropic's compiler** began as a bash `while true` loop restarting Claude in a Docker container.
- **Cole Medin's dark factory** shipped a dumb deterministic loop first, then added triage, holdouts, budgets.
- **Twin Sun**: "introduce one piece at a time, run manually until you trust it, then go dark."

Ghost Factory currently has ~5,000 lines of architecture docs and 2,868 lines of Rust skeleton — and nothing that takes a spec to a merged PR. The vertical slice fixes that without violating the architecture: it is Phase 1's kernel exercised through the real lifecycle, not a throwaway prototype.

## 2. The slice

**One sentence:** `ghost run --spec <file>` takes a small spec, drives ONE worker runtime in ONE worktree, runs the repo's own tests, and opens a pull request with an evidence bundle.

```
spec.md ──► parse+validate ──► worktree ──► worker (claude|codex|opencode|pi)
                │                                │
                │                    ┌───────────┴───────────┐
                │                    │  NDJSON event tee     │
                │                    └───────────┬───────────┘
                ▼                                ▼
        acceptance criteria              factory-captured git diff
                │                                │
                └────────────┬───────────────────┘
                             ▼
                  run tests (the repo's OWN suite)
                             │
                    pass ──► PR + evidence bundle
                    fail ──► fresh-context repair (max 2) ──► escalate
```

### Explicitly IN the slice

1. **Spec intake** — minimal NLSpec: goal, context, acceptance criteria (checkbox list), out-of-scope. Parse, validate, store as a BuildContract seed. No debate, no decomposition — ONE task.
2. **Workspace isolation** — one git worktree per run (existing `ghost-runtime/src/workspace.rs` is the seed). Container isolation deferred; worktree + process-level env scrubbing is enough for slice targets.
3. **Worker execution** — via the Worker Runtime Protocol (see WORKER-RUNTIME-PROTOCOL.md). Adapter for exactly ONE runtime first (recommend `codex exec` for its sandbox model, or `claude -p` for ubiquity), with the stall watchdog and hard timeout from day one.
4. **Factory-captured diff** — the factory computes `git diff` itself after worker exit. The agent's "I'm done" is never trusted.
5. **Verification** — run the target repo's own test command (`cargo test`, `npm test`, etc. from a config field). Pass/fail is mechanical. Plus: every acceptance criterion must be *addressed* — for the slice, a verifier prompt asks "for each criterion, quote the code or test that satisfies it" and the evidence is stored, human-reviewable, NOT auto-trusted.
6. **Repair loop** — on failure, a FRESH worker (new process, new context) receives only: spec + diff + failing test output. Max 2 repairs, then the run is marked `escalated`.
7. **PR + evidence bundle** — `gh pr create` with: spec, diff summary, test results, acceptance-criteria mapping, worker event log path, cost. This is the human's approval surface for the slice.
8. **Event-sourced run record** — append-only JSONL per run (job created → worktree created → worker spawned → events → tests → verdict → PR). This is Phase 1's lineage requirement, exercised minimally.

### Explicitly OUT of the slice

- Multi-task decomposition, parallel workers, dependency graphs
- Holdout suites, mutation testing, DTU (Phase 8)
- Repository intelligence / world model (Phase 4)
- Model routing via DMR-X (hardcode one model; the protocol leaves the seam)
- Scheduler/queue (single run, foreground)
- Dashboard (PR + CLI output is the UI)
- Self-improvement, pattern extraction
- Container sandboxing (worktree + env scrubbing)

## 3. Target projects (the slice's testbeds)

The slice must be proven against three targets of increasing realism:

1. **ghost-factory itself** (Rust) — self-hosting seed: `ghost run --spec "add X to ghost-cli"` must produce a PR against this repo. Dogfooding forces the toolchain story to work on Windows/MSYS2 too.
2. **A small Python repo with pytest** — proves language-agnosticism of the loop (the factory is Rust; the *product* is Python).
3. **A small TypeScript repo with vitest** — proves the npm/pnpm world works.

Success metric per target: spec → merged PR with passing tests, zero human code edits, human reviewed only the PR.

## 4. Implementation shape (in the existing workspace)

| Concern | Crate | Notes |
|---|---|---|
| Spec types + validation | `ghost-core` | extend existing `spec.rs`, `job.rs` |
| Run orchestration (the loop) | `ghost-engine` | a `SliceRunner` — deliberately simple, not the final workflow engine |
| Worktree + process supervision | `ghost-runtime` | extend `workspace.rs`, `process.rs`; add stall watchdog |
| Worker adapters | `ghost-runtime` | `WorkerRuntime` trait + first adapter |
| Test execution + diff capture | `ghost-engine` | mechanical, no LLM |
| PR creation + evidence | `ghost-api` or `ghost-cli` | `gh` CLI shellout is fine for the slice |
| CLI entry | `ghost-cli` | `ghost run --spec spec.md --repo <path> --runtime codex` |

Estimated size: ~1,500–2,500 lines of Rust on top of the existing skeleton. No new crates.

## 5. Definition of done for the slice

- [ ] `ghost run --spec examples/hello.md --repo <target>` completes on all three testbeds.
- [ ] A failing test in the target repo triggers the repair loop at least once in testing, and escalation works.
- [ ] Killing the worker mid-run (simulated) leaves a clean worktree and a `failed` run record — factory state never corrupts.
- [ ] The run record replays: a fresh `ghost inspect <run-id>` shows the full event timeline from the JSONL alone.
- [ ] The PR contains the evidence bundle and a human can approve/reject from GitHub alone.
- [ ] The same spec produces a PR through TWO different runtimes (proving the adapter contract).

## 6. What the slice deliberately teaches the later phases

- The event schema (Phase 0's "define event schema" exit criterion) gets its first real consumer.
- The evidence bundle format (Phase 9) gets its minimal viable shape.
- The worker contract (WORKER-RUNTIME-PROTOCOL.md) gets proven before it ossifies.
- Budgets, timeouts, and reconciliation get their first enforcement points.
- Most importantly: the gap between "architecture" and "a thing that ships" closes, and every later phase lands on a working system instead of a greenfield.

## 7. Sequencing within the slice

1. Spec parse + event store + `ghost run` skeleton (no LLM) — the run lifecycle works with a NO-OP worker.
2. Worktree + codex/claude adapter + event tee — a real worker modifies a real repo.
3. Diff capture + test runner + verdict — the loop can fail.
4. Repair loop + escalation — the loop can recover.
5. PR + evidence bundle — the loop is reviewable.
6. Testbeds 2 and 3 — the loop is language-agnostic.
7. Second runtime adapter — the contract is real.

Each step is independently committable and demoable. No step depends on unbuilt ROADMAP phases.
