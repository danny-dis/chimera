# C05a — qualify independent task-app behavior grading

Status: implementation authorized by “Keep working”; base c3bed9699a81483bbd8037de39512f30cf14ba1b. Factory-only scope; no Research/REE edits, inference, deployment or push. Implementation continuation does not itself authorize another commit.

## Bounded deliverable

A reusable, non-scheduling trusted-local Python grader for the explicit task-tracker-stdlib-v1 protocol, with a CLI usable as an independently frozen native final-command checker. Qualification must accept two authored implementations with different internal storage/UI choices and reject seeded API, browser-action and restart defects with specific application-failure reasons. These fixtures are grader challenges, not Factory or model generation.

The inherited API profile is the existing task-tracker fixture: Python server.py --port 0 --db PATH, one flushed JSON announcement with literal loopback host and actual integer port; GET/POST /api/tasks and PATCH /api/tasks/<integer>; task fields id integer, title string, done boolean; creation201, update/list200, validation422, missing record404. Titles trim, reject blank/nonstring/>200 characters. Accessible UI names are Task title, Add task and Complete <title>. Safe title rendering and real persistence/restart are observable checks. No dependency-install/general-framework claim: this first profile is standard-library application code, and the controller supplies its own Playwright/browser separately.

The compiler profile remains python-sqlite-web-v1; task-tracker-stdlib-v1 is a separately versioned grader protocol specialization, not a new compiler profile. Require an operator-owned explicit SQLite table/id/title/done readback mapping; alternate schemas are valid when supplied with their reviewed mapping. No fixed SQL table or private DOM/CSS layout is an application requirement. Graph coverage is UNKNOWN: this checkout is unindexed; the disambiguated new run entrypoint impact attempt reports repository-not-found/timeouts. Expected callers are only the new grader CLI and focused tests, not legacy runtime symbols.

## Acceptance

1. Preserve and independently inspect the legacy false-accept reproduction under .agent-work/autonomy-quality/c05-legacy-ui-red-v1: full checker exited0 while real Chrome submit produced no API row.
2. Write a failing public-grader regression before implementation. Do not weaken existing tests or change/fix the challenged app to obtain a pass.
3. Use independent, nonce-tagged requests; validate actual JSON types and statuses, multiple distinct IDs and exact saved values. Broken behavior is not inferred from source text or HTML keywords.
4. Exercise real browser create/toggle/reload plus API parity and actual server restart. Accessible-role selectors must not require a specific CSS class or DOM layout. Capture screenshot/trace evidence. Fail if UI is merely client-side or title markup executes.
5. Separate known app failure from checker/browser/startup failure and uncertain cleanup. Missing browser support is blocked, not passed. No assert-based admission that disappears under -O.
6. API/core tests run on CI's Python3.11 without browser packages. Full browser qualification uses explicit native runtimes. After retained installed-Chrome/Edge action/capture failures, the controller announced and installed the matching headless runtime only under Charlie-owned scratch. This revises the initial no-download setup choice, not any app assertion/deadline; no global browser or toolchain changes. Exact selected runtime/configuration must be pinned in evidence.
7. Review exact files before a source-frozen consuming run. Retain all fixtures, commands, case results, source/runtime identities and honest before/after readback; check full case coverage programmatically.

## Proposed scope

New scripts/task_app_grader/ package for protocol, live service lifetime, API checks, browser checks and CLI/result orchestration; dedicated tests/python test modules and authored alternate-fixture files; one bounded qualification driver and user-facing protocol/limitations documentation. Prefer injected service/browser interfaces and small modules over duplicating a scheduler or the existing clean-export final hook. Reuse scripts/factory_artifact_acceptance.py for later source export and externally pinned check dispatch, without changing its authority.

## Explicit open gates

C05a behavior grading does not close full C05: full declared checker/dependency/config freezing, clean-export integration and tamper challenges must be independently qualified. Existing process cleanup must be tested for this declared single-process stdlib fixture; do not call it hostile-child containment. C06 real open-weight coding, C07 whole-app correction, C08 real-model app acceptance and C09/C10 isolation remain separate. Wider baseline formatting remains failed in untouched files. Preserve c3bed96 and its accepted evidence.
