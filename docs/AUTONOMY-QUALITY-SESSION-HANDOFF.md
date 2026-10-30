# Ghost Factory autonomy — next-session handoff

## Resume here

Checkout: `C:/Users/pc/Documents/projects/ghost-autonomy`
Branch: `feat/autonomy-research-ree`
This local checkpoint saves the verified C05a grader, tests, fixtures, plans and documentation. Find its exact commit with `git log -1 --format='%H %s' -- docs/AUTONOMY-QUALITY-SESSION-HANDOFF.md`. Nothing was pushed, merged or deployed. The user requested this commit and handoff; stop implementation at this checkpoint rather than starting C05b during wrap-up.

Read `docs/AUTONOMY-QUALITY-EXECUTION.md`, this handoff and `.hermes/plans/ghost-factory-autonomy-quality-plan.md` before resuming. The C01–C16 checklist remains the milestone ledger. Read the `ghost-factory` skill and its task-app-grader-qualification and verification-supervision references.

## What is done, in plain English

1. Factory preserves the supplied requirements rather than quietly dropping parts of the request. The inherited checkpoint is `18ddd91`.
2. The local CI correction at `60471a1` gives the Python verification runner enough outer observation/upload time without relaxing the individual tests. A complete source-bound Windows Python 3.11 run passed 782 tests and skipped two. Hosted CI was not run; the historical timing incident was not explained.
3. The native compiler at `c3bed9699a81483bbd8037de39512f30cf14ba1b` turns separately approved app requirements, task proposals and operator commands into native workflow inputs. It rejects invalid plans and preserves the original contract. Its 18 compiler tests, 36 disjoint consuming native cases, strict scoped Clippy and scoped formatting passed. It is a non-executing library, not an autonomous planner or another scheduler.
4. C05a adds a separate task-app checker that actually creates/completes tasks in a browser, checks the API, reads saved SQLite data and restarts the server to test persistence. It accepts different reviewed storage/UI implementations. Browser/setup errors and uncertain cleanup cannot masquerade as a successfully detected app defect.

## Verified C05a scope

- Public entrypoint: `scripts/task_app_grade.py`; reusable package: `scripts/task_app_grader/`.
- Qualification driver: `scripts/verify_task_app_graders.py`.
- Protocol/limits: `docs/TASK-APP-GRADER.md`; original bounded contract: `.hermes/plans/ghost-factory-task-grader-plan.md`.
- Grader specialization: `task-tracker-stdlib-v1`. The existing compiler profile remains `python-sqlite-web-v1`; these names are not interchangeable.
- App startup: an explicit native Python runs `server.py --port 0 --db PATH` with `-S -E -B`. The app must use the standard library. The controller separately supplies Playwright and its browser; no clean dependency-install/general-framework acceptance is claimed.
- API: GET/POST `/api/tasks`, PATCH `/api/tasks/<integer>`; strict integer/string/boolean types, correct statuses, title validation and record isolation.
- Accessible controls: `Task title`, `Add task`, `Complete <title>`. A reviewed operator-owned SQLite column mapping permits alternative schemas.
- Windows server execution is reserved in a suspended process and assigned to a kill-on-close Job Object before it resumes. Owned lifetime cleanup is verified even after an early launcher exit. This is trusted-local supervision, not a hostile-code sandbox.

### Executed results

- Reference and independently authored alternate app: both passed all 17 distinct named journey checks on the corrected source.
- Eight seeded defects were rejected for their exact expected application failure: inert UI, client-only UI, restart data loss, wrong create status, coerced boolean, duplicate IDs, phantom update and unsafe title HTML.
- Consuming Python 3.11 suite: **49 executed, 48 passed, 0 failed/errors, 1 explicit browser-environment skip** across seven modules. All six Windows process cases ran without skips.
- The separate real-browser regression passed without a skip. Do not add its overlapping cases or earlier core subsets to the consuming total.
- Specification and quality review `deleg_1fc8395f`: PASS/PASS, no required findings. Parent matched all 39 reviewed identities and all 22 consuming source inputs. All 343 C04/native inputs remained unchanged.
- Independent readback checked process streams, fixture/source/runtime identities, trace ZIP/JSON, actual positive SQLite values, screenshot signatures and closed retained server ports. Final evidence inventory covers 224 retained files.

