# Ghost Research → Factory bridge

**Status: experimental opt-in bridge-only distribution for Factory. Research remains a separate executable and source checkout; scientific qualification and production adoption remain open.**

This is an explicit local operator bridge, not a new always-on service. Research remains an independent executable with its own authoritative store. Factory receives only a separately approved task; it does not adopt a finding automatically.

## Safety and scope

- Trusted cooperative local execution only. A worktree, Python subprocess or permission declaration is not a hostile-code sandbox.
- No model-policy option, inference, provisioning, automatic retry, merge, push or deployment is added by this bridge.
- Reports retain their native evidence kind, decision, limitations and adoption eligibility. Failed and DEFER outcomes are not rewritten into success. Fixture-conformance results do not become scientific findings.
- Every executable has an explicit absolute path and literal `sha256:`-prefixed digest. Native status/raw artifacts are rechecked before handoff; bridge receipts do not replace Rust's state machine.
- Handoff templates default to unapproved, no operator and no disclosure. Execution additionally needs exact approval bytes and invocation-level trusted-local consent. Operator names are local declarations, not authenticated human signatures.
- Research reports can contain query-level details even when their raw artifacts are excluded. Do not forward the whole report/private raw data to a worker by default. Only the explicitly pinned operator-authored spec is deliberately disclosed.

## Operator commands

Run `python -B scripts/research_factory_bridge.py --help` from the Factory or Research checkout containing this bridge. All file/directory arguments must be absolute and must not traverse symlinks, junctions/reparse points or Windows alternate streams.

1. `configure --root NEW_ROOT --research RESEARCH_EXE --research-sha256 TAGGED_DIGEST --timeout-secs 300`
2. `submit --root ROOT --study-id STUDY --benchmark-root REGISTERED_BENCHMARK_ROOT --python ABSOLUTE_PYTHON`
3. `run --root ROOT --study-id STUDY --allow-trusted-local`
4. `status --root ROOT --study-id STUDY` or `cancel --root ROOT --study-id STUDY`
5. `collect --root ROOT --study-id STUDY --output NEW_COLLECTION_OUTSIDE_STORE`
6. `verify --root ROOT --collection COLLECTION`

Submission captures a finite configuration study; it does not dispatch trials. Run is synchronous and one-use at the bridge boundary. For a long-running operation, the operator can invoke status/cancel separately against the same root. After controller interruption, inspect native status; do not delete dispatch intent to retry. A durably completed lifecycle is not necessarily a successful research report.

The example uses the explicit 300-second Research deadline exercised on the loaded host; this is not a change to the bridge's default. Shorter deadlines can conservatively leave an operation uncertain rather than making it safe to replay.

The bridge root contains configuration, dedicated native `store/`, retained per-invocation `operations/` and non-reusable dispatch intents. New destinations use exclusive creation and preserve incomplete operations. Timeout/overflow or interrupted execution remains failure/uncertainty; parent exit does not prove every descendant or external effect stopped.

## Approved engineering handoff

`template` requires an existing collection, operator-authored spec plus adjacent `SPEC.md.checks.json`, explicit Factory executable/digest, clean target repository, worker executable/digest, literal worker arguments and pinned worker files, regression command and allowed candidate paths. See `template --help` for exact flags. The generated declaration is intentionally not executable until separately completed.

`execute --root ROOT --approval APPROVAL_JSON --approval-sha256 TAGGED_DIGEST --allow-trusted-local` consumes an approved declaration once. It is an engineering exercise—not research adoption—even when the input report says fixture ADOPT. A DEFER/no-selected-candidate report may inform an explicit operator-authored task but cannot be represented as a selected winning implementation.

The Factory command must produce actual worker, check and final typed passing evidence. The retained candidate, not the original branch, is the output. Native failure, changed approval/spec/checks/repository, stale evidence and unknown effects must stop rather than authorize replay or adoption.

The generated declaration also defaults `operator_authored_task` and `engineering_exercise_acknowledged` to false. A separately completed declaration must explicitly set all four consent fields (`approved`, `disclosure_approved`, `operator_authored_task`, `engineering_exercise_acknowledged`) to true and name the declaring operator. Hash the completed file's exact bytes; the template's earlier digest does not approve the edited declaration. Worker/checker helper files must be listed and pinned in `worker_files`, not merely mentioned in a shell command.

Current scope accepts a single successful, unrepaired Factory attempt. Repaired or ambiguous histories are refused, not silently interpreted as equivalent success. Cancellation, failed-selection and bounded negative Research reports remain inspectable but cannot authorize Factory execution. Missing failed-trial configuration artifacts are labelled as reservation-only identity rather than fabricated raw evidence.

## Evidence readback

Collection follows the typed native bundle manifest through benchmark, evaluator, protocol and ranker inputs (plus paired data when present). Every referenced blob's literal digest and length is checked. Candidate configurations are tied to native reservation/observation events and their own retained trial artifacts; selected candidates must agree with the frozen native finalist. Native negative reports that omit evidence scope/detail retain those omissions; collection separately records scope derived from the immutable plan.

