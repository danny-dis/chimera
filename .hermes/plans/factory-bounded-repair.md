# Factory explicit bounded workflow repair

Base: main / ba4fe6c. User authorized implementation: "Start building again", then authorized a local checkpoint and handoff: "Commit done work and prepare to handover to next session". Factory only; preserve tasks/todo.md and the unrelated Research plan. Local commit is authorized; push, inference provisioning, deployment and Research/REE changes remain outside scope. Close out as an unfinished implementation checkpoint, not completed repair-milestone acceptance.

## Findings and boundary

The canonical slice runner already retries up to twice, supplies criterion feedback and retains attempt-specific criterion reports. Do not create another retry engine. Workflow ownership currently validates only the final accepted candidate; the main patch is overwritten between attempts. Legacy CLI/library behavior and old journals must remain compatible.

Add an optional approved-plan `repair: {"max_repairs": 0..2}` contract. Omission preserves the legacy runner and serialized plan shape. Explicit policy opts into strict repair eligibility and per-attempt evidence. The policy is frozen with the plan and durable workflow contract; resume cannot change/remove it.

## Contract

- One initial build plus at most the explicit number of repairs, driven by the existing loop and original worker. Same retained candidate workspace; accepted checkpoints remain untouched.
- Include original file ownership in every worker prompt. Check the complete candidate's changed paths after every worker completion, before any verifier or subsequent worker. Reject scope escape immediately even if a later worker could undo it.
- Only completed, nonzero verification checks on a stable candidate with retained evidence permit another attempt. Worker nonzero exit, no changes, missing evidence, changed frozen inputs/HEAD or verifier mutation stop. Transport/IO/timeouts/cancellation remain errors and workflow Unknown, never replayed.
- Retain binary-capable candidate patches and exact Git trees for each worker attempt and post-verification state, plus regression output, existing criterion output/reports and worker logs. Fail closed on publication failure. Preserve previous failures after success.
- Existing parallel integration still independently requalifies the exact combined tree. No repair of integration conflicts, failed persisted nodes, Unknown effects or final acceptance. No automatic test/spec weakening.
- Trusted local only, not sandboxing or automatic planning/model qualification.

## Thin slices and verification

1. Finish/read back existing final-v2 queue on unchanged sources; refresh index and run upstream impact before symbol edits. Preserve all old receipts.
2. Add strict policy/attempt helpers and an opt-in runner seam; add policy to plan freeze and workflow build path without breaking legacy entrypoints or serialized old contracts.
3. New regression tests: bad code -> feedback -> repair -> accept; exact max budget including zero; per-attempt patch reconstruction; repaired attempt scope escape and first-attempt escape cannot be hidden; nonzero worker and transport failure stop; verifier mutation/missing evidence stop; changed policy blocks resume; parallel combined-check rejection remains.
4. Run RED for a focused missing behavior, GREEN consuming target, source review, formatter and strict preflight. Freeze corrected sources for one consuming verification queue (engine/CLI, Python, app proof, workspace lint as resources permit).
5. Update WORKFLOW-EXECUTION.md and FACTORY-HANDOFF.md with runnable policy, observed receipts and remaining gates. The subsequent user request authorizes a reviewed local unfinished checkpoint and handoff, not a push or milestone acceptance.
