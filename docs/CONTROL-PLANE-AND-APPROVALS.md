# Ghost Factory — Control Plane, Cockpit, and Approvals

**Status:** Proposed — September 2026
**Scope:** What a governing human actually sees, clicks, and approves. The operator experience end to end.

---

## 1. The blind spot this closes

ARCHITECTURE.md and ROADMAP.md Phase 13 mention "UI/control dashboard" as one line item. That is not a design. Every mature factory treats the operator surface as a first-class subsystem:

- **Factory.ai** ships Mission Control — a terminal dashboard for long-running missions.
- **The Vercel AI SDK team** built a custom "cockpit" UI because GitHub's queue view could not track 10-20 parallel agents.
- **IndyDevDan's** software factory treats observability as the precondition for improvement: swim-lane view, compiled prompts, per-phase costs, tool lists.
- **Ona/Memo** hit 87% autonomous merge because the human surface was reduced to exactly one thing: the PR review.

Meanwhile the ROADMAP's strongest commitments — evidence bundles, event streams, replay — are invisible unless something renders them. This doc specifies what.

## 2. Surfaces (in build order)

### Surface 0 — CLI (Rust, `ghost-cli`) — built with the vertical slice

The first control plane is the terminal. It must be complete enough to operate the factory with no other UI:

```
ghost status                     # runs in flight, queued, stuck, today's spend
ghost runs [--active|--all]      # table: run id, task, stage, runtime, age, budget%
ghost show <run-id>              # full timeline from the event log
ghost tail <run-id>              # live NDJSON events from a running worker
ghost inspect <run-id>           # evidence bundle: diff, tests, criteria mapping, cost
ghost approve <gate-id>          # approve a pending human gate
ghost reject <gate-id> --reason "..."
ghost dashboard                  # TUI watch mode (refreshing status + tails)
```

Design rule: **every command is a read of the event store or a write to it.** The CLI owns no state. This makes the CLI trivially replaceable and keeps Phase 13's rule — "keep execution state in the factory, not in a UI" — enforceable from day one.

### Surface 1 — GitHub as the approval surface (built with the slice)

For the vertical slice, the PR IS the approval gate. The evidence bundle is the PR body:

- spec (collapsed)
- diff summary + link
- test results (pass/fail per suite)
- acceptance-criteria mapping (criterion → quoted code/test)
- cost and duration
- link to full event log artifact

