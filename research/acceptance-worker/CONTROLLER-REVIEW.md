# Controller review — OFFLINE CHECKER READY / LIVE NOT RUN

Second-review worker proc_1392988af77f exited 0. Controller inspected final source and coverage report, then reran syntax/help/offline checks: exit 0. Final source fixes the previous file:// launch, empty-seed commit, handoff, dirty-hash timing, requested-test and immutable-repair-test issues. The runner is API-level only, not public CLI acceptance.

Additional reproduction found three false-success cases in actual spawnChild: good result plus nonzero process exit; good result plus process timeout; mismatched run ID. Controller patched the shared reader to require zero exit, no spawn error, exact run ID. Minimal runnable check: `node research/acceptance-worker/controller-protocol-probe.mjs` against real controlled children; one positive and three negatives now pass, PROTOCOL_FAILURES=0, exit 0. Earlier one-second child startup deadline caused a false negative for the success control on this Windows host; probe deadline is now five seconds, not a weakened accounting assertion.

GitNexus impact for spawnChild: target not found, risk UNKNOWN (unindexed research artifact), not proof of zero callers. Local tracing found parent live loop and offline self-check; both use the patched reader. No production-package API change.

No live provider call, no proven coding acceptance. Run corpus only after integrated current builds. Direct-child timeout does not prove tool descendant cleanup, cancellation/retry admission, budgets, reviewer truth or public CLI behavior. Coverage report retains those exclusions. No additional agent retry was dispatched for this artifact.
