# Native publication integration order — crash-safe request preparation

Status: selected implementation sequencing, not installed native behavior. Complements native-publication-execution-contract.md and the fixed request/result protocols. Do not change WorkflowState serialization or the approved generated projects. Prerequisites now include corrected protocol and ledger object-shape guards; their component tests are not the hook.

## Why two native boundaries are necessary

Writing application accepted=true before reserving publication creates a restart gap: an accepted workflow could lack its publication ledger. Recreating missing publication authority on that resume would violate no-rebaseline rules. Prepare the immutable publication request and Pending ledger BEFORE saving application acceptance; invoke the helper only AFTER that acceptance is saved and validated.

## Prepare, while final_state is Accepted and state.accepted is still false

1. Retain native Journal ownership. Recheck the plan, all publication inputs/disjointness, accepted checkpoints, current accepted commit and its immutable tree. No helper or external action is allowed here.
2. Clone the verified application state in memory and set accepted=true. Serialize it with the SAME pretty serializer that Journal.save uses. Its exact prospective bytes determine the original native_state FilePin; the helper cannot use that pin until those bytes are actually persisted.
3. Capture original final.stdout/final.stderr pins now, from the completed native final attempt. Never mint replacement expectations on accepted resume. The current state/contract contains the admitted policy and original/current source identities.
4. Reserve one native attempt directory outside all candidates, choose its JobId, and construct the fixed nine-field request, including ordinary safe absolute wire paths, accepted source commit/tree, target/ref, predetermined readback and the three original evidence pins. Write publication-request.json exclusively under the owned state root. Do not scan/adopt arbitrary attempt directories.
5. The publication fingerprint binds exact immutable request bytes. Its native_state pin binds the complete prospective accepted state/policy, while source/tree and original streams are explicit. Create publication-state.json Pending exclusively before saving accepted=true.
6. A legitimate interrupted prepare may have request present and no ledger while app accepted=false/final Accepted: verify the existing request against the exact prospective state, admitted policy, accepted identity and ORIGINAL stored stream pins before completing Pending creation. Do not replace bytes or repin streams. An orphan never-dispatched empty attempt remains preserved.
7. Then save the actual accepted app state and conclude only its original final-node marker. Check the real state file now matches the request pin. Application acceptance remains inspectable even if later publication fails.

## Complete or resume, with the app already accepted

- An accepted workflow must not take the old early return around publication. Handle configured publication before ordinary marker conclusion; the current marker may belong to publication, not an application node.
- No publication policy: preserve legacy behavior, state shape and ordinary checkpoint rules.
- Configured publication: request and ledger are mandatory. Missing/corrupt/differently bound bytes refuse; accepted resume never creates a new ledger/request or replaces expected pins.
- Pending: revalidate the exact request, app state and original evidence/policy; conclude only a legitimate app-final marker if present. Use the request's already reserved exact attempt JobId. Persist Running intent, then acquire its exact native effect marker, then create the helper process. No second scheduler.
- Running restored from disk: persist Unknown if possible and refuse publish invocation. Unknown is terminal/non-replayable. Failed/malformed helper/capture/pin/cleanup paths retain uncertainty and the effect fence.
- Accepted: validate the exact stored controller receipt, original stdout/readback pins and strict result protocol, current policy/source, then run ONLY the pinned local verification operation with the ORIGINAL qualification FilePin from that receipt. It cannot call the publisher/network or rewrite proof. Never rerun PUBLISH, app final_command or coding work.

## Native helper invocation and accepted controller receipt

Use pinned program -I -B pinned script plus frozen args and controller-owned --operation/--request/--request-sha256; verify adds only --qualification-pin from the original accepted receipt. Reuse the actual ghost-process bounded capture API after inspecting its receipt/lifetime guarantees. Keep scrubbed profile-location metadata needed by trusted GitHub CLI separate from coding/provider credentials; never pass credential values on argv.

Retain bounded raw stdout/stderr and process receipt before interpreting output. Fixed readback is opened with bounded regular/non-reparse admission, not an adopted helper-chosen path. The accepted controller receipt binds request, raw publication stdout/stderr, process receipt, readback and qualification FilePins. Validate all strict object boundaries and duplicate keys from original bytes; do not repeat Serde's positional-array acceptance mistake.

Persist accepted ledger only after typed stdout/readback, current source/evidence/control/policy and cleanup all validate. Journal publication-marker conclusion must reopen its OWN bound ledger, require Accepted at the exact expected attempt, and match its own state root plus empty siblings. Only then may the matching marker be removed. Crash after Accepted persistence but before marker release must validate those exact accepted artifacts and use local verification, not publish again. A newer/foreign marker must survive an older accepted snapshot.

## Windows path representation boundary

The native journal may serialize valid verbatim local-drive paths. The trusted Python request API deliberately admits ordinary safe absolute paths, not device/UNC metadata. Choose the supported wire spelling ONCE from native-owned OS paths before request/pin creation; preserve all wire values literally thereafter. The approved admission comparison helper handles saved native-state location spellings without rewriting state or expected pins.

Keep native internal ledger/receipt root paths lexically consistent: ledger receipt containment uses Path.starts_with. Do not mix a verbatim ledger root with an ordinary internal receipt pin and silently reinterpret a failed containment check. Wire readback/qualification pins can retain their explicitly chosen ordinary spelling inside the controller receipt. None of this permits repairing malformed caller tokens or adopting a new source identity.

## Consuming verification before activation

- Real workflow API tracer: the currently loaded publication policy reaches app acceptance but invokes no helper; reproduce that missing hook using a deterministic local worker, not another product/model call.
- Preserve no-policy regressions; qualify fresh configured success, each prepare/save/Running/marker/Accepted crash boundary, Pending resume, Unknown refusal, accepted local-only revalidation, missing artifacts/pins, hidden raw edits, foreign/stale markers and write/ack uncertainty.
- Test production helpers and real bounded process execution, not a test-local replica. Synthetic publication claims remain explicitly fixtures, not live GitHub proof.
- Keep one Cargo queue, source/artifact bindings, required RAM gates and immutable original runtime. Native integration is complete only after module registration, actual execute/step consumption, independent review and real consuming tests pass; real model app plus remote publication remain later separate gates.
