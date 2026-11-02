# Native publication execution — bounded integration contract

Status: design for the next implementation slice, NOT installed or qualified. User authority remains All 3. Preserve the approved source-only backlog publications; never recreate their repositories/refs.

## Existing authority to retain

- Keep WorkflowState serialization unchanged. Its accepted/final_state continue to describe application acceptance, not proof of remote publication.
- A configured publication must finish before execute/step returns successful final completion. Application acceptance and publication failure/uncertainty remain separately inspectable.
- Reuse the native Journal lifetime lock, effect marker and exact-attempt fences; do not add another scheduler.
- PublicationPolicy/Plan validation and external pinned trusted helper already exist. Close review32c8dbf2's plan-level test gap before accepting that admission slice.

## Separate durable publication ledger

- Store one publication-state.json beside state.json, never in candidate-owned source. Bind it to the exact accepted application-state fingerprint, source repo/commit/tree, frozen policy and attempt ID.
- Create exclusively; never replace/rebaseline a foreign, missing-on-resume, corrupt or differently bound ledger to obtain permission.
- Lifecycle: pending -> running -> accepted, or running -> unknown. Failure after potential dispatch is conservatively unknown, not an invitation to rerun.
- Persist running intent before any helper creation, then acquire the native exact-attempt effect marker. Hold Journal execution authority through invocation and readback.
- A restored running ledger becomes unknown and blocks invocation. Existing unknown/failed outcomes block replay. An accepted ledger permits only source/policy/evidence validation, never another publish operation. Its explicitly pinned local verify-only helper mode may recheck the exact stored qualification pin without network, publisher dispatch or metadata rewriting; see native-publication-request-protocol.md. This closes hidden-raw-edit checks on resume without repeating publication.
- Extend marker conclusion narrowly for an independently validated accepted publication ledger. Match state root, exact attempt and empty sibling set before release; a stale state/ledger cannot clear a newer marker.
- Crash after accepted-ledger persistence but before marker release must reconcile those exact accepted bytes without repeating publication.

## Trusted helper invocation

- Recheck Plan::ensure_unchanged and publication input disjointness against original/current candidates immediately before dispatch; preserve all existing application checkpoint validation.
- Run explicit pinned program with -I -B and pinned script as argv, never a shell-built command. Establish helper imports explicitly under isolated Python flags.
- Append controller-owned operation and exact request path/SHA arguments defined in native-publication-request-protocol.md. The immutable request contains source repo/commit/tree, native state/final-stream pins and fixed output/readback paths. Accepted-resume verify also receives the original qualification FilePin from the native controller receipt; never recompute expected pins from current files. Do not trust candidate-provided path or destination metadata.
- Use the existing qualified bounded process/capture/lifetime primitive. Discover its actual interface and cleanup guarantees before coding; do not invent a parallel tree-kill adapter.
- Scrub coding/provider credentials and inherited overrides. Only the trusted publication environment may use the isolated Zoey credential store; no credentials enter prompts or candidate code.
- Keep bounded helper output and timeout. Timeout, malformed output, nonzero exit, failed cleanup, source/pin drift or uncertain readback retain unknown publication effects and its native fence.

## Acceptance protocol

- Helper returns one bounded typed JSON result and a pinned independent-readback artifact. Exact keys/types must be validated before crediting it.
- Require matching accepted source identity, zoey-bots target, fixed ref, published commit/tree, both bot actor IDs292583889, literal unknown_effect:false, source-only scope and owned cleanup.
- Verify the readback artifact bytes and source/control identity before persisting accepted. Exit0 alone is never publication acceptance.
- The real helper must independently read remote refs/tree/blobs/clean clone and preserve personal defaults/settings. Native trusted-helper conformance fixtures are not live GitHub qualification.
- Default workflows with no publication retain existing behavior/shape. Configured completion must not fast-return around a pending or unknown publication ledger.

## Required qualification

- Actual loaded-plan pin and frozen-shape mutation sensitivity; no public guard API widening.
- Legacy no-publication tests, successful configured fixture, refusal before helper creation, output/source/target/ref/actor drift, timeout/cleanup uncertainty.
- Restart from running/unknown, accepted no-replay, foreign/corrupt ledger, stale marker/ledger restoration and accepted-write/marker-release interruption.
- Exact build/source/artifact receipts plus independent review before broad consuming tests.
- A larger genuinely model-written application must later exercise the real trusted publication helper. No deployment or paid fallback.

## Downstream repair, unchanged

Use the existing slice-repair scheduler on a final serial whole-app validation/documentation node. Add opt-in node-specific repair and explicit non-repairable infrastructure classification; wrap every coding-worker invocation with one shared durable worker-call ledger. Three initial calls plus at most one last-node correction; keep final_command independent read-only approval. These features remain unimplemented.
