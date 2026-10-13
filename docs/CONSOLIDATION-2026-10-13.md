# Ghost Factory consolidation — 2026-10-13

## Scope

The user authorized finishing and consolidating the collected worktrees, local merge into `main`, and reducing the registered worktrees to a small active set. This is consolidation of the existing trusted-local implementation, not a claim that the broader production-factory roadmap is complete. Remote publishing, paid compute and deployment are not included.

## Recovery evidence

A fresh inventory found 22 registered worktrees: 18 dirty and four clean. All were preserved in independently hash-checked ZIP snapshots (2,694 file records), including meaningful ignored settings, receipts and local data. Rebuildable outputs were excluded and their paths recorded. Full Git history was bundled and `git bundle verify` succeeded.

Recovery directory on this host:
`C:/Users/pc/AppData/Local/hermes/profiles/clara/services/ghost-consolidate/20261013-132522/`

- `inventory.json`: original exact HEADs, branches, statuses, byte hashes and snapshot locations.
- `history.bundle`: complete starting Git history and refs.
- `source-disposition.json`, `source-variants.json`, `diffs/`: newline-normalized source comparison, not copied-diff totals.
- `variant-disposition.json`: explicit decisions for 36 differing older source variants.
- `test-name-coverage.json`: no older test/helper function names absent from current source.
- `format-diagnostic.json`: all 17 formatting files exactly match fresh deterministic rustfmt output.
- `detect-changes.json`: repository-correct pre-commit scope analysis.
- Final qualification, review, main-transfer and cleanup receipts are retained alongside these files.

Backups preserve rejected/superseded drafts too; preservation is not mislabeled as implementation acceptance. Original branch tips are required to be ancestors of the consolidated main before obsolete local branch labels are deleted. Nothing is force-deleted merely to make Git status look clean.

## Worktree disposition

Each tree contributes identically retained content, a reviewed newer replacement, an already merged historical commit, or explicitly archival operational notes.

- `ghost-factory`: original main WIP is contained in the preservation base; retained as canonical main after fast-forward.
- `ghost-charlie-build-client`: client behavior and test cases retained in hardened client/split modules; interim scheduler/store prerequisites superseded.
- `ghost-charlie-build-integration`: selected advanced implementation and current acceptance harnesses, consolidated rather than rebuilt.
- `ghost-charlie-build-luna`: store/process/failure cases retained; engine-local `owned_process.rs` superseded by the shared `ghost-process` crate used by runtime and engine.
- `ghost-charlie-build-python`: Python bridge and tests retained; newer worker adapter fixes native Windows cwd/prompt delivery.
- `ghost-charlie-build-quality`: CI/quality contributions retained in integration.
- `ghost-charlie-build-review`: review snapshot's useful implementation retained or superseded by subsequent fixes.
- `ghost-charlie-build-sol`: scheduler, CAS and server-authority contributions retained with newer recovery/shutdown fixes.
- `ghost-charlie-review-fixes`: failure/evidence/validation and lifecycle work retained with newer focused regression coverage.
- `ghost-clara-execute-20261013-121025`: selected integration and controller-qualified formatting; intended future worker A after consolidation.
- `ghost-clara-format-20261013-121025`: all 17 formatter outputs validated and transferred; intended future worker B after synchronization.
- `ghost-marathon-20261011-211736-client`: clean preservation base already contained in integration ancestry.
- `ghost-marathon-20261011-211736-integration`: preservation base; marathon execution note retained in private recovery archive.
- `ghost-marathon-20261011-211736-process`: named failure-evidence tests retained in newer fixtures.
- `ghost-marathon-20261011-211736-python`: bridge/test files already identically collected in integration.
- `ghost-marathon-20261011-211736-quality`: quality/CI work retained; older formatting superseded by deterministic rustfmt. Simulated noop success is not restored.
- `ghost-marathon-20261011-211736-scheduler`: scheduler draft superseded by canonical CAS, tracked attempts and persistence-only recovery.
- `ghost-marathon-20261011-211736-store`: canonical store/CAS/locking contributions retained; older review note archived as historical evidence.
- `ghost-wt-cli`: committed branch tip already ancestral to main.
- `ghost-wt-engine`: committed branch tip already ancestral to main.
- `ghost-wt-runtime`: committed tip already ancestral to main; worker brief/log retained in archive.
- `ghost-wt-spec-intake`: committed tip already ancestral to main.

The shared store replaces old in-process check/write CAS, serialized admission replaces racing queue checks, tracked lifecycle tasks replace detached attempts, and canonical process ownership replaces duplicate guard implementations. Older snapshots must not overwrite those fixes just to manufacture a branch merge.

## Qualification and active-tree policy

The exact consolidated source must pass formatting, full Rust tests, strict Clippy, binary build, all Python tests, TypeScript build, real API/server/client checks and a source-bound worker acceptance journey before cleanup. Source and binary hashes must be bound to the final candidate; a retained earlier pass is not a fresh final pass. Independent review scope/results are recorded in the recovery directory, including any timeout or incomplete result.

Intended active set: canonical `ghost-factory` main plus `ghost-worker-a` and `ghost-worker-b`, all synchronized to the same accepted main SHA. Two worker lanes are capacity limits, not permanent continuously running model processes. One local Cargo queue with `CARGO_BUILD_JOBS=1` remains the initial host limit.

Broader roadmap items (output/resource quotas, graph/criterion contracts, checkpoint fencing, isolated execution, hosted CI/release and unattended operation) remain in `tasks/plan.md` and `tasks/todo.md`. Worktree cleanup does not declare them delivered. Trusted-local process guards, authenticated control APIs and cooperative held-out checks are not security-sandbox proof.
