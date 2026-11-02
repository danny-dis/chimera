# Ghost Factory — next-session handover

## Checkpoint status and latest authority

The user requested: **commit done work, prepare handover, explain done and left in simple English**. Implementation is frozen for closeout. This is an **unfinished native-delivery implementation checkpoint**, not an accepted automatic-publication release. Do not treat delayed process/review notifications as permission to resume coding after this closeout.

- Resume checkout: `C:/Users/pc/Documents/projects/ghost-delivery-native`.
- Branch: `feat/factory-delivery-native-20261102`.
- Inherited base: `ba355dc99666b6f06e655094b8cf0aad3172a453`.
- The local checkpoint commit containing this document is the save point; discover its exact ID with `git log -1`. No push, merge, deployment or visibility change is authorized by this closeout.
- Main roadmap: `.hermes/plans/2026-11-02-factory-complete-delivery.md`.
- Full earlier execution history and receipts: `docs/DELIVERY-NATIVE-HANDOFF.md`. This shorter document overrides its older pending/ownership paragraphs.
- Raw source-byte inventory: `.hermes/plans/delivery-native-checkpoint-files.json`. Git normalizes text under existing core.autocrlf=true; do not confuse canonical committed blobs with retained raw working bytes or silently rebaseline frozen evidence.

## In simple English

The safe publishing pieces are built: Factory can validate the intended source and destination, retain a durable publishing record, refuse unsafe retries, validate a trusted publisher's result, and refuse to remove another attempt's safety lock. The trusted Python publisher adapter has completed its component tests. A new Rust preparation step creates the records before the application is marked accepted.

**These pieces are not yet connected to Factory's normal finish/resume path.** A normal Factory run therefore does not yet automatically publish its accepted application. Bounded final-app repair and the larger model-written inventory app also remain unfinished.

## Already delivered applications — do not publish them again

- Public task tracker: https://github.com/zoey-bots/task-tracker-factory-XP, main `420bf8fdecb6007fec9ace791d038e66f867aeaa`. Application acceptance, independent checks, publication and later explicitly authorized public visibility were demonstrated earlier.
- Private legacy demo: https://github.com/zoey-bots/task-tracker-legacy-demo-factory-XP, main `cb319f307e28dc14168e72f99de240aed37dc42f`. It is honestly a legacy qualification demo, not the larger app.
- Go foundation checkpoint: https://github.com/zoey-bots/mote-go-factory-XP/tree/checkpoint/verified-file-agent-foundation, commit `1e7baf6692442cc6224080c440dc90c11f174118`. Exact remote effects were reconciled independently. Its native publication workflow failed after pushing and remains failed; do not replay or promote it. The Go product itself is unfinished.

## Implemented and component-qualified

These are bounded component approvals, not whole-pipeline acceptance. Counts overlap across runs; do not sum them into one total.

- Frozen publication policy and loaded-plan guards: 12 admission tests plus 2 plan tests, including actual removed-guard runtime RED controls.
- Durable publication ledger: strict object/duplicate handling, Pending/Running/Accepted/Unknown, exact attempts, receipt pins, terminal no-replay. Corrected ledger12 and protocol15 were independently rerun together as27 unique tests.
- Strict helper-result/readback protocol: exact identities, target/ref, both bot actor IDs, required flags, source-only tree and bounded pinned bytes.
- Journal completion fence: 12 independently rerun focused tests and consumed SPEC/QUALITY PASS `deleg_b1bef214`. Ordinary behavior preserved; exact accepted ledger/root/attempt required before releasing the marker. No caller installed yet.
- Native qualification/admission and request/local verification: reviewed components; actual saved native Windows path spelling compatibility corrected without rewriting metadata. Combined request/admission evidence57 tests/275 subtests is retained.
- Trusted Python helper: source review `deleg_4a67e9d8` PASS and current-source16 tests/43 subtests PASS in167.812s. Runtime import closure and waiter-error handling corrected with actual regression controls.52 source pins,2 harness pins, owned cleanup and complete frozen runtime reconciled. Synthetic controller fixtures are not paired actual-controller/live GitHub proof.
- Inventory API/physical SQLite checks: reviewed11-test component. Listener ownership checks: reviewed7-test component.
- Durable worker-call budget library and tests are retained, but dispatcher integration and whole-app bounded repair are NOT complete.

