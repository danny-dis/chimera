# Bounded adaptive configuration research — implementation contract

## Goal and preservation
Add an opt-in propose → execute → measured feedback → next proposal path to Ghost Research. Preserve the existing finite-grid command, event histories, immutable reports, trusted-local acknowledgement, cancellation, final schedule, confirmation-use registry and conservative unknown-effect handling. No code candidates, production mutation, paid model calls, remote publication or new dependencies.

## First vertical deliverable
A Rust-owned adaptive campaign admits previously unlisted but strictly validated CandidateConfig values. A registered Python standard-library adapter talks to an explicitly configured IPv4-loopback OpenAI-compatible model endpoint, with no credentials, proxy inheritance, redirects or cloud fallback. Endpoint locality does not attest where inference occurs or establish model identity; actual open-weight/model readiness is a separate live qualification. No suitable local endpoint has yet been observed.

The proposer receives the frozen research objective, config bounds, baseline config, and measured development-only results. It is not given confirmation inputs/results, filesystem paths or file-operation tools. The registered adapter is a trusted same-user process, not an OS sandbox. Its response is strict JSON containing hypothesis, predicted effect, falsification condition and candidate config, or an explicit stop. Model prose is not a score or an admission decision.

Rust records and reserves each proposal intent before dispatch; bounds calls, time and retained bytes; pins adapter and runtime identity; retains raw requests, outputs and process receipts. Malformed output, duplicates and rejected configurations consume proposal budget. Unknown process effects fence future dispatch and ownership. Cancellation drains owned process cleanup before report publication. A failed model call is not fabricated candidate success.

Adaptive selection is a versioned opt-in campaign configuration. Legacy scheduled campaigns retain the frozen-grid restriction. Accepted adaptive candidates are identity-bound in durable proposal observations; selection requires that authorization. Finalist freezing closes proposal admission; final confirmation and reconstruction continue through the existing schedule/registry.

## Verification
Use test-first slices: policy validation; reducer admission and budget/closure/cancellation/unknown-effect invariants; actual adapter HTTP conformance using a local deterministic fixture (not a real-model claim); ordinary adaptive CLI journey using real ranker/evaluator subprocesses; invalid responses and stop; feedback-dependent second proposal; cancellation and replay fences. Run existing Research/CLI tests and Python suites serially with disk checks. Retain earlier frozen executable and all historical evidence.

## Acceptance boundaries
A deterministic fixture proves protocol/integration only. Autonomous research acceptance additionally requires actual local open-weight inference and meaningful independently labelled development/confirmation corpora. No scientific gain is required or manufactured. Compare a later real search with a budget-matched non-AI method. Do not relabel the current fixture_conformance intake as scientific evidence. Manual replication of adaptive campaigns must not silently rerun stochastic proposals; until a frozen-finalist replication contract is implemented, reject it explicitly.

## Resume hardening contract

The continuation preserves the existing WIP and manual engine. First close durable proposal authorization: a successful proposal must retain its exact bounded response, bind that response to its content-addressed raw artifact, derive a typed candidate/stop outcome, and admit only that exact candidate. Generic success cannot stand in for a response. A stop closes further proposals durably; proposal success obeys the proposal-specific deadline as well as campaign limits. Publication/reopen must verify referenced raw bytes, and cancellation/unknown effects must retain their conservative fences.

Next correct cancellation/capability reporting and remove unused-grid coupling from adaptive admission without changing legacy grid behavior. Strengthen feedback-conditioned and paired-confirmation fixtures, then run current-source Rust/Python/CLI qualification and independent review. No live inference, dependency/model installation, commit, merge, push, or deployment is implied by this implementation continuation. Raw failed/interrupted evidence is preserved.

## Out of scope
General code execution, hostile-code isolation, model downloads or paid inference without approval, automatic Factory adoption, deployment, multi-agent swarms, dashboard and general discovery crawling.

## Verified engineering checkpoint

Bounded adaptive configuration implementation and hardening are complete on the current local source. `docs/GHOST-RESEARCH-ADAPTIVE-STATUS.md` contains the current authoritative engineering handoff; `.agent-work/adaptive/resume-20261017/verification-summary-v5.json` reconciles 522 Rust passes across all 78 expected test targets, 136 Python passes and 231 protocol/legacy journey checks. Formatting, strict all-target lint and exact-source independent review passed. The v5 resource-recovery run consumed the approved v4 source/fixture executable without source drift; old stopped/rejected generations remain historical evidence.

This closes only the bounded trusted-local engineering slice. Next research qualification requires explicitly approved actual local open-weight inference, independently labelled development/confirmation inputs, and a budget-matched non-AI comparison. Generated-code isolation and Factory/consumer adoption remain separate. The engineering run performed no provisioning, live inference or publication; the user subsequently authorized a local commit and handover, not push, merge or deployment. Read `docs/GHOST-RESEARCH-NEXT-SESSION.md` and actual Git state. No runtime speedup or scientific gain is claimed.
