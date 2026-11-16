# Agent checklist

## Jack — MOTE completion proposal readiness (2026-10-18)
- [x] Checked in: user requested actual Ghost Research proposals on completing independent binary-only Rust/Go MOTE implementations and making them usable by Factory.
- [x] Inspected current qualification/intake handoffs, live HEAD `f3b493e0067e31f33b48fa0cc319c418b44d4d79`, CLI and narrow proposal wire. Preserved all implementation and untracked tooling; no competing build.
- [x] Verified frozen v4 SHA-256 `af1b1efeb094806cf8258d744383d8df05703565047199a64dde572f13a4487d`; actual --help/capabilities/check-candidate all exited 0 without workloads. Native route is config-only, autonomous_model_research=false, real_model_qualified=false; CandidateConfig/stop is not a general MOTE engineering-plan contract.
- [x] Checked out with BLOCKER, not a proposal result: zero new native proposals/campaigns/model calls. Evidence in `../ghost-factory/.agent-work/mote-split-projects-20261018/control/research-readiness.json`; canonical QA-018 records the missing engineering-task adapter/qualified proposer. Both separate public XP projects contain the requested research scope, explicitly not native Research findings.
- Scope: original MOTE/SDK source forbidden; no paid model, install, merge, source/config edit or automatic adoption. Read-only readiness investigation is distinct from the requested engineering proposal result.

## Jack — ecosystem QA baseline (2026-10-17)
- [x] Checked in: inspect current Research scope and tests; preserve all adaptive-proposal WIP.
- [x] Checked out: recorded source-bound findings in `../ghost-factory/QA-BACKLOG.md` (QA-001, QA-002, QA-003, QA-007). Context-selection suite hit the 150-second outer guard without final count/OK; inconclusive, not a confirmed product defect. Concurrent Rust source drift recorded; no code edits or competing build by QA.
- Canonical QA queue: `C:/Users/pc/Documents/projects/ghost-factory/QA-BACKLOG.md`. Documentation/safe tests only; no competing Cargo build or implementation edits.

## Ghost Research readiness audit
- [x] Check in: read `AGENTS.md` and `docs/GHOST-RESEARCH-HANDOFF.md`; preserve existing dirty files.
- [x] Inspect workspace, CI, research implementation, dependency/model and integration scope.
- [x] Run bounded checks and safe CLI smoke where existing executable permits.
- [x] Check out: record findings and remaining limits.

## Audit result (2026-10-17)
- Verdict: usable for the documented manual, trusted-local Windows synthetic context-selection benchmark workflow; not full GR-M0, autonomous/model-driven research, scientific discovery, untrusted code, Factory integration/adoption, or production use.
- Executed `python -m unittest discover -s research/context-selection/tests -p 'test_*.py' -v`: 35 passed, exit 0.
- Executed frozen v11 CLI `--help`, `capabilities`, and `check-candidate --config research/context-selection/baseline.json`: exit 0; config reported valid and `executed:false`. Binary SHA-256 matched handoff (`99bcf2e3f45c09a639dc2bd20ec885145a23eaf26897156f0d4c42c740747860`). No model/network workload started.
- Attempted `cargo test -p ghost-research -p ghost-research-cli --locked --offline -- --test-threads=1`: exit 101 before tests; linker reported `dlltool.exe` not found (MinGW directory was not on PATH). Did not retry: C: had ~2.3 GiB free and a cargo.exe was concurrently present; preserve disk and avoid competing builds.
- Handoff documents fresh full Windows verification at v13: 503 workspace Rust tests, 35 Research Python tests, 92 Factory Python tests, frozen CLI 50-check pilot + 42-check lifecycle; this audit independently reran Research Python + smoke only.
- Source scan found no TODO/FIXME/placeholder/not-implemented/stub markers in audited Rust/Python Research code. Model/inference/network calls are not implemented for this workflow; current ranker/scorer are deterministic Python-stdlib programs.
- No source/implementation files were changed. This checklist is the only audit-created artifact. Existing `.claude/`, `AGENTS.md`, `CLAUDE.md` untracked user/tool artifacts were left untouched; no commit/push.