## New preparation step — executed, review not yet consumed

Files: `workflow/publication_prepare.rs` and `publication_prepare_tests.rs` under `crates/ghost-engine/src/`.

- Prepares an immutable9-field request and Pending ledger before caller saves application accepted=true.
- Pins exact prospective Journal.save bytes, original final stdout/stderr, source commit/tree, policy, exact reserved attempt and readback.
- Existing-only accepted resume refuses to recreate missing authority; preaccepted orphan recovery does not replace requests or repin changed evidence.
- Supported two-worker execution contract is preserved. No helper dispatch, application save, marker mutation or network action occurs here.
- Caller must first durably persist final-Accepted/application-accepted=false state. The driver does not yet implement that ordering.
- Writer Cargo12 focused tests passed; a later redundant180s direct run timed out and remains unqualified.
- **Parent independent exact-artifact run subsequently PASSED all12 tests**, serialized with180s per case/900s total, completed302.266s. All358 source paths, compiler/artifact binding, debug/overflow assertions, owned cleanup, harness and frozen runtime matched.
- Source hashes: preparation `2952ea0111d1df03b93b3cd0e8b56d7155a7b850864ce8dd9ec94b3109663190`; tests `f8cd6c6046e5219cc88644ebd05d276971c2f3d6f0cc41251d8fa1665ca6d7ec`.
- Independent read-only review `deleg_e8e09c84` / `sa-0-baa69a16` was requested to return at closeout. A stop attempt reported no live agent; its actual verdict was not yet delivered/consumed. Recover the saved transcript/result, verify identities, and do not infer PASS.
- Files exceed the size guideline (483/562 lines); review maintainability without artificial splitting or speculative abstraction.

## Browser continuation — not accepted/frozen as a whole

The earlier invalid-input observer revision passed23 exact tests (12 Browser +11 unchanged API),58 Browser launches/57 primary identities and44 negative fixtures. Parent independently audited that evidence and reran3 positive journeys. Those results are **historical for the latest source**.

Review `deleg_89a946a4` found a phase-provenance gap: responses were tagged when they arrived, not when their request began. Delayed422 responses combined with persistent status text could be attributed to the next action. This was a source hypothesis requiring real reproduction, not proof of a product bug.

Correction writer `deleg_944dc099` / `sa-0-01328229` was explicitly stopped for this closeout; live-child listing afterward showed only the read-only preparation reviewer, not this writer. Its current source changes are preserved as unfinished continuation:

- Browser SHA `2d0820969b845bbe9e46b204973652f36944111f7e1a02b2bfb08a03a2f667ef`.
- Tests SHA `e78737e3c936b4dc8e472c7d8c4b326dce3a247fdaad3e4545f3fcc4bb2e4ba8`.
- Scratch evidence root `inventory-late422-20261102` contains red/green-late and multiple final-batch receipts, retained failed attempts and timeout recovery. Parent observed completed positive focused phase reports, but has NOT independently reconciled the entire new matrix or consumed a correction review. Do not claim whole current-source acceptance.
- Every validation observation must retain semantic_review_required=true. Ready/old generic text is not automatically meaningful error feedback. Semantic review, complete checker/service launch, explicit port, actual --db binding, OS-process restart and immutable whole-checker runtime acceptance remain open.

## Next work, in order — only when continuation is authorized

