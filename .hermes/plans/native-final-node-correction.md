# Final serial validation-node correction — implementation contract

Status: planned integration; not installed or qualified. This refines the existing complete-delivery roadmap and original inventory contract63. It does not authorize another workflow lifecycle, failed-final-command replay, paid routes or deployment.

## Chosen path

Use backend -> browser/docs -> whole-app validation/documentation, with one corrective worker call inside the third node's existing SliceRunner repair loop. Preserve WorkflowState and final_command's terminal read-only approval semantics. Use the existing durable final_budget ledger for every initial/internal/corrective worker dispatch. Source review revealed that ordinary NodeBudgets defaults otherwise permit two retries; opt-in admission must explicitly select zero repairs for ordinary nodes and one only for the designated final node.

The research delegate's alternate final-failure lifecycle is not selected: it adds state/recovery mechanisms unnecessary for this already-approved three-node contract.

## Minimal opt-in plan policy

Proposed `final_correction` object: `{node_id, limits}`. Reuse FinalCorrectionLimits, admitting this bounded first version only with max_repairs1/max_worker_calls4 and a supported final_timeout_secs. The existing node supplies spec/checks/test_command/ownership; do not duplicate those in a second corrective specification object.

- At most3 initial nodes; designated validation node is the unique terminal dependency sink and has every other node in its transitive dependency ancestry.
- Explicit global repair.max_repairs0. Derive max_repairs1 for the designated node only. Existing no-policy behavior and serialized no-policy shape stay unchanged.
- Final-node ownership covers the approved complete application scope, including required docs but excluding frozen operator metadata/controls.
- Typed whole-app outcome admission is mandatory for that node before any coding dispatch. A legacy plain shell checker cannot authorize its correction.
- Freeze policy through Plan.shape/ensure_unchanged and existing spec/check sidecar bytes. Preserve public execute/step signatures.

## Accounting and dispatch

Initialize the budget exactly once under held Journal authority, before the first durable workflow save/dispatch; resume is existing-only. Bind fingerprint to the effective frozen workflow contract/source origin/base. A lost/corrupt authority file, reservation write error/acknowledgement loss, duplicate request or changed binding refuses further dispatch; never reconstruct expected usage from today's state.

Share one BudgetedWorker across all nodes and the designated node's one retry. Compose an opt-in LimitedWorker inside it to cap request wall time at240seconds and zero retry hints while preserving request identity. The qualified adapter/profile, not a nonexistent native step field, enforces16 configured steps. Existing CLI RuntimeBridge honors request wall time through Supervisor. Timeout/cancel/drop consumes its reservation and preserves native Unknown/no-replay behavior; a generic SliceWorker wrapper is not an OS-process cleanup guarantee.

Reconcile durable reservation identities with retained native worker events before resumed dispatch. Three one-call ordinary nodes plus one designated retry enforce the3+1 split without a new phase-accounting framework. Do not expose a fourth ordinary node or general inner repair.

## Typed criterion outcome boundary

Add an opt-in frozen outcome contract to the criterion check plan, leaving legacy checks unchanged. The whole-app check emits one bounded JSON object on stdout, independently of retained stderr. Proposed required identity/outcome fields:

- schema_version1, profile, app, candidate_tree, configuration_sha256, runtime_sha256.
- passed boolean, status passed/application_failure/infrastructure_failure/unknown, unknown_effect boolean.
- source_unchanged, controls_unchanged and owned_cleanup observations; original evidence/report pins and failed_check identity.

The exact wire must be fixed and reviewed before implementation. Reject arrays at object boundaries, duplicate/unknown fields, wrong JSON leaf types, nonfinite/trailing data and over-cap results. Bind negative results to the same exact app/profile/tree/config/runtime as positives. Existing task-profile read_grade is NOT sufficient failure authority: a direct controlled probe admitted foreign/missing negative identities. Do not silently tighten unrelated legacy grader defaults; validate at this new opt-in boundary.

Only a normally completed, source/evaluator-stable, cleanup-qualified application_failure permits the one retry. Infrastructure/unknown/malformed/missing/foreign results, candidate drift, worker nonzero, no-op, unowned edits and missing evidence stop without correction. Do not convert stderr text or an arbitrary exit1 into defect credit. Keep original failed evidence intact.

The final node can run full behavior on its staged, source-bound candidate; final_command independently checks the committed clean export after all nodes pass. Do not attempt to clone HEAD during a staged criterion and claim it contains the worker's uncommitted changes. Exact candidate tree/raw bytes must be bound before/after the criterion, including negative outcomes.

## Required consuming integration

- Derive node-specific repair policy in batch build and every original-checkpoint/provenance validator; global policy0 cannot validate a legitimate final-node repair1 archive.
- Extend CheckAssessment with typed application-defect authority and require it before RepairScheduled for the opt-in final node. Existing completion/source-tree checks remain necessary but do not distinguish normal infrastructure exit2 from an application exit.
- Reuse SliceRunner per-attempt patch/tree/report/regression archives and fail-on-noop/extra-file behavior. Do not manually clean a worker candidate to manufacture acceptance.
- Requalify every prior node's original criteria/regressions on the corrected combined tree, reusing integration verification logic. Then run unchanged whole-app final approval on a clean export before publication.
- Prove legacy no-policy, first-shot success, one known-defect repair, nonrepairable outcomes, runtime/config/source drift, exhaustion, reservation faults, shared concurrency, cancellation/interruption, accepted resume and immutable original failure evidence.

## Whole-checker prerequisite

Inventory API/browser/listener components are not yet a complete runner. Reuse qualified Server/OwnedProcess lifetime, support both port0 and explicit port without weakening old defaults, verify actual --db storage and OS restart, and preserve meaningful-error semantic uncertainty until independently resolved. Freeze checker/config/runtime bytes and complete inventories outside candidate ownership before generation. Retain old ghost-autonomy runtime unchanged; new inventory controls require their own explicit frozen closure.
