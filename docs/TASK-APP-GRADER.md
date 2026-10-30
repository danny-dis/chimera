# Independent task-app behavior grader (C05a)

This checker exercises an approved task-app protocol. It is not a planner, model worker, scheduler, universal correctness proof or hostile-code sandbox. Existing Factory final-command/export authority is unchanged.

## Supported protocol

The compiler profile remains `python-sqlite-web-v1`. The separately versioned grader specialization is `task-tracker-stdlib-v1`: an application starts with an explicit native Python executable and `server.py --port 0 --db PATH`, publishing one complete bounded JSON line with exactly `host: "127.0.0.1"` and an integer bound port. The grader adds `-S -E -B`, disables site packages/environment-based Python configuration, and supplies a small environment allowlist. This specialization supports standard-library apps, not arbitrary frameworks or dependency installation.

Required HTTP behavior is GET/POST `/api/tasks` and PATCH `/api/tasks/<integer>`. Tasks expose integer `id`, string `title` and boolean `done`; extra metadata is allowed. Create returns201, list/update200, invalid title/completion422 and missing ID404. Titles trim and contain1..200 characters. The grader checks multiple nonce-tagged records, distinct IDs, isolation and persistence without relying on insertion order or known canned titles.

The accessible UI exposes textbox **Task title**, button **Add task**, and checkbox **Complete <exact task title>**. Real clicks must create/update records visible to an independent HTTP client, survive reload and an actual server restart in a new browser context, and render title markup literally. No `li.done`, fixed DOM hierarchy, JavaScript source token or reference SQL schema is required.

Physical SQLite readback requires a separate operator-owned mapping with exactly `table`, `id`, `title`, `done`, each a bounded identifier. The mapping is not guessed from candidate code. A reference mapping is `{"table":"tasks","id":"id","title":"title","done":"done"}`; the independent alternate fixture uses `entries/entry_id/caption/completed`. Database integrity and exact saved values are checked after owned server shutdown.

## Calling the grader

Python API: `task_app_grader.run(app, output, app_python=..., browser=..., nonce=..., sqlite_mapping=...)`, available from the repository's `scripts` import root. Output must be a new directory outside the app. Nonces are32 lowercase hexadecimal characters. Runtime files and checker code must be outside app/evidence ownership.

The executable checker is `scripts/task_app_grade.py`, which supports isolated-interpreter invocation (`python -I -B`) and requires `--repo`, `--evidence`, `--app-python`, `--browser`, `--nonce`, `--sqlite-mapping`. The browser path is explicit; inherited browser-cache configuration is not execution authority. Its exit is0 only for passing behavior. Result statuses distinguish `application_failure`, `infrastructure_failure`, `unknown`, and `passed`.

When composed with `factory_artifact_acceptance.py`, use `--repo {artifact}` and `--evidence {evidence}/app`: the capture parent already creates `{evidence}`, while this grader reserves only the fresh `app` child. Native final acceptance must include all mandatory browser checks; a browser test after native acceptance is insufficient. This integration and full checker dependency freezing remain C05b work, not an already-qualified configuration.

## Dependencies and lifecycle

Core protocol/guard/process tests use Python3.11 and no browser SDK. Optional controller dependencies are separately declared in `requirements-grader.txt`; pinning those top-level versions is not complete transitive-runtime freezing. The app interpreter is explicit and separate from the controller's Playwright environment.

Windows service roots launch suspended into a kill-on-close job before running. Cleanup always stops the job, even after the launcher exits, and verifies zero active processes. Tests independently wait on original descendant handles. POSIX cleanup covers the original session process group; hostile session escape is not prevented or qualified here. Output is bounded and retained; cleanup uncertainty cannot pass or count as a known app defect.

Browser interaction and navigation timeouts are infrastructure failures, not credited app defects. Cleanup uncertainty is retained through secondary browser teardown errors and later checker drift. Evidence screenshots precede real normal-actionability clicks; no forced clicks, synthetic submission or timeout relaxation replaces actual behavior. Installed Chrome/Edge produced retained capture/action failures on this host. An explicitly scoped Playwright-matching headless runtime was then installed under Charlie scratch, without changing system browsers; both authored positive controls passed with it. These observations qualify that configuration only, not a proven root cause for the other browsers.

## Qualification and evidence

`scripts/verify_task_app_graders.py --output NEW_DIR --browser NATIVE_BROWSER --app-python NATIVE_PYTHON` runs the named authored challenge registry. It requires both reference and independent alternate implementations to pass, and each deliberately broken app to fail for its exact expected application reason. A browser/setup/cleanup failure cannot satisfy a negative challenge. It checks source/runtime pins before dispatch and after completion, preserves process streams, screenshots/traces and SQL data, and refuses incomplete/uncertain execution.

The finite registry covers inert submit, browser-only storage, restart data loss, wrong create status, completion coercion, duplicate IDs, phantom PATCH writes and unsafe title HTML. Fixtures are **authored grader challenges, not Factory/model generation**. Passing them does not establish unseen-app reliability or grader immunity to adversarial host mutation.

Results explicitly retain `dependency_closure_frozen:false`. Direct checker/helper/interpreter/browser file pins do not freeze every SDK/browser/OS dependency. Full declared dependency/config freezing, tamper refusal through clean export, dependency delivery, broader UI error-feedback challenges and native real-worker app acceptance remain open. Model qualification and OS filesystem/credential/egress containment are separate milestones.
