# REE qualification — 2026-10-16

## Verified baseline and authority

Worktree: `ghost-reverse-engineering`, branch `feat/reverse-engineering-engine`, Rust implementation checkpoint `1fbe0e4`. REA remains pinned to installed package 6.4.0; the researched upstream source and installed package are different identities. Android knowledge comes from `newliver666/apk-reverse` at `4aaa586725313b4b58b653df72635925fcad2be1`.

The original real runs below use the source-bound CLI/server build receipt `.agent-work/ree/resume-20261015-221424/commit-build.json`. It binds 132 Rust/Cargo/configuration inputs and both executable digests. No Rust source or Cargo input was changed by the skill import or qualification-script improvements. Prior workspace regression was 434 Rust tests; that is the checkpoint's retained result, not a claim that those tests were rerun during every Python-only edit.

Receipts are local ignored evidence, not signed supply-chain attestations. Trusted-local testing is not a hostile-code sandbox or complete upstream semantic authentication. Passing these authored fixtures is not full REA parity, a release approval, automatic reconstruction or general program equivalence.

## Original real executions

Evidence root: `.agent-work/ree/live-20261016-081147/`.

### CLI, derived workflows and large output

- Actual feature trace, semantic trace, version comparison, export-shape comparison and view commands returned exit 0, with retained provider bytes and request/parent/hash bindings.
- Initial semantic literal query matched no seed. It is retained as partial/no-positive-path evidence, not positive traversal. A separately run parameter-seeded trace matched **1 seed, 3 nodes and 2 relations**, retaining **1 relevant unknown** and partial coverage.
- The export-shape selectors resolved, but the provider returned **2 unknowns** and partial coverage. No shape equivalence is claimed.
- The view returned a page containing `main.js` and `search.js`; it did not exhaust the provider's seven-item collection. Source-module counts and collection projections are not interchangeable.
- Large canonical output: **10,052,890 bytes**. The authored input contains **161 JavaScript files**; the raw graph exposes **152 unique source-module paths**, with partial coverage and **610 unknown evidence contexts** because the provider exhausted its own result budget. File capture and restart read-back preserved the exact evidence; complete analysis of all 161 modules is not established.
- The original expansion qualifier's `module_count == 161` assertion failed. That failure remains in `cli-attempt1.log`; there is no passing `cli-attempt1/qualification.json`. A separate `cli-reconciled-qualification.json` accepts only faithful large-output retention/read-back and the exercised workflow scope. It does not relabel the failed original qualifier.
- Actual large inspection elapsed **291.234 seconds**, with restarted read-back **5.593 seconds**. These observations are not a speedup benchmark.

Receipts: `cli-reconciled-qualification.json`, `semantic-positive-parameter/qualification.json`, plus original stream files/manifests and retained failed attempts.

### HTTP completion, cancellation and restart

- Authenticated actual inspection completed, returning inspection-specific metadata without builder verdict/patch/worktree fields. Unauthorized admission and caller-controlled dispatcher configuration were rejected.
- Earlier cancellation occurred after a real REA version probe, and completed/cancelled records survived an additional server restart with exact structured-job equality and CLI receipt read-back.
- A **separate stronger run** observed the server-owned Node process executing `analyze-javascript-application`, recorded its PID, creation time and command, cancelled that operation, then verified cancelled typed evidence and exact read-back after another actual server restart.
- This proves cancellation after observing an analysis invocation. It does not prove how far its parser progressed, resumable analysis, power-loss durability or independent exit of every descendant.
- The original HTTP/restart scripts compared parsed responses but did not retain all exact HTTP body bytes. Their CLI receipt hashes must not be presented as raw HTTP response hashes.

Receipts: `http-attempt1/qualification.json`, `http-attempt1/restart-after-cancel-qualification.json`, `http-active-analysis/qualification.json`, associated observed-process and CLI read-back files. The initial independent review predates the stronger active-analysis run; it does not independently approve that later run.

### Approved contract, builder and independent comparison

- Real REA inspection produced evidence for the authored `main.cjs` fixture.
- The selected source-module observation establishes file identity/location. The bounded-sum behavior statement is an **operator-authored fixture contract associated with that evidence**, not behavior automatically derived/authenticated from the observation. `approved_by` is a local fixture label, not independently authenticated human identity.
- The handoff produced an approved task; the existing Factory builder ran an **authored deterministic custom worker**, not an LLM.
- Actual builder log contains `tests_finished: pass` and terminal `run_finished: pass`, verified beyond CLI exit code 0. Original qualification summary did not itself retain their typed binding/log digest; that is a verification-strength gap addressed by the repeatable checks below.
- The correct candidate matched all four protected scenarios. The intentionally wrong candidate failed the signed and boundary-value scenarios: for the signed input the expected/original result was `-4`, while the wrong candidate returned `4`; for the existing bounds scenario expected/original was `-2`, while the wrong candidate returned `1000`.
- Comparison uses parsed JSON values, not byte-identical stdout: a trailing newline in one implementation is not a JSON-value mismatch.
- Original and protected evaluator/evidence files were unchanged. Four successful-domain scenarios do not establish every contract boundary, malformed-input rejection or general equivalence.

