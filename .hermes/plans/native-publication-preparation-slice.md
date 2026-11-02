# Native publication preparation — bounded implementation slice

The reviewed helper now has a completed current-source 16-test/43-subtest consuming pass. Journal, ledger and result protocol have bounded approval. None installs normal workflow publication yet.

## Deliverable and ownership

Implement only a native pre-publication preparer and focused tests. Parent owns module registration and later execute/controller integration. Reuse Journal ownership, Ledger, PublicationPolicy, existing source validation and the fixed request protocol. No helper process, network, model, Git writes, publication, app acceptance save or effect-marker mutation in this slice.

## Interface and ordering

- Provide a preparation entrypoint taking the admitted Plan, held Journal and actual completed application WorkflowState. It requires final and all nodes Accepted, app accepted=false, no abort, and current pinned source/policy/checkpoints valid.
- Clone the state and set accepted=true; bind its exact pretty-serialized bytes, identical to Journal.save. Never change state serialization.
- Bind original completed final.stdout/final.stderr bytes, actual accepted source commit/tree, fixed target/ref and a single newly reserved attempt directory to the exact nine-field native-publication-request-protocol.md document, capped at64KiB.
- Preserve native internal canonical path spellings. Choose ordinary safe absolute local-drive wire paths once; reject unsupported UNC/device/non-UTF8 paths instead of repairing caller tokens.
- Create immutable publication-request.json and the existing fixed-path publication-state.json Pending exclusively BEFORE the caller may save accepted=true. Fingerprint binds exact request bytes. Attempt identity is recoverable exactly from the reserved request directory; no scanning/adoption.
- Existing never-dispatched request under accepted=false can complete a missing Pending ledger only if its exact expected state/source/policy/original stream pins still validate. Never replace/rebaseline request bytes, repin changed streams or adopt arbitrary directories. Partial/corrupt reservations remain refusals.
- Provide a separate existing-only validation/load entrypoint for accepted resume. It must not create anything, regenerate expectations, dispatch, clear markers or transition ledger outcomes. Existing Running/Unknown/Accepted are controller responsibilities, never fresh prepare permission.
- Existing Pending authority must be checked against the same fingerprint; non-Pending authority must not be reset. Preserve collisions and uncertainty.

## Verification

Use focused real filesystem/Journal/Ledger/serialization tests and actual local Git source identity, not test-local algorithm replicas. Prove prospective state pin equals the exact later Journal.save bytes. Cover successful fresh prepare, preaccepted orphan recovery without replacement, exact reuse, changed state/streams/source/policy refusal, corrupt/missing/foreign/redirected artifacts, accepted-resume missing-authority refusal, and no dispatch/state-save/marker effects. Strict original-byte decode must reject duplicates, unknown fields and populated arrays at every request object boundary.

First missing-feature compile control is not runtime RED. Preserve precise failures, bounded resource admission, one Cargo queue and source/artifact/test-ID binding. New symbols missing from GitNexus mean UNKNOWN with manual consumers. Parent must review and independently consume the delivered artifact before acceptance.

## Downstream seam, not implemented here

The actual driver must preserve completed final Accepted/app accepted=false across interrupted preparation without rerunning final_command; configured accepted workflows must enter publication before ordinary early return/marker conclusion. Normal publication invocation, accepted receipt, strict stdout/readback/local verify and the complete crash matrix remain the next controller/integration slice. No-policy behavior stays unchanged. This preparer is not automatic-publication completion.