1. Reconcile the stopped browser writer's partial result, source hashes and completed/failed receipts. Finish only missing qualification/review; do not blindly replay or count duplicate split legacy test IDs as unique tests.
2. Consume the preparation review against the saved current hashes and parent12-test proof. Address required findings through reproduction, not speculative fixes.
3. Connect the native preparation, bounded helper capture, strict result/readback/controller receipt and ledger transitions to actual execute/step/resume. Preserve no-policy behavior and app acceptance separately from publication failure. A final-Accepted/accepted=false restart must not rerun final_command.
4. Qualify Pending resume, Running->Unknown refusal, accepted verify-only/no-publish, immutable original qualification pin, missing/drifted evidence, stale/foreign markers and every prepare/save/effect/acceptance crash boundary. Consume actual-controller fixtures separately from live remote truth.
5. Integrate durable reserve-before-worker-call budgets and one bounded final serial whole-app correction. Infrastructure/unknown effects are not repair permission.
6. Freeze the whole inventory checker/contract/runtime, requalify the authorized free coding route, then generate the larger app through real Factory. Budget remains3 initial worker calls+at most1 correction, not unlimited inference calls. Require independent browser/API/physical SQLite/restart acceptance and actual trusted Factory publication to a fresh private Zoey repository. No deployment or paid fallback.

## Evidence and operating boundaries

Scratch prefix: `C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch/`.

- `native-helper-import-closure-20261102/green-short-methods/receipt.json`: current helper16/43 pass; earlier timeout/long-path runs stay failed.
- `native-journal-parent-20261102/receipt.json`: parent12 Journal pass.
- `publication-components-parent-20261102/receipt.json`: parent27 ledger/protocol pass.
- `native-request-parent-20261102/green/receipt.json`:57/275 request/admission proof.
- `pp-20261102/verification.json` and phase receipts: preparation writer build/RED/GREEN and retained duplicate timeout.
- `native-prepare-parent-20261102/{run.py,receipt.json,consuming/}`: completed independent12 preparation pass; process `proc_9073c26e785f` already exited0 when closeout attempted stop.
- `inventory-invalid-parent-20261102/receipt.json` and `inventory-invalid-input-20261102/parent-server-client-disabled/`: historical observer audit and parent3 journeys.
- `inventory-late422-20261102/`: unfinished newer Browser correction proof; preserve all failed/interrupted envelopes.
- Delegation transcripts: Charlie `cache/delegation/live/<delegation-id>/task-0.log`.

Preserve frozen original `ghost-autonomy` (O), dirty `ghost-autonomy-delivery` (D), `ghost-factory` main and Research/REE siblings. Native continuation lives only in this N checkout. Never rebuild into O's pinned target or alter its runtime.

Use one Cargo queue, process-local Rust GNU/MinGW paths, locked offline one-job commands and compatible D/target. Python supervisors use -B BEFORE protected imports; frozen children -I -B or -I -S -B as the retained harness specifies. Verify all5117 unique frozen files and six complete path inventories before/after consuming runs. Expensive dispatch requires two consecutive>=1GiB available-RAM samples within120s. Keep short fixture temp roots and qualified owned-process cleanup; do not extend product deadlines to hide infrastructure failures.

GitNexus index does not cover new symbols merely because HEAD matches its indexed base. Missing targets are UNKNOWN, not LOW. Closeout ran `detect_changes --repo ghost-delivery-native-20261102 --scope staged --limit 30`:55 files,78 changed symbols,6 affected execution flows, HIGH risk, principally shared Plan/contract/Journal paths. This is a blast-radius warning, not proof of a defect or acceptance of unindexed code. The first unscoped invocation refused because multiple repositories were indexed; the explicit target succeeded. `git diff --cached --check` reports one existing blank line at EOF in native_publication_helper.py:288. Its tested raw020a hash was preserved rather than editing qualified source during closeout; the diagnostic is NOT reported clean. The native capture interface also needs honest cleanup-evidence mapping; see `.hermes/plans/native-publication-capture-observations.md`.

Keep `GH_CONFIG_DIR=C:/Users/pc/AppData/Local/GhostFactory/github` isolated, bot account ID292583889, personal default danny-dis unchanged. No credentials in coding prompts, argv, source, logs or commits. Existing publications and uncertain journals must never be blindly replayed. This closeout authorizes a local checkpoint only.