Receipt: `reconstruction-attempt1/qualification.json`, its actual builder JSONL and protected comparison outputs.

### Android knowledge/helper extension

- Pinned unmodified skill subtree and MIT license: **126 files / 2,101,629 bytes**. Independent archive comparison confirmed the exact bytes against the pinned Git source.
- The first-party passive checker reports integrity and PATH tool presence without upstream imports, process launches, device enumeration or installs. It keeps Android execution qualification and native CLI/HTTP operation flags false.
- Actual `apk_diff.py` smoke test handled tiny **non-installable authored ZIP fixtures** and reported one added, one removed, one same-size content-changed and one identical entry. No Android app/device/signing/decompilation qualification follows.
- Android tools were not found on PATH by that passive check. It was not an exhaustive whole-host installation search.
- `.gitattributes` disables text conversion for pinned vendor files. A real isolated Git add/commit/fresh-clone round trip with `core.autocrlf=true` preserved all 126 file hashes. No Ghost feature-branch commit was created by that fixture.

See [REE-ANDROID.md](REE-ANDROID.md) and [`skills/ree-apk-reverse/SKILL.md`](../skills/ree-apk-reverse/SKILL.md).

## Independent review and repair targets

Original review artifacts: `apk-independent-review.json` and `live-evidence-independent-review.json` in the original evidence root. They accepted the narrow claims above, not broader Android/runtime/automatic-reconstruction claims. The evidence review recorded claim-boundary warnings separately from confirmed vulnerabilities; those warnings remain restrictions, not capabilities.

Requested repairs:

1. **Unsafe-path test sentinel:** original test patched `Path.read_bytes` although implementation reads through `Path.open`. A premature vendor-read mutant survived the original test. The corrected sentinel permits only the lock file to open before invalid-manifest rejection; the normal test passes and the same mutant is caught for all twelve unsafe path cases. Logs are under `.agent-work/ree/review-fixes-20261016-092044/android-sentinel-*.log`.
2. **Builder acceptance:** require typed terminal pass and successful test events, bind expected job/worktree, and retain exact builder-log digest. CLI exit 0 alone is insufficient.
3. **Boundary/rejection verification:** execute explicit length, range, integer/type and malformed-input cases against both original and actual built candidate; keep this distinct from the existing Rust comparator's four JSON-success scenarios.
4. **Raw HTTP evidence:** retain exact bounded response body bytes/status and non-secret request identity, then verify completed/cancelled responses across restart against those bytes. No bearer token or authorization header may enter evidence.
5. **Repeatable CLI acceptance:** positive semantic traversal and raw/report count/coverage consistency must be required. Legitimate provider partial coverage is not silently promoted to complete.

All five repairs now have executable checks and fresh real-run evidence. No source review or unit fixture substitutes for those real executions.

## Final canonical repair qualification

Evidence root: `.agent-work/ree/review-fixes-20261016-092044/`. The serial runner's `final/qualification-stages.json` records **passed** for HTTP, CLI and reconstruction, with unchanged before/after qualifier/helper hashes and revalidated current Rust/Cargo/CLI/server build identities. This is acceptance of the scoped authored checks, not complete upstream capability coverage.

### Fresh CLI and large evidence

- Canonical tool: `scripts/verify_ree_cli.py`; receipt: `final/cli/qualification.json`. All five workflows passed the new returned-result binding checks: report/raw evidence ID and operation, ordered requested parents, complete admitted parameters with pinned defaults, and normalized parent/selector bindings. A request-file hash alone is not accepted as a returned-query binding.
- Feature trace: 2 matched seeds, 11 nodes, 13 edges. Positive semantic trace: 1 seed, 3 nodes, 2 relations, 1 relevant unknown and **partial** coverage. Export-shape comparison retains 2 unknowns and partial coverage. The view is a 2-item page from a 7-item collection, not full pagination.
- The fresh large run retained **10,052,908 exact canonical bytes**, observed **152 unique source modules** from **161 authored JS files**, and recorded all **9 missing module paths**. Its coverage remains partial under the provider's own result budget. The fresh stream has its own hash; it is not the older 10,052,890-byte stream reused as a new run.
- Actual fresh large inspection: **272.125 seconds**; separate restart read-back: **7.000 seconds**. Full canonical CLI qualification: **837.453 seconds**. These are observed timings on this host, not matched-input performance improvements.

### Fresh HTTP capture, cancellation and restart