## Evidence and reproducibility

Evidence is local and Git-ignored under `.agent-work/autonomy-quality/`; it is not included in the source commit:

- `c05a-final-readback-v1.json`: bounded C05a acceptance.
- `c05a-documentation-closeout-v1.json`: documentation/source/evidence reconciliation before the commit request.
- `c05a-final-evidence-inventory-v1.json`: primary evidence identities.
- `c05-challenges-v1/result.json`, `c05-challenge-readback-v1.json`: full ten-case qualification and independent readback.
- `c05-consuming-v1/receipt.json`, `junit.xml`, `process/`: consuming results and raw streams.
- `c05-core-v2`, `c05-browser-v3`, `c05-final-review-admission.json`, `c05-final-reviewed-hashes.json`: focused results and review admission.
- `c05-operator-archive-v1/`: four byte-preserved operator harnesses with original scratch-path provenance. They are archived, not automatically replayed; use a new output identity for any new run.
- `c05-commit-*`: checkpoint staging, security/graph and exact commit readback records created for this handoff.

Sealed test/readback records describe the pre-commit source snapshot, including an empty index and C05 then uncommitted. Do not rewrite them to pretend the commit already existed. Consult the separate commit readback for final Git state. Older failed/superseded runs are retained, not relabelled as current passes.

Known external verification prerequisites, not a frozen dependency closure:

- Python 3.11 verifier: `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/factory-quality/python311-env/Scripts/python.exe`.
- Native app Python: `C:/Users/pc/AppData/Roaming/uv/python/cpython-3.11.15-windows-x86_64-none/python.exe`.
- Matching browser: `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/factory-quality/c05-browser-runtime/chromium_headless_shell-1234/chrome-headless-shell-win64/chrome-headless-shell.exe`.
- Controller requirements: `playwright==1.62.0`, `psutil==7.2.2`. Discover actual executables/packages before rerunning. Scratch assets may be pruned; a missing asset is a prerequisite failure, not permission to invent a pass or silently use system Chrome/Edge.

## What is not done

C05a is a qualified checker for finite authored examples, not full C05 or an end-to-end autonomous Factory claim. The checker is not yet wired into Factory's final acceptance path. Complete effective dependency/config freezing, clean-install/export acceptance and missing-dependency/checker-tamper challenges remain C05b.

Real open-weight coding qualification (C06), native whole-app correction (C07), real-model application delivery (C08), hostile-code containment and hosted CI remain separate gates. No model inference, provider fallback, publication or deployment happened in C05a. Earlier scripted worker or hosted-model evidence does not qualify a new local model.

Workspace Rust formatting still fails on 18 unchanged baseline files; scoped C04 formatting passed. Do not reformat unrelated code or call the entire workspace green. Own-checkout graph assurance remains UNKNOWN because the checkout is unindexed/analysis did not complete; source review and executed tests do not substitute for indexed clearance.

## Next session: smallest useful continuation

1. Reconcile the actual commit, branch/status, retained readable evidence and current prerequisites. Do not rerun the completed C05a queue merely because an older section says pending.
2. Plan C05b around the existing `scripts/factory_artifact_acceptance.py` clean-export/native `final_command` seam. Keep native scheduling, lifecycle, ownership and repair budgets authoritative; do not create another scheduler.
3. Declare and freeze the effective checker code, dependency/runtime/config inputs outside candidate authority. Top-level package pins and a browser executable hash do not freeze transitive SDK/browser/Python/OS inputs.
4. Add failing missing-dependency/tamper/export cases before integration. Prove both valid implementations still pass and seeded app defects still fail specifically through the existing final-command path.
5. Freeze source, complete exact-hash review and required consuming verification, then independently read back exports, actual data and lifecycle evidence. Do not change test deadlines, force browser actions or treat infrastructure failure as product rejection.

Scope remains Factory-only. Do not edit sibling Research/REE worktrees, switch global toolchains, use a hosted fallback, push, merge or deploy without separate authorization. This wrap-up authorizes the local save point, not automatic implementation of the next milestone.
