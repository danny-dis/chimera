# Native publication Journal fence slice

Status: next bounded implementation after reviewed ledger06b4/d6c3 and protocol4294/8ce7. Not full publication dispatch. Parent owns workflow/mod.rs registration; writer owns only workflow/journal.rs and NEW workflow/publication_journal_tests.rs. Do not change existing checkpoint/node/state behavior or serialization.

## Native capability

Add Journal::checkpoint_publication(fingerprint: &str, attempt: JobId) -> Result<()>.
- Open ONLY self.root/publication-state.json with caller-expected fingerprint using existing strict Ledger::open_existing and Journal atomic_write publisher. Never create/repair/adopt missing or corrupt metadata.
- Require the loaded outcome to be Accepted at exactly attempt. Existing ledger admission validates its source-owned receipt FilePin/path/size/hash. This credits the trusted controller's accepted ledger, not remote truth, source semantics or fresh publication permission.
- If the common effect marker exists, boundedly read it, require an object, decode original bytes for duplicate rejection, and require exact self.root, same attempt and EMPTY siblings. Older acceptance cannot conclude another root/newer attempt/wave.
- Recheck ledger bytes before clearing the marker. Remove only the validated matching marker; already-absent marker is idempotent ONLY after accepted bound ledger validation.
- Missing/corrupt/differently bound ledger, Pending/Running/Unknown, receipt drift, malformed/foreign/newer/wave marker preserve the fence and return an error. No helper/process/model/network call or outcome transition.

The final completion controller must validate its strict original request, result/readback, current source/policy and accepted-resume local verification before calling this method. This slice does not authorize or install that controller. Keep the existing ordinary checkpoint unchanged so old workflow regressions remain meaningful.

## Acceptance

1. Explicit missing-method compile control or old-checkpoint insufficiency control, clearly labeled—not fabricated runtime RED. Then real production-method tests of exact accepted conclusion, accepted/no-marker repeat, every nonaccepted state, missing/wrong/changed ledger/receipt, stale/newer/foreign/wave/malformed markers and ordinary checkpoint compatibility. Prefer focused tests/fixtures, no duplicated ledger implementation.
2. Compile and execute this registered Journal test module with fresh source/artifact evidence. Consume unchanged policy12+plan2 and ledger12/protocol15 guards plus existing workflow_recovery and workflow_execution when feasible under the original bounded queue. Required slice checks are the new Journal suite, existing workflow_recovery/execution and corrected ledger/protocol27. Wider workspace/clippy remain later native integration gates.
3. One Cargo queue, locked/offline, GNU/MinGW process-only environment, two consecutive >=1GiB RAM samples within120s before heavy/direct dispatch, qualified ownership/bytecode suppression, exact source/manifest before/after/path sets, compiler artifact manifest/test identity/fresh:false/debug assertions/overflow checks, raw names programmatically reconciled. Preserve all failed stages.

Graph: disambiguated Impl UID Journal query reports LOW/0 direct/0 processes; that indexed implementation node omits observed native callers. Actual execute.rs calls Journal::open/load/save/checkpoint/begin_effect and abort, with batch/integrate consumers. Treat this shared authority boundary conservatively and qualify legacy behavior; do not infer whole-workflow no-impact from zero index edges. New method has no production caller until the later controller slice.

No edits to ledger/protocol/contract/execute, manifests/lockfiles, private product/sibling source, original ghost-autonomy runtime/compiler/target, Python helper or shared browser writer. No new deps/framework, paid/model/GitHub activity, commits/pushes. Keep source under normal module size budget where possible. Parent registration is one module declaration; no public API expansion.