- Canonical tool: `scripts/verify_ree_http.py`; receipt: `http/qualification.json`; raw capture: `http/http/index.jsonl` and its referenced body files.
- Retained **1,687 HTTP response bodies / 406,369 bytes**, each bound to method, path, request digest, status, byte length and body digest. Capture excludes authorization/cookie headers and does not store the generated bearer token.
- Owned pinned Node application analysis was observed before cancellation. Completed and cancelled records survived actual server restart with whole-job JSON equality, **equal retained GET-body hashes**, and separate equal CLI read-back/artifact hashes. CLI hashes are not substituted for HTTP-body hashes.
- Independent HTTP review checked all retained body/index bindings, ownership observation, restart comparisons and reviewed-source hashes. It did not rerun the server or certify parser progress, resumed analysis, all-descendant exit or power-loss durability.

### Fresh reconstruction, builder verdict and boundaries

- Canonical tool: `scripts/verify_ree_reconstruction.py`; receipt: `final/reconstruction/qualification.json`; actual full run: **158.515 seconds**.
- Real inspection -> explicitly authored approved contract -> actual deterministic Factory worker -> protected differential comparison passed. Correct candidate passed all four existing protected JSON-success scenarios; wrong candidate failed as expected. The contract is not automatically inferred and the worker is not an LLM.
- Builder job: `92ba79af-5b4c-45d9-8bba-6cee7bcf7d3a`; `tests_finished` and final `run_finished` both carry typed `pass`. Exact log SHA-256: `edef68c241f32808e049e2f9717d192530fb5cde59940d27e080c444b8866239`. The qualifier verifies expected job/worktree, lifecycle and successful worker exit, then rechecks the whole binding after independent comparison.
- Added **13 boundary/rejection cases**, executed against **both original and actual built candidate (26 executions)**. All matched. Sixteen values of 1000 returned 16000; seventeen values, values outside -1000..1000, fractions, non-arrays, missing/null values were rejected. Malformed JSON and a null top-level request exited 1 on both implementations. These are selected fixture exit semantics, not a universal stderr or equivalence contract.
- Each boundary run retains exact stdout/stderr, exit code, case/program/runtime hashes and a deadline. Node uses a 128 MiB V8 heap setting and a minimal environment without inherited Node injection variables or credentials. This is not a total-process memory quota or hostile-code sandbox.
- Original and protected approval/evidence/evaluator inventories remained unchanged.

### Regression, review and preserved failures

- Final Python regression: **213 tests and 202 subtests passed** in **474.25 seconds** (`python-final.log`). The 434 Rust-test/strict Clippy/build checkpoint remains valid for the unchanged Rust/Cargo inputs, but was not rerun for these Python-only repairs.
- Independent review found and the follow-up closed two new qualifier gaps: returned workflow identity/parent/query binding, and permissive JSON `NaN`/`Infinity`/`-Infinity` acceptance in builder logs. RED/GREEN logs are retained. Current-source follow-ups are `cli-final-review.json` and `reconstruction-final-review.json`; HTTP source/evidence review is `http-review.json`. These scoped reviews report no remaining blocking finding; they are not broad product/security certifications.
- The first repair-run CLI attempt was deliberately stopped after those review findings. `interrupted-for-review.json`, its successful prefix streams and the older failed all-161 qualifier remain intact. Interrupted output is not accepted as a final qualification. The final fresh run uses separate `final/` directories.
- At qualification time, before the subsequent completed-work commit, HEAD remained `1fbe0e4` and the new tools/tests/skill/docs were uncommitted; nothing had been staged, pushed or merged. Existing stashes and earlier evidence were preserved. That pre-commit reconciliation is recorded by `audit_final.py` / `final-audit.json` after checking source/review/build hashes, retained bytes, builder verdict/log binding, boundary streams, documentation links and Git state. The commit containing this update saves the completed work, not the broader capabilities listed below; local commit/index reconciliation is retained separately under `.agent-work/ree/commit-completed-*`.

## Remaining non-claims

Broader browser/native/managed/mobile/firmware provider qualification, real APK/device use, hostile-code isolation, complete semantic authentication, general AI reconstruction, upstream upgrade automation and governed internalization remain outside these checks. Peak-RSS reduction and speedup are not established: the original memory observer began at the tail of the CLI run and is unsuitable as a full-run peak benchmark.

## Documentation reconciliation scope

- `REE.md`: current entry-point claims, links and distinction between expanded JS integration and Android knowledge pack.
- `REE-HANDOVER.md`: prepend current source/evidence state, leave historical checkpoint statements explicitly historical.
- `tasks/ree/todo.md`: mark only the actually exercised narrow S4/S5/S6 gates; S7/S8 remain unqualified.
- This file: exact receipts, failed-attempt preservation, authority and remaining verification boundaries.