No input text or raw report is automatically inserted into the worker prompt. Privacy still requires operator review of the authored spec, checks, program and arguments; path checks are not a content-disclosure detector. A separately approved custom worker has host access and could invoke other tools or services. This bridge does not itself provision or qualify a model, and its permission declarations do not enforce OS-level isolation.

## Verification

New test suite: `python -B -m unittest discover -s research/factory-bridge/tests -p 'test_*.py' -v`.

The original Research-checkout acceptance below is retained at `C:/Users/pc/Documents/projects/ghost-research-m0/.agent-work/factory-bridge-20261018T150601Z/`; these are historical exact-source receipts, not artifacts copied into Factory:

- `qualification-queue-v3/receipt.json`: all **71** discovered bridge tests passed; exact named IDs and all **16** runtime/script/test-helper hashes reconciled. Tests took **248.453 seconds**.
- `e2e-v5/receipt.json`: real native offline engineering journey passed **25 checks** across **28 commands**. Outer process elapsed **264.844 seconds**; controller-internal elapsed **225.797 seconds**. No inference was invoked.
- `active-cancel-v2/receipt.json`: separate active-owner cancellation after a native baseline launch intent; run returned `cancelled`, final status had no unresolved attempts, and the negative report was collected. Elapsed **44.953 seconds**. This does not independently prove descendant-handle termination.
- `final-review-v3/review.json`: independent exact-source static **PASS**, closing the concrete evidence, negative-report and nested-schema findings. Its 28 pure checks are not native campaigns or additional bridge-suite test cases.
- `final-acceptance-v1/receipt.json`: fresh parent readback of the native finding, actual Factory JSONL/contract/criterion outputs, retained candidate, receipt pins and active cancellation. All **273** original Research and **161** Factory producer source identities matched; both project HEADs and preserved pre-existing WIP matched the baseline.
- `existing-regressions-v1/receipt.json`: **194** existing Python regressions passed earlier in this implementation run; named counts and log hashes reconciled again at final readback. Original code remains unchanged. No fresh full Rust suite/rebuild is claimed.

The real finite Research result remained **DEFER**, with no selected candidate and production adoption false. Its collection verified **44** distinct raw artifacts. The explicitly scripted engineering worker recorded exactly this approved negative summary; it did not implement a research-discovered improvement:

```json
{"study_id":"ordinary","decision":"defer","evidence_kind":"fixture_conformance","research_adoption":false}
```

Factory job `c684519c-3b5f-47f7-ad26-2b05ee7c5f88` produced a checked retained candidate commit `bc93c8a4513f4a6f63e1998bf3623fc6d4039aa1`, tree `31d8cb0b9ed9637b68024aa8562c9a7a0cd04aec`, on the isolated fixture base `21b4b563cf465b5264a8c8e684503b73e8e5da92`. Only `research-summary.json` and `worker-request.json` changed. The original seed branch received no generated summary. Approval reuse and native campaign replay were refused; neither Factory main nor the Research project branch was committed, merged, pushed or deployed.

Qualified executables (do not substitute mutable target/debug binaries):

- Research `C:/Users/pc/Documents/projects/ghost-research-m0/.agent-work/adaptive/resume-20261017/frozen-v4/ghost-research.exe`, `sha256:af1b1efeb094806cf8258d744383d8df05703565047199a64dde572f13a4487d`.
- Factory `C:/Users/pc/Documents/projects/ghost-factory/.agent-work/bounded-repair-resume/final-v1-frozen/ghost-cli.exe`, `sha256:a5c9161482558483e908f73ea5122493a01087970ee481905c69bff26435fe86`.

The exact real qualification command is retained in `qualification-queue-v3/receipt.json`; it uses `scripts/verify_research_factory_bridge.py --allow-trusted-local-fixtures`, both executable pins, Factory's source-bound qualification receipt, a new absolute output directory and `--research-timeout-secs 300`. Reruns require a **new** output directory; do not reuse old campaign IDs or remove intent fences. Failed/interrupted development generations remain preserved and are not acceptance.

These are single loaded-host timing measurements, not a claimed speedup. Source-bound frozen executables were reused; cross-platform operation, authenticated human approval, comprehensive hostile-code isolation and production workloads are not established by this fixture.

Remaining broader milestones: a capable self-hosted proposer, Factory-relevant independently labelled benchmarks, scientific provenance and fair search accounting, generated-code isolation, HTTP/MCP control-plane integration and governed production adoption.

## Bridge-only integration

The distribution intentionally does not import the older Research branch's Rust workspace/runtime changes into Factory. Keep the standalone Research checkout, frozen executable and raw acceptance evidence; neither replacing them with Factory binaries nor deleting that worktree is part of this integration.

When qualifying from Factory, supply `--research-source-root C:/Users/pc/Documents/projects/ghost-research-m0` to `scripts/verify_research_factory_bridge.py`, alongside the existing executable pins, Factory source root/qualification and a new output directory. This reads Research's captured conformance fixture and frozen source manifest from that separate checkout while protecting the bridge's own source/test/helper inventory in Factory. Running the qualifier from a combined Research checkout still defaults to its own root. A missing Research source root is a controlled refusal, not permission to synthesize a fixture or skip source checks.