Approval = merge. Rejection = close with label `ghost/rejected` (the factory watches for it and records the failure in run history — feeding Phase 10's convergence engine).

### Surface 2 — Web cockpit (TypeScript, per LANGUAGE-ARCHITECTURE.md) — post-slice

The dashboard consumes the same event stream over SSE/WebSocket from `ghost-server`. Required views (minimum viable cockpit):

1. **Run board** — columns by state (queued, building, verifying, repairing, awaiting-gate, done, failed). A card per run: task title, runtime, model, age, budget burn %, stall indicator.
2. **Run detail / timeline** — the event log rendered as a vertical timeline; worker NDJSON events inline; compiled prompt and tool list inspectable (the IndyDevDan lesson: you cannot improve what you cannot inspect).
3. **Gate inbox** — every pending human gate with its evidence bundle and one-click approve/reject + reason. This is the surface that makes Observe/Assist/Supervised/Autonomous modes operable.
4. **Spend view** — cost per run/stage/day against budgets; anomaly flags.
5. **Stuck detector board** — runs with no significant event in N minutes, surfaced proactively with the last 10 events shown.

Explicitly NOT in v1 of the cockpit: workflow editing, chat-with-agent, settings management. Those arrive after the factory has a working loop and real usage data.

## 3. Approval protocol (gate mechanics)

Gates are already specified as state machines (SPECIFICATION.md §3.4). What was missing is the *interface contract*:

```rust
pub struct GateRequest {
    pub gate_id: GateId,
    pub run_id: RunId,
    pub kind: GateKind,            // SpecApproval, Merge, Deploy, BudgetOverrun, Escalation
    pub evidence: EvidenceBundle,  // the same bundle the PR carries
    pub deadline: Option<Instant>, // gates may expire (budget holds)
    pub surfaces: Vec<ApprovalSurface>, // where this gate is actionable
}

pub enum ApprovalSurface {
    Cli,                 // ghost approve/reject
    GitHubPr,            // merge/close
    Web,                 // gate inbox
    TelegramBot,         // approve via reply (operator is mobile-first)
}
```

Rules:

1. **One gate, many surfaces, one truth.** Approval via any surface writes the same event to the run's event log; all other surfaces see it settle. No surface holds pending state.
2. **Every gate carries its evidence.** An approver never needs to leave the surface they're on to make the decision.
3. **Gates time out.** A pending gate past its deadline (or past the run's budget) auto-escalates: either to a stronger surface (Telegram ping) or to run-cancellation per policy. A gate that can wait forever is a queue that can hide stuck work.
4. **Rejections require a reason.** The reason is structured (`scope-mismatch | quality | risk | spec-ambiguity | other`) and becomes training signal for the convergence engine (Phase 10) and pattern extraction.
5. **Autonomy modes gate themselves through the same mechanism.** In Observe mode every merge is a gate; in Autonomous mode gates exist only for policy violations. Same protocol, different policy — no special code paths.

## 4. Operator cadence (the human workflow)

The system must make a specific daily rhythm efficient (distilled from Ryan Carson's model and the Ona/Memo operation):

- **Continuous:** Telegram/webhook pings for gates and escalations only (not events).
- **Sweep (every ~25 min):** `ghost dashboard` or the web board — glance at stuck detector, budget burn, queue depth.
- **Shift start:** review overnight autonomous merges (evidence bundles), clear gate inbox, check regression loop findings.
- **Shift end / weekly:** review rejection reasons (structured) → adjust prompts/policies; review spend anomalies.

The cockpit's job is to make the sweep a 60-second glance and the gate inbox a 5-minute clear. If the operator needs to read logs to know the factory is healthy, the cockpit has failed.

## 5. Observability requirements (what the event stream must carry)

These are binding requirements on the event schema (Phase 0 exit criterion), derived from cockpit needs:

1. Every worker event carries `run_id`, `stage`, `worker_runtime`, and `ts`.
2. Tool calls are summarized (tool name + one-line args summary) — full args available on drill-down.
3. Usage events (tokens/cost) are emitted per turn, not only at completion — budget burn must be live.
4. Stage transitions are explicit events (`stage_entered`, `stage_exited`, `stage_failed`).
5. A `heartbeat` event per worker every 30s even when idle — cheap, and it makes the stall detector trivial and reliable.
6. Evidence bundle references are events (`evidence_attached`), so the timeline and the bundle cannot drift apart.

## 6. Anti-requirements (things the cockpit must NOT do)

- **No execution state in the UI.** The web cockpit is a projection of the event store; refreshing from scratch must reproduce the entire view.
- **No prompt editing in v1.** Prompts are versioned artifacts in the repo, changed through the factory's own PR process (dogfooding), not through a text box.
- **No agent chat.** Workers are driven by the factory; the operator steers the factory, not individual workers (mid-run steering is a Tier-2 adapter capability, explicitly not a factory dependency).
- **No dark patterns.** No auto-refreshing cost counters designed for engagement; the cockpit is a tool, not a product to retain attention on.

## 7. Build order and acceptance

| Step | Deliverable | Depends on |
|---|---|---|
| 1 | `ghost status/runs/show/tail/approve/reject` CLI | Vertical slice event store |
| 2 | Evidence bundle as PR body + rejection watching | Slice step 5 |
| 3 | Telegram gate bot (approve/reject via reply) | Gate protocol |
| 4 | Web cockpit: run board + timeline | `ghost-server` SSE |
| 5 | Gate inbox + spend view + stuck board | Steps 3-4 |

**Acceptance:**

- [ ] An operator can run the factory for a full day using only the CLI + GitHub + Telegram pings.
- [ ] Approving the same gate from two surfaces simultaneously produces exactly one decision event.
- [ ] A stuck run is visible on the stuck board within one heartbeat interval + sweep.
- [ ] The web cockpit fully reconstructs from a cold cache against the event store.
- [ ] Structured rejection reasons appear in run history and are queryable (`ghost rejections --reason quality`).
